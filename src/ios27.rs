//! Semantic colors aligned with `assets/colors.json` (iOS 27 UI kit extract).

pub const BG_GROUPED: [f32; 4] = rgb(0xF2, 0xF2, 0xF7);
pub const BG_CARD: [f32; 4] = rgb(0xFF, 0xFF, 0xFF);
pub const LABEL_PRIMARY: [f32; 4] = rgb(0x00, 0x00, 0x00);
pub const LABEL_SECONDARY: [f32; 4] = rgba(0x3C, 0x3C, 0x43, 0.6);
pub const LABEL_TERTIARY: [f32; 4] = rgba(0x3C, 0x3C, 0x43, 0.3);
pub const SEPARATOR: [f32; 4] = rgba(0x3C, 0x3C, 0x43, 0.12);
pub const ACCENT_BLUE: [f32; 4] = rgb(0x00, 0x7A, 0xFF);
pub const TOGGLE_GREEN: [f32; 4] = rgb(0x34, 0xC7, 0x59);
pub const TOGGLE_TRACK_OFF: [f32; 4] = rgb(0xE9, 0xE9, 0xEB);
pub const LINK_BLUE: [f32; 4] = rgb(0x00, 0x7A, 0xFF);

pub fn glass_nav_alpha() -> f32 {
    crate::design::liquid_glass_regular_bg_alpha()
}
pub fn card_radius() -> f32 {
    crate::design::liquid_glass_regular_corner_radius()
}
pub const ROW_RADIUS: f32 = 16.0;
pub const NAV_BACK_SIZE: f32 = 44.0;

const fn rgb(r: u8, g: u8, b: u8) -> [f32; 4] {
    [r as f32 / 255.0, g as f32 / 255.0, b as f32 / 255.0, 1.0]
}

const fn rgba(r: u8, g: u8, b: u8, a: f32) -> [f32; 4] {
    [r as f32 / 255.0, g as f32 / 255.0, b as f32 / 255.0, a]
}
