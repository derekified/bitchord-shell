pub fn info(msg: impl AsRef<str>) {
    eprintln!("[bitchord-shell] {}", msg.as_ref());
}

pub fn warn(msg: impl AsRef<str>) {
    eprintln!("[bitchord-shell] WARN {}", msg.as_ref());
}

pub fn log_display_env() {
    for key in [
        "SDL_VIDEODRIVER",
        "WAYLAND_DISPLAY",
        "XDG_RUNTIME_DIR",
        "DISPLAY",
        "BITCHORD_SHELL_FULLSCREEN",
    ] {
        if let Ok(v) = std::env::var(key) {
            if !v.is_empty() {
                info(format!("{key}={v}"));
            }
        }
    }
}
