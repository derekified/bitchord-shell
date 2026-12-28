use crate::ios27;
use crate::layout::{H, STATUS_H, W};
use crate::render::Renderer;
use crate::shell::settings_common::{
    draw_nav_bar, draw_section_header, draw_separator_inset, draw_settings_background, draw_toggle,
    draw_white_card,
};
use crate::system::BluetoothState;

pub fn draw_bluetooth_settings(r: &Renderer, time_text: &str, state: &BluetoothState) {
    draw_settings_background(r);
    draw_nav_bar(r, time_text, false);

    let card_x = 28.0;
    let card_w = W - 56.0;
    let card_y = STATUS_H + 72.0;
    let card_h = 480.0;
    draw_white_card(r, card_x, card_y, card_w, card_h);

    let icon = 72.0;
    let icon_y = card_y + 44.0;
    r.draw_solid_rounded(
        card_x + card_w * 0.5 - icon * 0.5,
        icon_y,
        icon,
        icon,
        18.0,
        ios27::ACCENT_BLUE,
    );
    r.draw_glyph(4, card_x + card_w * 0.5 - 22.0, icon_y + 18.0, 44.0, 1.0);

    r.draw_text_centered(W * 0.5, icon_y + icon + 28.0, "Bluetooth", 34.0);
    let desc = "Connect to accessories you can use for activities such as streaming music, making phone calls and gaming.";
    wrap_centered(r, W * 0.5, icon_y + icon + 72.0, card_w - 48.0, desc, 15.0);
    r.draw_text_centered(W * 0.5, icon_y + icon + 118.0, "Learn more...", 15.0);

    let toggle_y = card_y + card_h - 64.0;
    draw_separator_inset(r, card_x, toggle_y - 12.0, card_w);
    r.draw_text_left(card_x + 24.0, toggle_y + 8.0, "Bluetooth", 19.0);
    draw_toggle(
        r,
        card_x + card_w - 24.0 - 51.0,
        toggle_y + 4.0,
        state.powered,
    );

    let cap = format!(
        "This device is discoverable as '{}' while Bluetooth Settings is open.",
        state.alias
    );
    wrap_left(r, 36.0, card_y + card_h + 20.0, card_w, &cap, 13.0);

    let dev_y = card_y + card_h + 72.0;
    draw_section_header(r, dev_y, "Devices", state.discovering && state.powered);

    let mut row_y = dev_y + 28.0;
    let row_h = 52.0;
    for dev in &state.devices {
        r.draw_solid_rounded(
            card_x,
            row_y,
            card_w,
            row_h,
            ios27::ROW_RADIUS,
            ios27::BG_CARD,
        );
        r.draw_text_left(card_x + 20.0, row_y + 16.0, &dev.name, 19.0);
        if dev.connected {
            let tr = "Connected";
            let tw = r.text_width(tr, 15.0);
            r.draw_text_left(card_x + card_w - 20.0 - tw, row_y + 18.0, tr, 15.0);
        }
        row_y += row_h + 10.0;
    }

    if let Some(err) = &state.error {
        r.draw_text_centered(W * 0.5, H - 60.0, err, 13.0);
    }
}

pub fn bluetooth_toggle_y() -> f32 {
    let card_y = STATUS_H + 72.0;
    let card_h = 480.0;
    card_y + card_h - 60.0
}

fn wrap_centered(r: &Renderer, cx: f32, y: f32, max_w: f32, text: &str, size: f32) {
    let words: Vec<&str> = text.split_whitespace().collect();
    let mut line = String::new();
    let mut ly = y;
    for word in words {
        let trial = if line.is_empty() {
            word.to_string()
        } else {
            format!("{line} {word}")
        };
        if r.text_width(&trial, size) > max_w && !line.is_empty() {
            r.draw_text_centered(cx, ly, &line, size);
            ly += size + 6.0;
            line = word.to_string();
        } else {
            line = trial;
        }
    }
    if !line.is_empty() {
        r.draw_text_centered(cx, ly, &line, size);
    }
}

fn wrap_left(r: &Renderer, x: f32, y: f32, max_w: f32, text: &str, size: f32) {
    let words: Vec<&str> = text.split_whitespace().collect();
    let mut line = String::new();
    let mut ly = y;
    for word in words {
        let trial = if line.is_empty() {
            word.to_string()
        } else {
            format!("{line} {word}")
        };
        if r.text_width(&trial, size) > max_w && !line.is_empty() {
            r.draw_text_left(x, ly, &line, size);
            ly += size + 5.0;
            line = word.to_string();
        } else {
            line = trial;
        }
    }
    if !line.is_empty() {
        r.draw_text_left(x, ly, &line, size);
    }
}
