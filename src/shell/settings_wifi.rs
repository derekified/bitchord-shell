use crate::ios27;
use crate::layout::{H, STATUS_H, W};
use crate::render::Renderer;
use crate::shell::settings_common::{
    draw_nav_bar, draw_section_header, draw_separator_inset, draw_settings_background, draw_toggle,
    draw_white_card,
};
use crate::system::WifiState;

pub fn draw_wifi_settings(r: &Renderer, time_text: &str, state: &WifiState) {
    draw_settings_background(r);
    draw_nav_bar(r, time_text, true);

    let card_x = 28.0;
    let card_w = W - 56.0;
    let card_y = STATUS_H + 72.0;
    let card_h = 520.0;
    draw_white_card(r, card_x, card_y, card_w, card_h);

    let icon = 72.0;
    let icon_y = card_y + 44.0;
    r.draw_icon(
        &["wifi.settings", "wifi"],
        card_x + card_w * 0.5 - icon * 0.5,
        icon_y,
        icon,
        1.0,
    );

    r.draw_text_centered(W * 0.5, icon_y + icon + 28.0, "Wi-Fi", 34.0);
    let desc = "Connect to Wi-Fi, view available networks, and manage settings for joining networks and nearby hotspots.";
    wrap_centered(r, W * 0.5, icon_y + icon + 72.0, card_w - 48.0, desc, 15.0);
    r.draw_text_centered(W * 0.5, icon_y + icon + 118.0, "Learn more...", 15.0);

    let toggle_y = card_y + card_h - 120.0;
    draw_separator_inset(r, card_x, toggle_y - 12.0, card_w);
    r.draw_text_left(card_x + 24.0, toggle_y + 8.0, "Wi-Fi", 19.0);
    draw_toggle(
        r,
        card_x + card_w - 24.0 - 51.0,
        toggle_y + 4.0,
        state.radio_on,
    );

    if let Some(conn) = &state.connected {
        let row_y = card_y + card_h - 56.0;
        draw_separator_inset(r, card_x, row_y - 8.0, card_w);
        r.draw_text_left(card_x + 48.0, row_y + 6.0, &conn.ssid, 19.0);
        r.draw_icon(
            &["checkmark"],
            card_x + 20.0,
            row_y + 12.0,
            20.0,
            0.9,
        );
        if conn.secured {
            r.draw_icon(&["lock"], card_x + card_w - 88.0, row_y + 8.0, 22.0, 0.85);
        }
        r.draw_icon(&["wifi"], card_x + card_w - 56.0, row_y + 8.0, 22.0, 0.85);
        r.draw_icon(&["info"], card_x + card_w - 32.0, row_y + 10.0, 18.0, 0.7);
    }

    let net_y = card_y + card_h + 28.0;
    draw_section_header(r, net_y, "Networks", state.scanning && state.radio_on);

    let mut row_y = net_y + 28.0;
    let row_h = 52.0;
    for net in state.networks.iter().filter(|n| !n.active).take(6) {
        r.draw_solid_rounded(
            card_x,
            row_y,
            card_w,
            row_h,
            ios27::ROW_RADIUS,
            ios27::BG_CARD,
        );
        r.draw_text_left(card_x + 20.0, row_y + 16.0, &net.ssid, 19.0);
        row_y += row_h + 10.0;
    }

    if state.radio_on && state.networks.iter().all(|n| n.active) {
        r.draw_solid_rounded(
            card_x,
            row_y,
            card_w,
            row_h,
            ios27::ROW_RADIUS,
            ios27::BG_CARD,
        );
        r.draw_text_left(card_x + 20.0, row_y + 16.0, "Other...", 19.0);
    }

    if let Some(err) = &state.error {
        r.draw_text_centered(W * 0.5, H - 80.0, err, 13.0);
    }
}

pub fn wifi_toggle_y() -> f32 {
    let card_y = STATUS_H + 72.0;
    let card_h = 520.0;
    card_y + card_h - 116.0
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
