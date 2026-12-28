use crate::layout::{H, W};
use crate::render::Renderer;
use crate::render::renderer::GlassAppearance;

pub fn draw_stub_app(r: &Renderer, progress: f32, icon_index: usize) {
    let scale = 0.88 + 0.12 * ease_out(progress);
    let card = 280.0 * scale;
    let x = (W - card) * 0.5;
    let y = (H - card) * 0.5;
    r.draw_solid_rect(0.0, 0.0, W, H, [0.02, 0.02, 0.06, 0.65 * progress]);
    r.draw_glass_panel(x, y, card, card, 48.0, 0.7, GlassAppearance::Default);
    r.draw_icon(icon_index % 8, x, y, card, 0.8);
    if progress > 0.85 {
        let _ = y;
    }
}

fn ease_out(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    1.0 - (1.0 - t).powi(3)
}