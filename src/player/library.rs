use crate::system::sync::{is_audio, library_dirs};
use std::fs::File;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use symphonia::core::codecs::CODEC_TYPE_NULL;
use symphonia::core::formats::{FormatOptions, FormatReader};
use symphonia::core::io::MediaSourceStream;
use symphonia::core::meta::{MetadataOptions, MetadataRevision, StandardTagKey};
use symphonia::core::probe::Hint;

#[derive(Clone, Debug)]
pub struct Track {
    pub path: PathBuf,
    pub title: String,
    pub artist: String,
    pub album: String,
    pub number: u32,
    pub duration: f64,
    pub codec: String,
    pub sample_rate: u32,
    pub bits: u32,
    pub channels: usize,
    pub lyrics: Option<String>,
    pub art: Option<Arc<Vec<u8>>>,
}

impl Track {
    pub fn quality(&self) -> Option<&'static str> {
        match self.codec.as_str() {
            "flac" | "alac" | "pcm" => Some(if self.sample_rate > 48_000 || self.bits > 16 {
                "Hi-Res Lossless"
            } else {
                "Lossless"
            }),
            _ => None,
        }
    }
}

pub fn open(path: &Path) -> Result<(Box<dyn FormatReader>, Vec<MetadataRevision>), String> {
    let file = File::open(path).map_err(|e| e.to_string())?;
    let mss = MediaSourceStream::new(Box::new(file), Default::default());
    let mut hint = Hint::new();
    if let Some(ext) = path.extension().and_then(|e| e.to_str()) {
        hint.with_extension(ext);
    }
    let opts = FormatOptions {
        enable_gapless: true,
        ..Default::default()
    };
    let mut probed = symphonia::default::get_probe()
        .format(&hint, mss, &opts, &MetadataOptions::default())
        .map_err(|e| e.to_string())?;
    let mut revs = Vec::new();
    if let Some(r) = probed.metadata.get().and_then(|m| m.current().cloned()) {
        revs.push(r);
    }
    if let Some(r) = probed.format.metadata().current().cloned() {
        revs.push(r);
    }
    Ok((probed.format, revs))
}

pub fn read_track(path: &Path) -> Option<Track> {
    let (format, revs) = open(path).ok()?;
    let track = format
        .tracks()
        .iter()
        .find(|t| t.codec_params.codec != CODEC_TYPE_NULL)?;
    let p = &track.codec_params;
    let duration = match (p.n_frames, p.time_base, p.sample_rate) {
        (Some(n), Some(tb), _) => {
            let t = tb.calc_time(n);
            t.seconds as f64 + t.frac
        }
        (Some(n), None, Some(sr)) => n as f64 / sr as f64,
        _ => 0.0,
    };
    let codec = symphonia::default::get_codecs()
        .get_codec(p.codec)
        .map(|d| d.short_name.to_string())
        .unwrap_or_default();
    let codec = if codec.starts_with("pcm") {
        "pcm".to_string()
    } else {
        codec
    };
    let stem = path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("Unknown")
        .to_string();
    let (artist, title) = match stem.split_once(" - ") {
        Some((a, t)) => (a.trim().to_string(), t.trim().to_string()),
        None => ("Unknown Artist".to_string(), stem),
    };
    let mut t = Track {
        path: path.to_path_buf(),
        title,
        artist,
        album: String::new(),
        number: 0,
        duration,
        codec,
        sample_rate: p.sample_rate.unwrap_or(0),
        bits: p.bits_per_sample.unwrap_or(0),
        channels: p.channels.map(|c| c.count()).unwrap_or(2),
        lyrics: None,
        art: None,
    };
    for rev in &revs {
        for tag in rev.tags() {
            let v = tag.value.to_string();
            if v.trim().is_empty() {
                continue;
            }
            match tag.std_key {
                Some(StandardTagKey::TrackTitle) => t.title = v,
                Some(StandardTagKey::Artist) => t.artist = v,
                Some(StandardTagKey::AlbumArtist) if t.artist == "Unknown Artist" => t.artist = v,
                Some(StandardTagKey::Album) => t.album = v,
                Some(StandardTagKey::TrackNumber) => {
                    t.number = v
                        .split('/')
                        .next()
                        .and_then(|n| n.parse().ok())
                        .unwrap_or(0)
                }
                Some(StandardTagKey::Lyrics) => t.lyrics = Some(v),
                _ => {}
            }
        }
        if t.art.is_none() {
            t.art = rev.visuals().first().map(|v| Arc::new(v.data.to_vec()));
        }
    }
    if let Ok(lrc) = std::fs::read_to_string(path.with_extension("lrc")) {
        t.lyrics = Some(lrc);
    }
    if t.art.is_none() {
        let dir = path.parent().unwrap_or(Path::new("."));
        let mut candidates = vec![path.with_extension("jpg"), path.with_extension("png")];
        for n in ["cover.jpg", "cover.png", "folder.jpg", "front.jpg"] {
            candidates.push(dir.join(n));
        }
        t.art = candidates
            .iter()
            .find_map(|c| std::fs::read(c).ok())
            .map(Arc::new);
    }
    Some(t)
}

pub fn audio_files() -> Vec<PathBuf> {
    let mut out = Vec::new();
    for d in library_dirs() {
        walk(&d, &mut out, 0);
    }
    out.sort();
    out.dedup();
    out
}

fn walk(dir: &Path, out: &mut Vec<PathBuf>, depth: u32) {
    if depth > 6 {
        return;
    }
    for e in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        let p = e.path();
        if e.file_name().to_string_lossy().starts_with('.') {
            continue;
        }
        if p.is_dir() {
            walk(&p, out, depth + 1);
        } else if is_audio(&p) {
            out.push(p);
        }
    }
}

pub fn scan() -> Vec<Track> {
    let mut tracks: Vec<Track> = audio_files().iter().filter_map(|p| read_track(p)).collect();
    tracks.sort_by(|a, b| {
        (
            a.artist.to_lowercase(),
            a.album.to_lowercase(),
            a.number,
            a.title.to_lowercase(),
        )
            .cmp(&(
                b.artist.to_lowercase(),
                b.album.to_lowercase(),
                b.number,
                b.title.to_lowercase(),
            ))
    });
    tracks
}
