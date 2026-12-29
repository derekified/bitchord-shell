use std::process::{Child, Command, Stdio};

#[derive(Clone, Debug, Default, PartialEq)]
pub struct BluetoothDevice {
    pub name: String,
    pub mac: String,
    pub connected: bool,
    pub paired: bool,
    pub icon: String,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct BluetoothState {
    pub powered: bool,
    pub discovering: bool,
    pub alias: String,
    pub devices: Vec<BluetoothDevice>,
    pub error: Option<String>,
}

fn field<'a>(text: &'a str, key: &str) -> Option<&'a str> {
    text.lines()
        .find_map(|l| l.trim().strip_prefix(key).map(str::trim))
}

pub fn poll_bluetooth() -> BluetoothState {
    let mut state = BluetoothState::default();
    let show = match run(&["show"], 3) {
        Ok(s) if s.contains("Controller") => s,
        Ok(_) => {
            state.error = Some("No Bluetooth adapter found".into());
            return state;
        }
        Err(e) => {
            state.error = Some(e);
            return state;
        }
    };
    state.powered = field(&show, "Powered:") == Some("yes");
    state.discovering = field(&show, "Discovering:") == Some("yes");
    state.alias = field(&show, "Alias:")
        .or(field(&show, "Name:"))
        .unwrap_or("")
        .to_string();
    if !state.powered {
        return state;
    }
    for line in run(&["devices"], 3).unwrap_or_default().lines() {
        let Some(rest) = line.trim().strip_prefix("Device ") else {
            continue;
        };
        let (mac, name) = rest.split_once(' ').unwrap_or((rest, rest));
        let info = run(&["info", mac], 3).unwrap_or_default();
        state.devices.push(BluetoothDevice {
            name: field(&info, "Alias:").unwrap_or(name).to_string(),
            mac: mac.to_string(),
            connected: field(&info, "Connected:") == Some("yes"),
            paired: field(&info, "Paired:") == Some("yes"),
            icon: field(&info, "Icon:").unwrap_or("").to_string(),
        });
    }
    state.devices.sort_by(|a, b| {
        b.connected
            .cmp(&a.connected)
            .then(b.paired.cmp(&a.paired))
            .then(a.name.to_lowercase().cmp(&b.name.to_lowercase()))
    });
    state
}

pub fn set_powered(on: bool) -> Result<(), String> {
    run(&["power", if on { "on" } else { "off" }], 5).map(drop)
}

pub fn set_discoverable(on: bool) {
    let _ = run(&["discoverable", if on { "on" } else { "off" }], 3);
}

pub fn start_scan() -> Option<Child> {
    Command::new("bluetoothctl")
        .args(["--timeout", "20", "scan", "on"])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .ok()
}

pub fn toggle_device(d: &BluetoothDevice) -> Result<(), String> {
    if d.connected {
        return run(&["disconnect", &d.mac], 10).map(drop);
    }
    if !d.paired {
        run(&["pair", &d.mac], 20)?;
        run(&["trust", &d.mac], 5)?;
    }
    run(&["connect", &d.mac], 15).map(drop)
}

pub fn remove(mac: &str) -> Result<(), String> {
    run(&["remove", mac], 5).map(drop)
}

fn run(args: &[&str], timeout: u32) -> Result<String, String> {
    let out = Command::new("timeout")
        .arg(timeout.to_string())
        .arg("bluetoothctl")
        .args(args)
        .stdin(Stdio::null())
        .output()
        .map_err(|e| e.to_string())?;
    match out.status.code() {
        Some(127) => return Err("BlueZ is not installed".into()),
        Some(124) => return Err("Bluetooth did not respond".into()),
        _ => {}
    }
    let text = String::from_utf8_lossy(&out.stdout).into_owned();
    if out.status.success() {
        Ok(text)
    } else {
        let msg = text
            .lines()
            .rev()
            .find(|l| !l.trim().is_empty())
            .unwrap_or("Bluetooth request failed");
        Err(msg.trim().to_string())
    }
}
