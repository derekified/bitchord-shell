use crate::gfx::{AtlasSlot, Gfx};
use crate::theme::{Color, Rect};
use fontdue::{Font, FontSettings};
use std::collections::HashMap;
use std::path::{Path, PathBuf};

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Weight {
    Regular,
    Medium,
    Semibold,
    Bold,
}

impl Weight {
    fn index(self) -> usize {
        self as usize
    }
    fn names(self) -> &'static [&'static str] {
        match self {
            Weight::Regular => &["regular", "text", "display"],
            Weight::Medium => &["medium"],
            Weight::Semibold => &["semibold", "demibold"],
            Weight::Bold => &["bold"],
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Style {
    pub size: f32,
    pub line: f32,
    pub tracking: f32,
    pub weight: Weight,
}

impl Style {
    pub const fn new(size: f32, weight: Weight) -> Self {
        Style {
            size,
            line: size * 1.25,
            tracking: 0.0,
            weight,
        }
    }
    pub fn weight(self, weight: Weight) -> Self {
        Style { weight, ..self }
    }
}

#[derive(Clone, Copy, PartialEq)]
pub enum Align {
    Left,
    Center,
    Right,
}

#[derive(Clone, Copy)]
struct Glyph {
    slot: AtlasSlot,
    w: u32,
    h: u32,
    xmin: f32,
    top: f32,
    advance: f32,
}

pub struct Fonts {
    faces: Vec<Font>,
    fallback: Option<Font>,
    cache: HashMap<(usize, char, u32), Glyph>,
    generation: u32,
}

pub fn font_dirs() -> Vec<PathBuf> {
    let mut dirs = Vec::new();
    for key in ["BITCHORD_FONT_DIR", "BITCHORD_ICON_DIR"] {
        if let Ok(p) = std::env::var(key) {
            let p = PathBuf::from(p);
            dirs.push(p.join("fonts"));
            dirs.push(p);
        }
    }
    dirs.push("/usr/share/bitchord-shell/fonts".into());
    dirs.push("/usr/share/bitchord-shell/theme/fonts".into());
    if let Ok(home) = std::env::var("HOME") {
        dirs.push(PathBuf::from(&home).join(".local/share/fonts"));
        dirs.push(PathBuf::from(&home).join("bitchord-shell/assets/fonts"));
    }
    dirs.push(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("assets/fonts"));
    dirs
}

fn list_fonts(dir: &Path) -> Vec<PathBuf> {
    let mut out: Vec<PathBuf> = std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .filter(|p| {
            matches!(
                p.extension()
                    .and_then(|e| e.to_str())
                    .map(|e| e.to_ascii_lowercase())
                    .as_deref(),
                Some("otf" | "ttf")
            )
        })
        .collect();
    out.sort();
    out
}

fn stem(p: &Path) -> String {
    p.file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("")
        .to_ascii_lowercase()
        .replace(['-', '_', ' '], "")
}

fn pick(files: &[PathBuf], w: Weight) -> Option<PathBuf> {
    let usable = |s: &str| !s.contains("italic") && !s.contains("oblique") && !s.contains("mono");
    for name in w.names() {
        let hit = files.iter().find(|p| {
            let s = stem(p);
            usable(&s)
                && s.ends_with(name)
                && !(w == Weight::Bold
                    && (s.ends_with("semibold")
                        || s.ends_with("extrabold")
                        || s.ends_with("demibold")))
        });
        if let Some(p) = hit {
            return Some(p.clone());
        }
    }
    None
}

fn load(p: &Path) -> Option<Font> {
    let data = std::fs::read(p).ok()?;
    Font::from_bytes(
        data,
        FontSettings {
            scale: 40.0,
            ..Default::default()
        },
    )
    .ok()
}

fn system_font() -> Option<PathBuf> {
    let candidates = [
        "/usr/share/fonts/inter/Inter-Regular.ttf",
        "/usr/share/fonts/TTF/Inter-Regular.ttf",
        "/usr/share/fonts/truetype/macos/Inter-Regular.ttf",
        "/usr/share/fonts/noto/NotoSans-Regular.ttf",
        "/usr/share/fonts/truetype/noto/NotoSans-Regular.ttf",
        "/usr/share/fonts/TTF/DejaVuSans.ttf",
        "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
        "/usr/share/fonts/liberation/LiberationSans-Regular.ttf",
        "/usr/share/fonts/truetype/liberation/LiberationSans-Regular.ttf",
    ];
    if let Some(p) = candidates.iter().map(PathBuf::from).find(|p| p.is_file()) {
        return Some(p);
    }
    let out = std::process::Command::new("fc-match")
        .args(["-f", "%{file}", "sans"])
        .output()
        .ok()?;
    let p = PathBuf::from(String::from_utf8_lossy(&out.stdout).trim());
    p.is_file().then_some(p)
}

fn cjk_font() -> Option<PathBuf> {
    [
        "/usr/share/fonts/noto-cjk/NotoSansCJK-Regular.ttc",
        "/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc",
        "/usr/share/fonts/truetype/droid/DroidSansFallbackFull.ttf",
        "/usr/share/fonts/droid/DroidSansFallbackFull.ttf",
        "/usr/share/fonts/TTF/DroidSansFallbackFull.ttf",
        "/usr/share/fonts/wenquanyi/wqy-microhei/wqy-microhei.ttc",
    ]
    .iter()
    .map(PathBuf::from)
    .find(|p| p.is_file())
}

impl Fonts {
    pub fn load() -> Result<Self, String> {
        let mut family: Vec<PathBuf> = Vec::new();
        if let Ok(p) = std::env::var("BITCHORD_FONT_PATH") {
            let p = PathBuf::from(p);
            if p.is_file() {
                family = p.parent().map(list_fonts).unwrap_or_default();
                family.retain(|f| f != &p);
                family.insert(0, p);
            }
        }
        if family.is_empty() {
            for dir in font_dirs() {
                let files: Vec<PathBuf> = list_fonts(&dir)
                    .into_iter()
                    .filter(|f| stem(f).contains("sfpro"))
                    .collect();
                if !files.is_empty() {
                    family = files;
                    break;
                }
            }
        }
        if family.is_empty() {
            let sys = system_font().ok_or("no usable font found; run scripts/fetch-fonts.sh")?;
            crate::log::warn(format!(
                "SF Pro not found, using {}; run scripts/fetch-fonts.sh",
                sys.display()
            ));
            let prefix: String = stem(&sys).trim_end_matches("regular").to_string();
            family = sys
                .parent()
                .map(list_fonts)
                .unwrap_or_default()
                .into_iter()
                .filter(|f| stem(f).starts_with(&prefix))
                .collect();
            family.retain(|f| f != &sys);
            family.insert(0, sys);
        }
        let regular_path = pick(&family, Weight::Regular).unwrap_or_else(|| family[0].clone());
        crate::log::info(format!("font: {}", regular_path.display()));
        let regular = load(&regular_path)
            .ok_or_else(|| format!("cannot parse {}", regular_path.display()))?;
        let mut faces = vec![regular];
        for w in [Weight::Medium, Weight::Semibold, Weight::Bold] {
            let face = pick(&family, w).and_then(|p| load(&p));
            faces.push(face.unwrap_or_else(|| faces.last().unwrap().clone()));
        }
        Ok(Fonts {
            faces,
            fallback: None,
            cache: HashMap::new(),
            generation: 0,
        })
    }

    pub fn has_symbol(&self, ch: char) -> bool {
        self.faces[0].lookup_glyph_index(ch) != 0
    }

    fn face_for(&mut self, w: Weight, ch: char) -> usize {
        let i = w.index();
        if self.faces[i].lookup_glyph_index(ch) != 0 || ch.is_ascii() {
            return i;
        }
        if self.fallback.is_none() {
            self.fallback = Some(
                cjk_font()
                    .and_then(|p| load(&p))
                    .unwrap_or_else(|| self.faces[0].clone()),
            );
        }
        if self.fallback.as_ref().unwrap().lookup_glyph_index(ch) != 0 {
            4
        } else {
            i
        }
    }

    fn face(&self, i: usize) -> &Font {
        if i == 4 {
            self.fallback.as_ref().unwrap()
        } else {
            &self.faces[i]
        }
    }

    fn glyph(&mut self, g: &mut Gfx, face: usize, ch: char, px: f32) -> Glyph {
        if self.generation != g.atlas_generation {
            self.cache.clear();
            self.generation = g.atlas_generation;
        }
        let key = (face, ch, (px * 4.0).round() as u32);
        if let Some(gl) = self.cache.get(&key) {
            return *gl;
        }
        let qpx = key.2 as f32 / 4.0;
        let (m, bmp) = self.face(face).rasterize(ch, qpx);
        let slot = if m.width > 0 && m.height > 0 {
            g.atlas_insert(m.width as u32, m.height as u32, &bmp)
        } else {
            AtlasSlot { x: 0, y: 0 }
        };
        if self.generation != g.atlas_generation {
            self.cache.clear();
            self.generation = g.atlas_generation;
        }
        let gl = Glyph {
            slot,
            w: m.width as u32,
            h: m.height as u32,
            xmin: m.xmin as f32,
            top: (m.ymin + m.height as i32) as f32,
            advance: m.advance_width,
        };
        self.cache.insert(key, gl);
        gl
    }

    pub fn measure(&mut self, g: &Gfx, text: &str, st: Style) -> f32 {
        let px = st.size * g.scale;
        let mut w = 0.0;
        let mut prev: Option<(usize, char)> = None;
        for ch in text.chars() {
            let f = self.face_for(st.weight, ch);
            let font = self.face(f);
            if let Some((pf, pc)) = prev {
                if pf == f {
                    w += font.horizontal_kern(pc, ch, px).unwrap_or(0.0);
                }
            }
            w += font.metrics(ch, px).advance_width + st.tracking * g.scale;
            prev = Some((f, ch));
        }
        (w - st.tracking * g.scale).max(0.0) / g.scale
    }

    pub fn draw(&mut self, g: &mut Gfx, x: f32, y: f32, text: &str, st: Style, c: Color) -> f32 {
        let s = g.scale;
        let px = st.size * s;
        let lm = self.faces[st.weight.index()]
            .horizontal_line_metrics(px)
            .unwrap();
        let content = lm.ascent - lm.descent;
        let baseline = (y + g.offset_y) * s + (st.line * s - content) * 0.5 + lm.ascent;
        let start = (x + g.offset_x) * s;
        let mut pen = start;
        let mut prev: Option<(usize, char)> = None;
        for ch in text.chars() {
            let f = self.face_for(st.weight, ch);
            if let Some((pf, pc)) = prev {
                if pf == f {
                    pen += self.face(f).horizontal_kern(pc, ch, px).unwrap_or(0.0);
                }
            }
            let gl = self.glyph(g, f, ch, px);
            if gl.w > 0 && gl.h > 0 {
                g.glyph(gl.slot, gl.w, gl.h, pen + gl.xmin, baseline - gl.top, c);
            }
            pen += gl.advance + st.tracking * s;
            prev = Some((f, ch));
        }
        (pen - start) / s
    }

    pub fn ellipsize(&mut self, g: &Gfx, text: &str, st: Style, max_w: f32) -> String {
        if self.measure(g, text, st) <= max_w {
            return text.to_string();
        }
        let dots = self.measure(g, "…", st);
        let mut out = String::new();
        let mut w = 0.0;
        let mut buf = [0u8; 4];
        for ch in text.chars() {
            let cw = self.measure(g, ch.encode_utf8(&mut buf), st) + st.tracking;
            if w + cw + dots > max_w {
                break;
            }
            w += cw;
            out.push(ch);
        }
        let mut out = out.trim_end().to_string();
        out.push('…');
        out
    }

    pub fn line(&mut self, g: &mut Gfx, r: Rect, text: &str, st: Style, c: Color, align: Align) {
        let t = self.ellipsize(g, text, st, r.w);
        let w = self.measure(g, &t, st);
        let x = match align {
            Align::Left => r.x,
            Align::Center => r.cx() - w * 0.5,
            Align::Right => r.right() - w,
        };
        self.draw(g, x, r.cy() - st.line * 0.5, &t, st, c);
    }

    pub fn wrap(&mut self, g: &Gfx, text: &str, st: Style, max_w: f32) -> Vec<String> {
        let mut lines = Vec::new();
        for para in text.split('\n') {
            let mut cur = String::new();
            for word in para.split(' ').filter(|w| !w.is_empty()) {
                let trial = if cur.is_empty() {
                    word.to_string()
                } else {
                    format!("{cur} {word}")
                };
                if !cur.is_empty() && self.measure(g, &trial, st) > max_w {
                    lines.push(std::mem::replace(&mut cur, word.to_string()));
                } else {
                    cur = trial;
                }
            }
            lines.push(cur);
        }
        lines
    }

    pub fn symbol_fit(&self, ch: char, r: Rect, w: Weight) -> Rect {
        let b = self.faces[w.index()].metrics(ch, 100.0).bounds;
        if b.width <= 0.0 || b.height <= 0.0 {
            return r;
        }
        let k = (r.w / b.width).min(r.h / b.height);
        Rect::centered(r.cx(), r.cy(), b.width * k, b.height * k)
    }

    pub fn symbol(&mut self, g: &mut Gfx, ch: char, r: Rect, w: Weight, c: Color) {
        let s = g.scale;
        let face = w.index();
        let probe = self.faces[face].metrics(ch, 100.0).bounds;
        if probe.width <= 0.0 || probe.height <= 0.0 {
            return;
        }
        let fit = (r.w * s / probe.width).min(r.h * s / probe.height) * 100.0;
        let gl = self.glyph(g, face, ch, fit.round().max(1.0));
        let cx = (r.cx() + g.offset_x) * s;
        let cy = (r.cy() + g.offset_y) * s;
        g.glyph(
            gl.slot,
            gl.w,
            gl.h,
            cx - gl.w as f32 * 0.5,
            cy - gl.h as f32 * 0.5,
            c,
        );
    }
}
