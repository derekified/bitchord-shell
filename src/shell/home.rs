use crate::layout::{GRID_COLS, GRID_ROWS, ICON_SIZE, PAGES, W};
use crate::render::Renderer;
use crate::render::renderer::GlassAppearance;

pub fn icon_at(page: usize, index: usize) -> Option<(usize, [f32; 4])> {
    let per_page = GRID_COLS * GRID_ROWS;
    let global = page * per_page + index;
    if global >= PAGES * per_page {
        return None;
    }
    let row = index / GRID_COLS;
    let col = index % GRID_COLS;
    Some((global, crate::layout::icon_cell(col, row)))
}

pub fn draw_home(
    r: &Renderer,
    page_offset: f32,
    page: usize,
    appearance: GlassAppearance,
) {
    let per_page = GRID_COLS * GRID_ROWS;
    for i in 0..per_page {
        let Some((global, rect)) = icon_at(page, i) else {
            continue;
        };
        let mut x = rect[0] - page_offset * W;
        if page > 0 {
            let prev_rect = icon_at(page - 1, i).map(|(_, r)| r);
            if let Some(pr) = prev_rect {
                let px = pr[0] - (page_offset - 1.0) * W;
                if page_offset > 0.0 && page_offset < 1.0 {
                    x = pr[0] + (rect[0] - pr[0] + W) * page_offset - page_offset * W;
                    let _ = px;
                }
            }
        }
        if page < PAGES - 1 {
            let next_rect = icon_at(page + 1, i).map(|(_, r)| r);
            if let Some(nr) = next_rect {
                if page_offset > 0.0 {
                    let t = page_offset;
                    x = rect[0] + (nr[0] - rect[0] - W) * t;
                }
            }
        }
        let glass_idx = global % 8;
        r.draw_glass_panel(x, rect[1], ICON_SIZE, ICON_SIZE, 28.0, 0.55, appearance);
        r.draw_icon(glass_idx, x, rect[1], ICON_SIZE, 0.72);
    }

    let dots_y = crate::layout::H - 220.0;
    for p in 0..PAGES {
        let cx = W * 0.5 + (p as f32 - 0.5) * 20.0;
        let alpha = if p == page { 0.95 } else { 0.35 };
        r.draw_solid_rect(cx - 4.0, dots_y, 8.0, 8.0, [1.0, 1.0, 1.0, alpha]);
    }
}