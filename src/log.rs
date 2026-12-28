//! stderr startup diagnostics (journald captures unit output).

pub fn info(msg: impl AsRef<str>) {
    eprintln!("[bitchord-shell] {}", msg.as_ref());
}

pub fn warn(msg: impl AsRef<str>) {
    eprintln!("[bitchord-shell] WARN {}", msg.as_ref());
}

pub fn err(msg: impl AsRef<str>) {
    eprintln!("[bitchord-shell] ERROR {}", msg.as_ref());
}

pub fn log_display_env() {
    for key in [
        "SDL_VIDEODRIVER",
        "WAYLAND_DISPLAY",
        "XDG_RUNTIME_DIR",
        "DISPLAY",
        "BITCHORD_SHADER_DIR",
        "BITCHORD_SHELL_FULLSCREEN",
        "BITCHORD_SHELL_PASSTHROUGH",
    ] {
        match std::env::var(key) {
            Ok(v) if !v.is_empty() => info(format!("{key}={v}")),
            _ => {}
        }
    }
}