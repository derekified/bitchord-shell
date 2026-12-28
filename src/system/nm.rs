use std::process::Command;

#[derive(Clone, Debug, Default)]
pub struct WifiNetwork {
    pub ssid: String,
    pub active: bool,
    pub secured: bool,
    pub signal: u8,
}

#[derive(Clone, Debug)]
pub struct WifiState {
    pub radio_on: bool,
    pub connected: Option<WifiNetwork>,
    pub scanning: bool,
    pub networks: Vec<WifiNetwork>,
    pub error: Option<String>,
}

impl Default for WifiState {
    fn default() -> Self {
        Self {
            radio_on: false,
            connected: None,
            scanning: false,
            networks: Vec::new(),
            error: None,
        }
    }
}

pub fn poll_wifi() -> WifiState {
    let radio_on = nmcli_ok(&["radio", "wifi"])
        .map(|s| s.trim() == "enabled")
        .unwrap_or(false);

    let mut state = WifiState {
        radio_on,
        scanning: radio_on,
        ..Default::default()
    };

    let list = nmcli_ok(&[
        "-t",
        "-f",
        "ACTIVE,SSID,SECURITY,SIGNAL",
        "device",
        "wifi",
        "list",
    ]);

    let Some(list) = list else {
        state.error = Some("NetworkManager (nmcli) not available".into());
        state.scanning = false;
        return state;
    };

    for line in list.lines() {
        let parts: Vec<&str> = line.split(':').collect();
        if parts.len() < 4 {
            continue;
        }
        let active = parts[0] == "yes";
        let ssid = parts[1].to_string();
        if ssid.is_empty() {
            continue;
        }
        let secured = !parts[2].is_empty() && parts[2] != "--";
        let signal = parts[3].parse().unwrap_or(0);
        let entry = WifiNetwork {
            ssid: ssid.clone(),
            active,
            secured,
            signal,
        };
        if active {
            state.connected = Some(entry.clone());
        }
        if !state.networks.iter().any(|n| n.ssid == ssid) {
            state.networks.push(entry);
        }
    }

    state.networks.sort_by(|a, b| b.signal.cmp(&a.signal));
    state.scanning = false;
    state
}

pub fn set_wifi_enabled(on: bool) -> Result<(), String> {
    let v = if on { "on" } else { "off" };
    nmcli_run(&["radio", "wifi", v])
}

pub fn connect_open_network(ssid: &str) -> Result<(), String> {
    nmcli_run(&["device", "wifi", "connect", ssid])
}

fn nmcli_ok(args: &[&str]) -> Option<String> {
    let out = Command::new("nmcli").args(args).output().ok()?;
    if !out.status.success() {
        return None;
    }
    String::from_utf8(out.stdout).ok()
}

fn nmcli_run(args: &[&str]) -> Result<(), String> {
    let out = Command::new("nmcli")
        .args(args)
        .output()
        .map_err(|e| format!("nmcli: {e}"))?;
    if out.status.success() {
        Ok(())
    } else {
        let err = String::from_utf8_lossy(&out.stderr);
        Err(err.trim().to_string())
    }
}
