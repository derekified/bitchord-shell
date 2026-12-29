use crate::layout::W;
use crate::render::Renderer;

pub fn draw_status_bar(r: &Renderer, time_text: &str, _dark_content: bool) {
    r.draw_text_left(24.0, 8.0, time_text, 26.0);
    r.draw_icon(&["battery"], W - 48.0, 8.0, 22.0, 1.0);
    r.draw_icon(&["wifi"], W - 84.0, 8.0, 22.0, 1.0);
    r.draw_icon(&["cellular"], W - 120.0, 8.0, 22.0, 1.0);
}
