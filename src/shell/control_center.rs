use crate::layout::{H, W};
use crate::render::Renderer;
use crate::render::renderer::GlassAppearance;

pub fn draw_control_center(r: &Renderer, open: f32, glass_alpha: f32, slider_x: f32) {
    let sheet_h = H * 0.55;
    let y = -sheet_h + open * sheet_h;
    r.draw_solid_rect(0.0, 0.0, W, H, [0.0, 0.0, 0.0, 0.35 * open]);
    r.draw_glass_panel(12.0, y + 12.0, W - 24.0, sheet_h - 24.0, 32.0, glass_alpha, GlassAppearance::Tinted);

    let _ = y;

    let track_y = y + 130.0;
    let track_w = W - 72.0;
    r.draw_glass_panel(36.0, track_y, track_w, 10.0, 5.0, 0.35, GlassAppearance::Clear);
    let knob_x = 36.0 + slider_x * track_w - 14.0;
    r.draw_glass_panel(knob_x, track_y - 10.0, 28.0, 28.0, 14.0, glass_alpha, GlassAppearance::Default);

    let tile = (W - 60.0) / 2.0;
    for i in 0..4 {
        let col = i % 2;
        let row = i / 2;
        let tx = 24.0 + col as f32 * (tile + 12.0);
        let ty = y + 180.0 + row as f32 * (tile * 0.55 + 12.0);
        r.draw_glass_panel(tx, ty, tile, tile * 0.5, 18.0, glass_alpha * 0.85, GlassAppearance::Dark);
        r.draw_glyph(i % 4, tx + 16.0, ty + 16.0, 24.0, 0.9);
    }
}