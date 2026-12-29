use crate::gesture::{SwipeDir, TouchTracker};
use crate::layout::{H, STATUS_H};
use crate::render::Renderer;
use crate::shell::settings_bluetooth::bluetooth_toggle_y;
use crate::shell::settings_common::nav_back_hit;
use crate::shell::settings_menu::{settings_menu_hit, SettingsRow};
use crate::shell::settings_wifi::wifi_toggle_y;
use crate::shell::{
    draw_bluetooth_settings, draw_player_passthrough, draw_settings_menu, draw_status_bar,
    draw_wifi_settings,
};
use crate::system::nm::connect_open_network;
use crate::system::{
    poll_bluetooth, poll_wifi, set_bluetooth_powered, set_wifi_enabled, start_discovery,
    BluetoothState, WifiState,
};
use chrono::Local;
use std::time::{Duration, Instant};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ShellMode {
    Player,
    SettingsMenu,
    WifiSettings,
    BluetoothSettings,
}

pub struct App {
    pub mode: ShellMode,
    pub touch: TouchTracker,
    pub wifi: WifiState,
    pub bluetooth: BluetoothState,
    pub last_poll: Instant,
    poll_interval: Duration,
}

impl App {
    pub fn new() -> Self {
        let wifi = poll_wifi();
        let bluetooth = poll_bluetooth();
        let mode = match std::env::var("BITCHORD_SHELL_START_MODE").as_deref() {
            Ok("settings" | "menu") => ShellMode::SettingsMenu,
            Ok("wifi") => ShellMode::WifiSettings,
            Ok("bluetooth" | "bt") => ShellMode::BluetoothSettings,
            _ => ShellMode::Player,
        };
        Self {
            mode,
            touch: TouchTracker::default(),
            wifi,
            bluetooth,
            last_poll: Instant::now(),
            poll_interval: Duration::from_secs(2),
        }
    }

    pub fn step(&mut self, _dt: f32) -> bool {
        if self.mode != ShellMode::Player && self.last_poll.elapsed() >= self.poll_interval {
            self.wifi = poll_wifi();
            self.bluetooth = poll_bluetooth();
            if self.mode == ShellMode::BluetoothSettings && self.bluetooth.powered {
                let _ = start_discovery();
            }
            self.last_poll = Instant::now();
        }
        false
    }

    pub fn handle_tap(&mut self, x: f32, y: f32) {
        if self.mode != ShellMode::Player && nav_back_hit(x, y) {
            self.mode = match self.mode {
                ShellMode::SettingsMenu => ShellMode::Player,
                ShellMode::WifiSettings | ShellMode::BluetoothSettings => ShellMode::SettingsMenu,
                ShellMode::Player => ShellMode::Player,
            };
            return;
        }

        match self.mode {
            ShellMode::Player => {
                if y <= STATUS_H + 6.0 {
                    self.mode = ShellMode::SettingsMenu;
                }
            }
            ShellMode::SettingsMenu => {
                if let Some(row) = settings_menu_hit(x, y) {
                    self.mode = match row {
                        SettingsRow::Wifi => ShellMode::WifiSettings,
                        SettingsRow::Bluetooth => ShellMode::BluetoothSettings,
                    };
                    self.refresh_system();
                }
            }
            ShellMode::WifiSettings => {
                if crate::shell::settings_common::toggle_hit(x, y, wifi_toggle_y(), 40.0) {
                    let target = !self.wifi.radio_on;
                    if set_wifi_enabled(target).is_ok() {
                        self.wifi = poll_wifi();
                    }
                } else if let Some(ssid) = wifi_network_hit(x, y, &self.wifi) {
                    if connect_open_network(&ssid).is_ok() {
                        self.wifi = poll_wifi();
                    }
                }
            }
            ShellMode::BluetoothSettings => {
                if crate::shell::settings_common::toggle_hit(x, y, bluetooth_toggle_y(), 40.0) {
                    let target = !self.bluetooth.powered;
                    if set_bluetooth_powered(target).is_ok() {
                        self.bluetooth = poll_bluetooth();
                        if target {
                            let _ = start_discovery();
                        }
                    }
                }
            }
        }
    }

    pub fn handle_touch_end(&mut self, swipe: Option<SwipeDir>) {
        if let Some(SwipeDir::Down) = swipe {
            if self.mode == ShellMode::Player && self.touch.in_top_hotzone() {
                self.mode = ShellMode::SettingsMenu;
            }
        }
        if let Some(SwipeDir::Up) = swipe {
            if self.mode != ShellMode::Player {
                self.mode = match self.mode {
                    ShellMode::SettingsMenu => ShellMode::Player,
                    ShellMode::WifiSettings | ShellMode::BluetoothSettings => {
                        ShellMode::SettingsMenu
                    }
                    ShellMode::Player => ShellMode::Player,
                };
            }
        }
    }

    pub fn handle_touch_move(&mut self, x: f32, y: f32) {
        self.touch.move_to(x, y);
    }

    fn refresh_system(&mut self) {
        self.wifi = poll_wifi();
        self.bluetooth = poll_bluetooth();
        self.last_poll = Instant::now();
    }

    pub fn render(&mut self, r: &Renderer) {
        r.begin_frame(self.mode == ShellMode::Player);
        r.update_blur_chain();
        let time = Local::now().format("%H:%M").to_string();

        match self.mode {
            ShellMode::Player => {
                draw_player_passthrough(r);
                draw_status_bar(r, &time, false);
            }
            ShellMode::SettingsMenu => {
                draw_settings_menu(r, &time);
            }
            ShellMode::WifiSettings => {
                draw_wifi_settings(r, &time, &self.wifi);
            }
            ShellMode::BluetoothSettings => {
                draw_bluetooth_settings(r, &time, &self.bluetooth);
            }
        }

        let indicator_y = H - 18.0;
        r.draw_solid_rounded(
            crate::layout::W * 0.5 - 67.0,
            indicator_y,
            134.0,
            5.0,
            3.0,
            [0.0, 0.0, 0.0, 0.22],
        );
    }
}

fn wifi_network_hit(x: f32, y: f32, state: &WifiState) -> Option<String> {
    let card_x = 28.0;
    let card_w = crate::layout::W - 56.0;
    let card_y = STATUS_H + 72.0;
    let card_h = 520.0;
    let net_y = card_y + card_h + 28.0 + 28.0;
    let row_h = 52.0;
    let gap = 10.0;
    if x < card_x || x > card_x + card_w {
        return None;
    }
    let mut row_y = net_y;
    for net in state.networks.iter().filter(|n| !n.active).take(6) {
        if y >= row_y && y < row_y + row_h {
            return Some(net.ssid.clone());
        }
        row_y += row_h + gap;
    }
    None
}
