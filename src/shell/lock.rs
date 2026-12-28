use crate::layout::{H, W};
use crate::render::Renderer;
use crate::render::renderer::GlassAppearance;

pub fn draw_lock(r: &Renderer, time_text: &str, date_text: &str, swipe_hint: f32) {
    r.draw_solid_rect(0.0, 0.0, W, H, [0.0, 0.0, 0.0, 0.45]);
    r.draw_text_centered(W * 0.5, 180.0, &uppercase_ascii(date_text), 22.0);
    r.draw_text_centered(W * 0.5, 230.0, time_text, 56.0);
    r.draw_glyph(3, W * 0.5 - 16.0, 320.0, 28.0, 1.0);
    let hint_y = H - 120.0 - swipe_hint * 12.0;
    r.draw_glass_panel(W * 0.5 - 60.0, hint_y, 120.0, 6.0, 3.0, 0.4, GlassAppearance::Clear);
}

fn uppercase_ascii(s: &str) -> String {
    s.chars().map(|c| c.to_ascii_uppercase()).collect()
}