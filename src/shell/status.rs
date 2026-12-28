use crate::layout::{STATUS_H, W};
use crate::render::Renderer;

pub fn draw_status_bar(r: &Renderer, time_text: &str, dark: bool) {
    let veil = if dark { 0.0 } else { 0.0 };
    let _ = veil;
    r.draw_glass_panel(0.0, 0.0, W, STATUS_H, 0.0, 0.15, crate::render::renderer::GlassAppearance::Clear);
    r.draw_glyph(0, W - 52.0, 10.0, 22.0, 1.0);
    r.draw_glyph(1, W - 88.0, 10.0, 22.0, 1.0);
    r.draw_glyph(2, W - 128.0, 10.0, 22.0, 1.0);
    r.draw_text_left(24.0, 8.0, time_text, 26.0);
}