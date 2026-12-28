use crate::ios27;
use crate::layout::{H, W};
use crate::render::renderer::GlassAppearance;
use crate::render::Renderer;

fn shell_passthrough_mode() -> bool {
    std::env::var("BITCHORD_SHELL_PASSTHROUGH")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

/// Native BitChord (Compose on Wayland) may render in the layer below the shell.
/// When passthrough is off, draw the full standalone home (Omarchy replacement).
pub fn draw_player_passthrough(r: &Renderer) {
    let preview = std::env::var("BITCHORD_SHELL_PREVIEW")
        .map(|v| v == "1")
        .unwrap_or(false);

    if shell_passthrough_mode() && !preview {
        return;
    }

    if preview {
        r.draw_solid_rect(0.0, 0.0, W, H, [0.04, 0.04, 0.05, 1.0]);
        r.draw_text_centered(W * 0.5, H * 0.5 - 20.0, "BitChord (unmodified)", 22.0);
        r.draw_text_centered(
            W * 0.5,
            H * 0.5 + 18.0,
            "Native Linux BitChord (fullscreen)",
            15.0,
        );
        return;
    }

    r.draw_wallpaper();

    let card_w = W - 80.0;
    let card_h = 220.0;
    let card_x = 40.0;
    let card_y = H * 0.38;
    r.draw_glass_panel(
        card_x,
        card_y,
        card_w,
        card_h,
        ios27::CARD_RADIUS,
        0.72,
        GlassAppearance::Clear,
    );
    r.draw_text_centered(W * 0.5, card_y + 48.0, "BitChord", 40.0);
    r.draw_text_centered(W * 0.5, card_y + 100.0, "Music appliance shell", 17.0);
    r.draw_text_centered(
        W * 0.5,
        card_y + 140.0,
        "Tap status bar or swipe up for Settings",
        15.0,
    );
    r.draw_text_centered(
        W * 0.5,
        card_y + 168.0,
        "Wi-Fi · Bluetooth · Mac inbox sync",
        13.0,
    );
}