pub const W: f32 = 750.0;
pub const H: f32 = 1334.0;

pub const STATUS_H: f32 = 40.0;
pub const HOME_INDICATOR_H: f32 = 34.0;
pub const DOCK_H: f32 = 128.0;
pub const DOCK_BOTTOM: f32 = 28.0;
pub const ICON_SIZE: f32 = 120.0;
pub const ICON_GAP: f32 = 32.0;
pub const GRID_COLS: usize = 4;
pub const GRID_ROWS: usize = 6;
pub const PAGES: usize = 2;

pub fn safe_top() -> f32 {
    STATUS_H
}

pub fn grid_origin_y() -> f32 {
    STATUS_H + 48.0
}

pub fn dock_rect() -> [f32; 4] {
    let pad = 28.0;
    let y = H - DOCK_BOTTOM - DOCK_H;
    [pad, y, W - pad * 2.0, DOCK_H]
}

pub fn icon_cell(col: usize, row: usize) -> [f32; 4] {
    let ox = (W - (GRID_COLS as f32 * ICON_SIZE + (GRID_COLS - 1) as f32 * ICON_GAP)) * 0.5;
    let x = ox + col as f32 * (ICON_SIZE + ICON_GAP);
    let y = grid_origin_y() + row as f32 * (ICON_SIZE + ICON_GAP + 24.0);
    [x, y, ICON_SIZE, ICON_SIZE]
}
