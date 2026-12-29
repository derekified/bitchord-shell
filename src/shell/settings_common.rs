use crate::ios27;
use crate::layout::{H, STATUS_H, W};
use crate::render::renderer::GlassAppearance;
use crate::render::Renderer;
use crate::shell::draw_status_bar;

pub fn draw_settings_background(r: &Renderer) {
    r.draw_solid_rect(0.0, 0.0, W, H, ios27::BG_GROUPED);
}

pub fn draw_nav_bar(r: &Renderer, time_text: &str, show_edit: bool) {
    draw_status_bar(r, time_text, false);
    let y = STATUS_H + 8.0;
    let size = ios27::NAV_BACK_SIZE;
    r.draw_glass_panel(
        20.0,
        y,
        size,
        size,
        size * 0.5,
        ios27::glass_nav_alpha(),
        GlassAppearance::Clear,
    );
    r.draw_icon(
        &["chevron.left", "back"],
        20.0 + (size - 22.0) * 0.5,
        y + (size - 22.0) * 0.5,
        22.0,
        1.0,
    );

    if show_edit {
        let pill_w = 88.0;
        let pill_h = 38.0;
        let x = W - 20.0 - pill_w;
        r.draw_glass_panel(
            x,
            y + 2.0,
            pill_w,
            pill_h,
            pill_h * 0.5,
            ios27::glass_nav_alpha(),
            GlassAppearance::Clear,
        );
        r.draw_text_centered(x + pill_w * 0.5, y + 12.0, "Edit", 17.0);
    }
}

pub fn nav_back_hit(x: f32, y: f32) -> bool {
    let top = STATUS_H + 8.0;
    let size = ios27::NAV_BACK_SIZE;
    x >= 20.0 && x <= 20.0 + size && y >= top && y <= top + size
}

pub fn draw_white_card(r: &Renderer, x: f32, y: f32, w: f32, h: f32) {
    r.draw_solid_rounded(x, y, w, h, ios27::card_radius(), ios27::BG_CARD);
}

pub fn draw_list_row(r: &Renderer, x: f32, y: f32, w: f32, h: f32, label: &str, trailing: &str) {
    r.draw_solid_rounded(x, y, w, h, ios27::ROW_RADIUS, ios27::BG_CARD);
    r.draw_text_left(x + 20.0, y + h * 0.5 - 11.0, label, 20.0);
    if trailing == ">" {
        r.draw_icon(
            &["chevron.right", "disclosure"],
            x + w - 40.0,
            y + h * 0.5 - 10.0,
            18.0,
            0.35,
        );
    } else if !trailing.is_empty() {
        let tw = r.text_width(trailing, 17.0);
        r.draw_text_left(x + w - 20.0 - tw, y + h * 0.5 - 9.0, trailing, 17.0);
    }
}

pub fn draw_toggle(r: &Renderer, x: f32, y: f32, on: bool) {
    let track_w = 51.0;
    let track_h = 31.0;
    let radius = track_h * 0.5;
    let track = if on {
        ios27::TOGGLE_GREEN
    } else {
        ios27::TOGGLE_TRACK_OFF
    };
    r.draw_solid_rounded(x, y, track_w, track_h, radius, track);
    let knob = 27.0;
    let knob_x = if on {
        x + track_w - knob - 2.0
    } else {
        x + 2.0
    };
    r.draw_solid_rounded(
        knob_x,
        y + 2.0,
        knob,
        knob,
        knob * 0.5,
        [1.0, 1.0, 1.0, 1.0],
    );
}

pub fn toggle_hit(x: f32, y: f32, row_y: f32, row_h: f32) -> bool {
    let card_x = 28.0;
    let card_w = W - 56.0;
    let tx = card_x + card_w - 24.0 - 51.0;
    let ty = row_y + (row_h - 31.0) * 0.5;
    x >= tx - 8.0 && x <= tx + 59.0 && y >= ty - 8.0 && y <= ty + 39.0
}

pub fn draw_section_header(r: &Renderer, y: f32, title: &str, spinning: bool) {
    r.draw_text_left(36.0, y, title, 15.0);
    if spinning {
        r.draw_spinner(W - 52.0, y, 14.0);
    }
}

pub fn draw_separator_inset(r: &Renderer, x: f32, y: f32, w: f32) {
    r.draw_solid_rect(x + 20.0, y, w - 40.0, 1.0, ios27::SEPARATOR);
}
