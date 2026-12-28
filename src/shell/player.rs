use crate::layout::{H, W};
use crate::render::Renderer;

/// Native BitChord (Compose on Wayland) renders in the layer below the shell.
/// The shell only composites status chrome on top in player mode.
pub fn draw_player_passthrough(r: &Renderer) {
    let alpha = std::env::var("BITCHORD_SHELL_PREVIEW")
        .map(|v| v == "1")
        .unwrap_or(false);
    if alpha {
        r.draw_solid_rect(0.0, 0.0, W, H, [0.04, 0.04, 0.05, 1.0]);
        r.draw_text_centered(W * 0.5, H * 0.5 - 20.0, "BitChord (unmodified)", 22.0);
        r.draw_text_centered(
            W * 0.5,
            H * 0.5 + 18.0,
            "Native Linux BitChord (fullscreen)",
            15.0,
        );
    }
    // On device: framebuffer beneath is transparent to the Android session.
}
