//! iOS 27 tokens from repo `assets/` (materials.json, colors.json).
use serde_json::Value;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

static MATERIALS: OnceLock<Value> = OnceLock::new();

pub fn assets_dir() -> PathBuf {
    if let Ok(p) = std::env::var("BITCHORD_ASSETS_DIR") {
        let path = PathBuf::from(&p);
        if path.is_dir() {
            return path;
        }
    }
    const SYSTEM: &str = "/usr/share/bitchord-shell/assets";
    if Path::new(SYSTEM).is_dir() {
        return PathBuf::from(SYSTEM);
    }
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("assets")
}

pub fn materials() -> &'static Value {
    MATERIALS.get_or_init(|| {
        let path = assets_dir().join("materials.json");
        if let Ok(bytes) = std::fs::read(&path) {
            if let Ok(v) = serde_json::from_slice(&bytes) {
                return v;
            }
            eprintln!("[bitchord-shell] WARN parse failed: {}", path.display());
        } else {
            eprintln!(
                "[bitchord-shell] WARN no materials.json at {} (using embedded fallback)",
                path.display()
            );
        }
        serde_json::from_str(include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/materials.json"
        )))
        .expect("embedded materials.json")
    })
}

pub fn liquid_glass_regular_bg_alpha() -> f32 {
    materials()
        .pointer("/liquidGlass/regular/large/light/bg/a")
        .and_then(|v| v.as_f64())
        .map(|a| a as f32)
        .unwrap_or(0.7)
}

pub fn liquid_glass_regular_corner_radius() -> f32 {
    materials()
        .pointer("/liquidGlass/regular/large/cornerRadius")
        .and_then(|v| v.as_f64())
        .map(|a| a as f32)
        .unwrap_or(34.0)
}

pub fn web_backdrop_saturate() -> f32 {
    materials()
        .pointer("/webApproximation/backdropSaturate")
        .and_then(|v| v.as_f64())
        .map(|a| a as f32)
        .unwrap_or(1.8)
}

pub fn web_backdrop_blur_large() -> f32 {
    materials()
        .pointer("/webApproximation/backdropBlur/large")
        .and_then(|v| v.as_f64())
        .map(|a| a as f32)
        .unwrap_or(6.0)
}