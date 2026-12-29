use crate::font::{Fonts, Weight};
use crate::gfx::{Gfx, TexId};
use crate::symbols::{FALLBACK_CELL, FALLBACK_COLS, SYMBOLS};
use crate::theme::{Color, Rect};
use std::collections::HashMap;
use std::path::{Path, PathBuf};

#[derive(Clone, Copy)]
struct DebIcon {
    tex: TexId,
    tintable: bool,
}

pub struct Icons {
    fallback: TexId,
    index: HashMap<&'static str, (usize, Option<char>)>,
    deb: HashMap<String, DebIcon>,
}

const DEB_ALIASES: &[(&str, &[&str])] = &[
    (
        "status.wifi",
        &[
            "blackwifi3",
            "whitewifi3",
            "wifi3",
            "statusbarwifi",
            "statuswifi",
        ],
    ),
    (
        "status.cellular",
        &[
            "blacksignalstrength4",
            "whitesignalstrength4",
            "signalstrength4",
            "statuscellular",
            "cellularbars",
        ],
    ),
    (
        "status.battery",
        &[
            "blackbatterydrains",
            "whitebatterydrains",
            "batterydrains",
            "statusbattery",
            "battery100",
        ],
    ),
    ("settings.wifi", &["wifi", "settingswifi", "wifiicon"]),
    (
        "settings.bluetooth",
        &["bluetooth", "settingsbluetooth", "bluetoothicon"],
    ),
    ("settings.music", &["music", "settingsmusic"]),
];

fn normalize(p: &Path) -> (String, u32) {
    let mut s = p
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    let mut scale = 1;
    if let Some(i) = s.find('@') {
        scale = s[i + 1..]
            .chars()
            .next()
            .and_then(|c| c.to_digit(10))
            .unwrap_or(1);
        s.truncate(i);
    }
    if let Some(i) = s.find('~') {
        s.truncate(i);
    }
    (
        s.chars().filter(|c| c.is_ascii_alphanumeric()).collect(),
        scale,
    )
}

fn walk(dir: &Path, out: &mut Vec<PathBuf>, depth: u32) {
    if depth > 8 {
        return;
    }
    for e in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        let p = e.path();
        if p.is_dir() {
            walk(&p, out, depth + 1);
        } else if p.extension().is_some_and(|x| x.eq_ignore_ascii_case("png")) {
            out.push(p);
        }
    }
}

pub fn theme_dirs() -> Vec<PathBuf> {
    let mut dirs = Vec::new();
    for key in ["BITCHORD_ICON_DIR", "BITCHORD_STATUS_ICONS"] {
        if let Ok(p) = std::env::var(key) {
            dirs.push(PathBuf::from(p));
        }
    }
    dirs.push("/usr/share/bitchord-shell/theme".into());
    dirs.push(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("assets/theme"));
    dirs
}

impl Icons {
    pub fn load(g: &mut Gfx, fonts: &Fonts) -> Self {
        let atlas = image::load_from_memory(include_bytes!("../assets/icons/fallback.png"))
            .expect("fallback icon atlas")
            .to_luma8();
        let rgba = image::RgbaImage::from_fn(atlas.width(), atlas.height(), |x, y| {
            image::Rgba([255, 255, 255, atlas.get_pixel(x, y).0[0]])
        });
        let fallback = g.upload(&rgba);
        let index = SYMBOLS
            .iter()
            .enumerate()
            .map(|(i, (name, cp))| {
                let ch = char::from_u32(*cp).filter(|c| *cp != 0 && fonts.has_symbol(*c));
                (*name, (i, ch))
            })
            .collect();
        let mut icons = Icons {
            fallback,
            index,
            deb: HashMap::new(),
        };
        icons.load_deb(g);
        icons
    }

    fn load_deb(&mut self, g: &mut Gfx) {
        let mut files = Vec::new();
        for d in theme_dirs() {
            walk(&d, &mut files, 0);
            if !files.is_empty() {
                break;
            }
        }
        if files.is_empty() {
            return;
        }
        let mut best: HashMap<String, (u32, PathBuf)> = HashMap::new();
        for f in &files {
            let (name, scale) = normalize(f);
            let in_prefs = f
                .to_string_lossy()
                .to_ascii_lowercase()
                .contains("preferences");
            let score = scale + if in_prefs { 10 } else { 0 };
            let e = best.entry(name).or_insert((0, f.clone()));
            if score > e.0 {
                *e = (score, f.clone());
            }
        }
        let mut wanted: Vec<(String, PathBuf)> = Vec::new();
        for (key, aliases) in DEB_ALIASES {
            if let Some((_, p)) = aliases.iter().find_map(|a| best.get(*a)) {
                wanted.push((key.to_string(), p.clone()));
            }
        }
        for (name, _) in SYMBOLS {
            let norm: String = name.chars().filter(|c| c.is_ascii_alphanumeric()).collect();
            if let Some((_, p)) = best.get(&norm) {
                if p.file_stem()
                    .is_some_and(|s| s.to_string_lossy().starts_with(name))
                    && name.contains('.')
                {
                    wanted.push((name.to_string(), p.clone()));
                }
            }
        }
        for (key, path) in wanted {
            let Ok(img) = image::open(&path) else {
                continue;
            };
            let img = img.to_rgba8();
            let tintable = img.pixels().filter(|p| p.0[3] > 32).all(|p| {
                let [r, gg, b, _] = p.0;
                r.max(gg).max(b) - r.min(gg).min(b) < 16
            });
            if key.starts_with("settings.") && tintable {
                continue;
            }
            let tex = g.upload(&img);
            self.deb.insert(key, DebIcon { tex, tintable });
        }
        crate::log::info(format!(
            "theme: {} PNGs scanned, {} icons in use",
            files.len(),
            self.deb.len()
        ));
    }

    pub fn has_deb(&self, name: &str) -> bool {
        self.deb.contains_key(name)
    }

    pub fn draw_deb(&self, g: &mut Gfx, name: &str, r: Rect, c: Color) -> bool {
        let Some(d) = self.deb.get(name) else {
            return false;
        };
        let (w, h) = g.tex_size(d.tex);
        let k = (r.w / w).min(r.h / h);
        let fit = Rect::centered(r.cx(), r.cy(), w * k, h * k);
        if d.tintable {
            g.mask(d.tex, fit, [0.0, 0.0, 1.0, 1.0], c);
        } else {
            g.image(d.tex, fit, 0.0, c.a);
        }
        true
    }

    pub fn fit(&self, fonts: &Fonts, name: &str, r: Rect) -> Rect {
        match self.index.get(name) {
            Some(&(_, Some(ch))) => fonts.symbol_fit(ch, r, Weight::Regular),
            _ => r,
        }
    }

    pub fn draw(&self, g: &mut Gfx, fonts: &mut Fonts, name: &str, r: Rect, w: Weight, c: Color) {
        if self.draw_deb(g, name, r, c) {
            return;
        }
        let Some(&(i, ch)) = self.index.get(name) else {
            debug_assert!(false, "unknown symbol {name}");
            return;
        };
        if let Some(ch) = ch {
            fonts.symbol(g, ch, r, w, c);
            return;
        }
        let (aw, ah) = g.tex_size(self.fallback);
        let cell = FALLBACK_CELL as f32;
        let x = (i as u32 % FALLBACK_COLS) as f32 * cell;
        let y = (i as u32 / FALLBACK_COLS) as f32 * cell;
        let side = r.w.min(r.h) * 1.15;
        g.mask(
            self.fallback,
            Rect::centered(r.cx(), r.cy(), side, side),
            [x / aw, y / ah, (x + cell) / aw, (y + cell) / ah],
            c,
        );
    }
}
