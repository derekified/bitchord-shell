use crate::layout::{dock_rect, ICON_SIZE};
use crate::render::Renderer;
use crate::render::renderer::GlassAppearance;

pub fn draw_dock(r: &Renderer) {
    let d = dock_rect();
    r.draw_glass_panel(d[0], d[1], d[2], d[3], 36.0, 0.62, GlassAppearance::Default);
    let icons = 4;
    let gap = (d[2] - icons as f32 * ICON_SIZE) / (icons as f32 + 1.0);
    for i in 0..icons {
        let x = d[0] + gap + i as f32 * (ICON_SIZE + gap);
        let y = d[1] + (d[3] - ICON_SIZE) * 0.5;
        r.draw_icon(i + 4, x, y, ICON_SIZE, 0.78);
    }
}