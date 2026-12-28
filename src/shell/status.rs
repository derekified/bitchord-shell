use crate::layout::W;
use crate::render::Renderer;

pub fn draw_status_bar(r: &Renderer, time_text: &str, _dark_content: bool) {
    r.draw_text_left(24.0, 10.0, time_text, 26.0);
    r.draw_glyph(2, W - 52.0, 10.0, 22.0, 1.0);
    r.draw_glyph(0, W - 88.0, 10.0, 22.0, 1.0);
    r.draw_glyph(1, W - 128.0, 10.0, 22.0, 1.0);
}
