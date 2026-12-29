use std::process::Command;

#[derive(Clone, Debug, PartialEq)]
pub struct Line {
    pub time: f64,
    pub text: String,
}

#[derive(Clone, Debug, Default)]
pub struct Lyrics {
    pub lines: Vec<Line>,
    pub synced: bool,
}

impl Lyrics {
    pub fn parse(src: &str) -> Lyrics {
        let mut synced = Vec::new();
        let mut offset = 0.0;
        for raw in src.lines() {
            let mut rest = raw.trim();
            let mut stamps = Vec::new();
            while let Some(body) = rest.strip_prefix('[') {
                let Some(end) = body.find(']') else { break };
                let tag = &body[..end];
                if let Some(t) = stamp(tag) {
                    stamps.push(t);
                } else if let Some(o) = tag.strip_prefix("offset:") {
                    offset = o.trim().parse::<f64>().unwrap_or(0.0) / 1000.0;
                } else if !tag.contains(':') {
                    break;
                }
                rest = &body[end + 1..];
            }
            let text = strip_word_tags(rest.trim());
            for t in stamps {
                synced.push(Line {
                    time: t,
                    text: text.clone(),
                });
            }
        }
        if !synced.is_empty() {
            for l in &mut synced {
                l.time = (l.time - offset).max(0.0);
            }
            synced.sort_by(|a, b| a.time.total_cmp(&b.time));
            synced.retain(|l| !l.text.is_empty());
            return Lyrics {
                lines: synced,
                synced: true,
            };
        }
        let lines = src
            .lines()
            .map(str::trim)
            .filter(|l| !l.is_empty())
            .map(|l| Line {
                time: 0.0,
                text: l.to_string(),
            })
            .collect();
        Lyrics {
            lines,
            synced: false,
        }
    }

    pub fn current(&self, t: f64) -> Option<usize> {
        if !self.synced {
            return None;
        }
        let i = self.lines.partition_point(|l| l.time <= t);
        i.checked_sub(1)
    }
}

fn stamp(tag: &str) -> Option<f64> {
    let (m, s) = tag.split_once(':')?;
    let m: f64 = m.trim().parse().ok()?;
    let s: f64 = s.trim().replace(':', ".").parse().ok()?;
    Some(m * 60.0 + s)
}

fn strip_word_tags(s: &str) -> String {
    let mut out = String::new();
    let mut rest = s;
    while let Some(i) = rest.find('<') {
        match rest[i..].find('>') {
            Some(j) if stamp(&rest[i + 1..i + j]).is_some() => {
                out.push_str(&rest[..i]);
                rest = &rest[i + j + 1..];
            }
            _ => {
                out.push_str(&rest[..=i]);
                rest = &rest[i + 1..];
            }
        }
    }
    out.push_str(rest);
    out.trim().to_string()
}

fn encode(s: &str) -> String {
    s.bytes()
        .map(|b| match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                (b as char).to_string()
            }
            _ => format!("%{b:02X}"),
        })
        .collect()
}

fn get(url: &str) -> Option<serde_json::Value> {
    let out = Command::new("curl")
        .args([
            "-fsS",
            "--max-time",
            "8",
            "-A",
            "BitChord (https://github.com/bitchord)",
            url,
        ])
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    serde_json::from_slice(&out.stdout).ok()
}

pub fn fetch(title: &str, artist: &str, duration: f64) -> Option<String> {
    if artist == "Unknown Artist"
        || std::env::var("BITCHORD_OFFLINE_LYRICS").is_ok_and(|v| v == "1")
    {
        return None;
    }
    let q = format!(
        "track_name={}&artist_name={}",
        encode(title),
        encode(artist)
    );
    let synced = |v: &serde_json::Value| {
        v["syncedLyrics"]
            .as_str()
            .filter(|s| !s.trim().is_empty())
            .map(str::to_string)
    };
    if let Some(l) = get(&format!(
        "https://lrclib.net/api/get?{q}&duration={}",
        duration as u64
    ))
    .as_ref()
    .and_then(synced)
    {
        return Some(l);
    }
    let hits = get(&format!("https://lrclib.net/api/search?{q}"))?;
    hits.as_array()?
        .iter()
        .filter_map(|h| {
            Some((
                synced(h)?,
                (h["duration"].as_f64().unwrap_or(0.0) - duration).abs(),
            ))
        })
        .filter(|(_, d)| *d < 10.0)
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(l, _)| l)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn parses_lrc() {
        let l = Lyrics::parse("[ar:x]\n[00:01.50]One\n[00:03.00][00:05.00]<00:03.00>Two");
        assert!(l.synced);
        assert_eq!(l.lines.len(), 3);
        assert_eq!(l.lines[1].text, "Two");
        assert_eq!(l.current(1.0), None);
        assert_eq!(l.current(4.0), Some(1));
    }
}
