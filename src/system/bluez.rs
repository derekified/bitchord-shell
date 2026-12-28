use std::process::Command;

#[derive(Clone, Debug, Default)]
pub struct BluetoothDevice {
    pub name: String,
    pub mac: String,
    pub connected: bool,
    pub paired: bool,
}

#[derive(Clone, Debug)]
pub struct BluetoothState {
    pub powered: bool,
    pub discovering: bool,
    pub adapter_name: String,
    pub alias: String,
    pub devices: Vec<BluetoothDevice>,
    pub error: Option<String>,
}

impl Default for BluetoothState {
    fn default() -> Self {
        Self {
            powered: false,
            discovering: false,
            adapter_name: String::new(),
            alias: "BitChord Player".into(),
            devices: Vec::new(),
            error: None,
        }
    }
}

pub fn poll_bluetooth() -> BluetoothState {
    let mut state = BluetoothState::default();

    let show = bluetoothctl_ok(&["show"]);
    let Some(show) = show else {
        state.error = Some("BlueZ (bluetoothctl) not available".into());
        return state;
    };

    for line in show.lines() {
        if let Some(rest) = line.strip_prefix("Powered:") {
            state.powered = rest.trim() == "yes";
        } else if let Some(rest) = line.strip_prefix("Discovering:") {
            state.discovering = rest.trim() == "yes";
        } else if let Some(rest) = line.strip_prefix("Name:") {
            state.adapter_name = rest.trim().to_string();
        } else if let Some(rest) = line.strip_prefix("Alias:") {
            state.alias = rest.trim().to_string();
        }
    }

    let devices = bluetoothctl_ok(&["devices"]);
    if let Some(devices) = devices {
        for line in devices.lines() {
            let mut parts = line.split_whitespace();
            if parts.next() != Some("Device") {
                continue;
            }
            let mac = parts.next().unwrap_or("").to_string();
            let name = parts.collect::<Vec<_>>().join(" ");
            let info = bluetoothctl_ok(&["info", &mac]).unwrap_or_default();
            let mut connected = false;
            let mut paired = false;
            let mut label = name;
            for il in info.lines() {
                if let Some(r) = il.strip_prefix("Connected:") {
                    connected = r.trim() == "yes";
                } else if let Some(r) = il.strip_prefix("Paired:") {
                    paired = r.trim() == "yes";
                } else if let Some(r) = il.strip_prefix("Alias:") {
                    if !r.trim().is_empty() {
                        label = r.trim().to_string();
                    }
                }
            }
            if label.is_empty() {
                label = mac.clone();
            }
            state.devices.push(BluetoothDevice {
                name: label,
                mac,
                connected,
                paired,
            });
        }
    }

    state
        .devices
        .sort_by(|a, b| b.connected.cmp(&a.connected).then(a.name.cmp(&b.name)));
    state
}

pub fn set_bluetooth_powered(on: bool) -> Result<(), String> {
    let cmd = if on { "power on" } else { "power off" };
    bluetoothctl_run(&[cmd])
}

pub fn start_discovery() -> Result<(), String> {
    bluetoothctl_run(&["scan", "on"])
}

pub fn pair_and_trust(mac: &str) -> Result<(), String> {
    bluetoothctl_run(&["pair", mac])?;
    bluetoothctl_run(&["trust", mac])?;
    bluetoothctl_run(&["connect", mac])
}

fn bluetoothctl_ok(args: &[&str]) -> Option<String> {
    let script = args.join(" ");
    let out = Command::new("bluetoothctl")
        .arg("--timeout")
        .arg("5")
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .ok()?;
    use std::io::Write;
    let mut child = out;
    if let Some(mut stdin) = child.stdin.take() {
        let _ = writeln!(stdin, "{script}");
        let _ = writeln!(stdin, "quit");
    }
    let out = child.wait_with_output().ok()?;
    if out.status.success() || !out.stdout.is_empty() {
        String::from_utf8(out.stdout).ok()
    } else {
        None
    }
}

fn bluetoothctl_run(args: &[&str]) -> Result<(), String> {
    let script = args.join(" ");
    let out = Command::new("bluetoothctl")
        .arg("--timeout")
        .arg("12")
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .map_err(|e| format!("bluetoothctl: {e}"))?;
    use std::io::Write;
    let mut child = out;
    if let Some(mut stdin) = child.stdin.take() {
        let _ = writeln!(stdin, "{script}");
        let _ = writeln!(stdin, "quit");
    }
    let out = child.wait_with_output().map_err(|e| e.to_string())?;
    if out.status.success() {
        Ok(())
    } else {
        Err(String::from_utf8_lossy(&out.stderr).trim().to_string())
    }
}
