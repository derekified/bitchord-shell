pub mod bluez;
pub mod nm;
pub mod sync;

pub use bluez::{BluetoothDevice, BluetoothState};
pub use nm::{WifiNetwork, WifiState};

use std::sync::mpsc::{channel, Receiver, RecvTimeoutError, Sender};
use std::time::{Duration, Instant};

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Status {
    pub battery: Option<u8>,
    pub charging: bool,
    pub cellular: Option<u8>,
}

pub fn read_status() -> Status {
    let mut s = Status::default();
    for e in std::fs::read_dir("/sys/class/power_supply")
        .into_iter()
        .flatten()
        .flatten()
    {
        let p = e.path();
        let read = |k: &str| {
            std::fs::read_to_string(p.join(k))
                .unwrap_or_default()
                .trim()
                .to_string()
        };
        if read("type") == "Battery" {
            s.battery = read("capacity").parse().ok();
            s.charging = read("status") == "Charging";
            break;
        }
    }
    for e in std::fs::read_dir("/sys/class/net")
        .into_iter()
        .flatten()
        .flatten()
    {
        let name = e.file_name().to_string_lossy().into_owned();
        if name.starts_with("wwan") || name.starts_with("rmnet") || name.starts_with("qmapmux") {
            let up = std::fs::read_to_string(e.path().join("operstate")).unwrap_or_default();
            s.cellular = Some(if up.trim() == "up" { 4 } else { 0 });
        }
    }
    s
}

pub enum Cmd {
    Watch {
        wifi: bool,
        bluetooth: bool,
    },
    WifiPower(bool),
    WifiConnect {
        ssid: String,
        password: Option<String>,
        hidden: bool,
    },
    WifiForget(String),
    BtPower(bool),
    BtToggle(BluetoothDevice),
    BtForget(String),
}

pub enum Update {
    Wifi(WifiState),
    Bluetooth(BluetoothState),
    Status(Status),
    Busy(Option<String>),
    Scanning(bool),
    Error(String),
}

pub struct System {
    tx: Sender<Cmd>,
    rx: Receiver<Update>,
}

impl System {
    pub fn start() -> Self {
        let (tx, cmds) = channel();
        let (updates, rx) = channel();
        std::thread::spawn(move || worker(cmds, updates));
        System { tx, rx }
    }

    pub fn send(&self, c: Cmd) {
        let _ = self.tx.send(c);
    }

    pub fn drain(&self) -> Vec<Update> {
        self.rx.try_iter().collect()
    }
}

fn worker(cmds: Receiver<Cmd>, out: Sender<Update>) {
    let (mut wifi, mut bt) = (false, false);
    let mut scan: Option<std::process::Child> = None;
    let mut last_rescan: Option<Instant> = None;
    let _ = out.send(Update::Status(read_status()));
    let _ = out.send(Update::Wifi(nm::poll_wifi(false)));
    let _ = out.send(Update::Bluetooth(bluez::poll_bluetooth()));
    loop {
        let wait = if wifi || bt { 3 } else { 20 };
        let cmd = match cmds.recv_timeout(Duration::from_secs(wait)) {
            Ok(c) => Some(c),
            Err(RecvTimeoutError::Timeout) => None,
            Err(RecvTimeoutError::Disconnected) => break,
        };
        let mut rescan = false;
        if let Some(c) = cmd {
            let busy = |label: &str| {
                let _ = out.send(Update::Busy(Some(label.to_string())));
            };
            let result = match c {
                Cmd::Watch {
                    wifi: w,
                    bluetooth: b,
                } => {
                    if w && !wifi {
                        rescan = true;
                    }
                    if b != bt {
                        bluez::set_discoverable(b);
                        if b {
                            scan = bluez::start_scan();
                        } else if let Some(mut child) = scan.take() {
                            let _ = child.kill();
                            let _ = child.wait();
                        }
                    }
                    wifi = w;
                    bt = b;
                    Ok(())
                }
                Cmd::WifiPower(on) => {
                    busy("wifi");
                    rescan = on;
                    nm::set_wifi_enabled(on)
                }
                Cmd::WifiConnect {
                    ssid,
                    password,
                    hidden,
                } => {
                    busy(&ssid);
                    nm::connect(&ssid, password.as_deref(), hidden)
                }
                Cmd::WifiForget(name) => {
                    busy(&name);
                    nm::forget(&name)
                }
                Cmd::BtPower(on) => {
                    busy("bluetooth");
                    let r = bluez::set_powered(on);
                    if on && bt {
                        bluez::set_discoverable(true);
                        scan = bluez::start_scan();
                    }
                    r
                }
                Cmd::BtToggle(d) => {
                    busy(&d.mac);
                    bluez::toggle_device(&d)
                }
                Cmd::BtForget(mac) => {
                    busy(&mac);
                    bluez::remove(&mac)
                }
            };
            let _ = out.send(Update::Busy(None));
            if let Err(e) = result {
                let _ = out.send(Update::Error(e));
            }
        }
        if wifi && last_rescan.is_none_or(|t| t.elapsed() > Duration::from_secs(30)) {
            rescan = true;
        }
        if rescan {
            last_rescan = Some(Instant::now());
            let _ = out.send(Update::Scanning(true));
        }
        let _ = out.send(Update::Wifi(nm::poll_wifi(rescan)));
        let _ = out.send(Update::Scanning(false));
        if bt
            && scan
                .as_mut()
                .is_none_or(|c| c.try_wait().ok().flatten().is_some())
        {
            scan = bluez::start_scan();
        }
        let _ = out.send(Update::Bluetooth(bluez::poll_bluetooth()));
        let _ = out.send(Update::Status(read_status()));
    }
}
