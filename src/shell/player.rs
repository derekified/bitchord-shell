use crate::layout::{H, W};
use crate::render::Renderer;

/// Native BitChord (Compose on Wayland) is the fullscreen music UI beneath this process.
/// Player mode draws nothing except what `draw_status_bar` adds — see `app.rs`.
pub fn draw_player_passthrough(r: &Renderer) {
    let preview = std::env::var("BITCHORD_SHELL_PREVIEW")
        .map(|v| v == "1")
        .unwrap_or(false);
    if !preview {
        return;
    }
    r.draw_solid_rect(0.0, 0.0, W, H, [0.04, 0.04, 0.05, 1.0]);
    r.draw_text_centered(W * 0.5, H * 0.5 - 20.0, "BitChord player below (preview)", 22.0);
    r.draw_text_centered(
        W * 0.5,
        H * 0.5 + 18.0,
        "Run native bitchord + passthrough shell on device",
        15.0,
    );
}