use crate::layout::{STATUS_H, W};
use crate::render::Renderer;
use crate::shell::settings_common::{draw_list_row, draw_nav_bar, draw_settings_background};
pub fn draw_settings_menu(r: &Renderer, time_text: &str) {
    draw_settings_background(r);
    draw_nav_bar(r, time_text, false);
    r.draw_text_left(36.0, STATUS_H + 64.0, "Settings", 34.0);

    let x = 28.0;
    let w = W - 56.0;
    let mut y = STATUS_H + 120.0;
    let h = 56.0;
    draw_list_row(r, x, y, w, h, "Wi-Fi", ">");
    y += h + 12.0;
    draw_list_row(r, x, y, w, h, "Bluetooth", ">");
    y += h + 12.0;
    draw_list_row(r, x, y, w, h, "Music sync (SMB inbox)", "");
    r.draw_text_left(
        x + 20.0,
        y + 32.0,
        "Drop files on Mac → appear in Library",
        13.0,
    );
}

pub fn settings_menu_hit(x: f32, y: f32) -> Option<SettingsRow> {
    let top = STATUS_H + 120.0;
    let h = 56.0;
    let gap = 12.0;
    let x0 = 28.0;
    let x1 = W - 28.0;
    if x < x0 || x > x1 {
        return None;
    }
    if y >= top && y < top + h {
        Some(SettingsRow::Wifi)
    } else if y >= top + h + gap && y < top + 2.0 * h + gap {
        Some(SettingsRow::Bluetooth)
    } else {
        None
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SettingsRow {
    Wifi,
    Bluetooth,
}
