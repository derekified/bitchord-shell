use std::process::Command;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct WifiNetwork {
    pub ssid: String,
    pub active: bool,
    pub secured: bool,
    pub signal: u8,
    pub saved: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct WifiState {
    pub radio_on: bool,
    pub connected: Option<WifiNetwork>,
    pub networks: Vec<WifiNetwork>,
    pub ip: String,
    pub error: Option<String>,
}

fn split_terse(line: &str) -> Vec<String> {
    let mut out = vec![String::new()];
    let mut chars = line.chars();
    while let Some(c) = chars.next() {
        match c {
            '\\' => {
                if let Some(n) = chars.next() {
                    out.last_mut().unwrap().push(n);
                }
            }
            ':' => out.push(String::new()),
            _ => out.last_mut().unwrap().push(c),
        }
    }
    out
}

pub fn poll_wifi(rescan: bool) -> WifiState {
    let mut state = WifiState::default();
    let radio = match nmcli(&["radio", "wifi"]) {
        Ok(r) => r,
        Err(e) => {
            state.error = Some(e);
            return state;
        }
    };
    state.radio_on = radio.trim() == "enabled";
    if !state.radio_on {
        return state;
    }
    let mut saved = Vec::new();
    if let Ok(list) = nmcli(&["-t", "-f", "NAME,TYPE", "connection", "show"]) {
        for line in list.lines() {
            let p = split_terse(line);
            if p.len() == 2 && p[1] == "802-11-wireless" {
                saved.push(p[0].clone());
            }
        }
    }
    let list = match nmcli(&[
        "-t",
        "-f",
        "IN-USE,SSID,SECURITY,SIGNAL",
        "device",
        "wifi",
        "list",
        "--rescan",
        if rescan { "yes" } else { "no" },
    ]) {
        Ok(l) => l,
        Err(e) => {
            state.error = Some(e);
            return state;
        }
    };
    for line in list.lines() {
        let p = split_terse(line);
        if p.len() < 4 || p[1].is_empty() {
            continue;
        }
        let ssid = p[1].clone();
        let entry = WifiNetwork {
            active: p[0].trim() == "*",
            secured: !p[2].is_empty() && p[2] != "--",
            signal: p[3].parse().unwrap_or(0),
            saved: saved.iter().find(|s| **s == ssid).cloned(),
            ssid,
        };
        if entry.active {
            state.connected = Some(entry.clone());
        }
        match state.networks.iter_mut().find(|n| n.ssid == entry.ssid) {
            Some(n) if entry.active || (!n.active && entry.signal > n.signal) => *n = entry,
            Some(_) => {}
            None => state.networks.push(entry),
        }
    }
    state.networks.sort_by(|a, b| b.signal.cmp(&a.signal));
    if state.connected.is_some() {
        if let Ok(out) = nmcli(&["-t", "-f", "IP4.ADDRESS", "device", "show"]) {
            state.ip = out
                .lines()
                .filter_map(|l| l.split_once(':').map(|(_, v)| v.to_string()))
                .find(|v| !v.starts_with("127."))
                .unwrap_or_default();
        }
    }
    state
}

pub fn set_wifi_enabled(on: bool) -> Result<(), String> {
    nmcli(&["radio", "wifi", if on { "on" } else { "off" }]).map(drop)
}

pub fn connect(ssid: &str, password: Option<&str>, hidden: bool) -> Result<(), String> {
    let mut args = vec!["--wait", "30", "device", "wifi", "connect", ssid];
    if let Some(pw) = password.filter(|p| !p.is_empty()) {
        args.extend(["password", pw]);
    }
    if hidden {
        args.extend(["hidden", "yes"]);
    }
    nmcli(&args).map(drop)
}

pub fn forget(name: &str) -> Result<(), String> {
    nmcli(&["connection", "delete", "id", name]).map(drop)
}

fn nmcli(args: &[&str]) -> Result<String, String> {
    let out = Command::new("nmcli")
        .args(args)
        .env("LC_ALL", "C")
        .output()
        .map_err(|_| "NetworkManager is not installed".to_string())?;
    if out.status.success() {
        Ok(String::from_utf8_lossy(&out.stdout).into_owned())
    } else {
        let err = String::from_utf8_lossy(&out.stderr)
            .trim()
            .trim_start_matches("Error: ")
            .to_string();
        Err(if err.is_empty() {
            "NetworkManager request failed".into()
        } else {
            err
        })
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn terse_escapes() {
        assert_eq!(
            super::split_terse("*:Cafe\\:Bar:WPA2:80"),
            vec!["*", "Cafe:Bar", "WPA2", "80"]
        );
    }
}
