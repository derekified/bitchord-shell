use glow::HasContext;
use serde_json::Value;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::rc::Rc;

pub struct IconLibrary {
    gl: Rc<glow::Context>,
    dir: PathBuf,
    textures: HashMap<String, glow::Texture>,
    sizes: HashMap<String, (u32, u32)>,
    manifest: HashMap<String, String>,
}

impl IconLibrary {
    pub fn load(gl: Rc<glow::Context>, dir: PathBuf) -> Result<Self, String> {
        let mut manifest = HashMap::new();
        let manifest_path = dir.join("manifest.json");
        if manifest_path.is_file() {
            let raw = std::fs::read_to_string(&manifest_path).map_err(|e| e.to_string())?;
            let v: Value = serde_json::from_str(&raw).map_err(|e| e.to_string())?;
            if let Some(icons) = v.get("icons").and_then(|i| i.as_object()) {
                for (k, path) in icons {
                    if let Some(p) = path.as_str() {
                        manifest.insert(k.clone(), p.to_string());
                    }
                }
            }
        }

        let mut lib = Self {
            gl,
            dir,
            textures: HashMap::new(),
            sizes: HashMap::new(),
            manifest,
        };
        lib.scan_icons_dir();
        Ok(lib)
    }

    fn scan_icons_dir(&mut self) {
        let scan = [
            self.dir.clone(),
            self.dir.join("icons"),
            self.dir.join("status-icons"),
        ];
        for root in scan {
            if !root.is_dir() {
                continue;
            }
            let Ok(entries) = std::fs::read_dir(&root) else {
                continue;
            };
            for ent in entries.flatten() {
                let path = ent.path();
                if !path.is_file() {
                    continue;
                }
                let ext = path
                    .extension()
                    .and_then(|e| e.to_str())
                    .unwrap_or("")
                    .to_ascii_lowercase();
                if ext != "png" && ext != "webp" {
                    continue;
                }
                let stem = path
                    .file_stem()
                    .and_then(|s| s.to_str())
                    .unwrap_or("")
                    .to_string();
                if self.textures.contains_key(&stem) {
                    continue;
                }
                if let Err(e) = self.load_texture(&stem, &path) {
                    eprintln!("[bitchord-shell] icon {stem}: {e}");
                }
            }
        }
        for (key, rel) in std::mem::take(&mut self.manifest) {
            if self.textures.contains_key(&key) {
                self.manifest.insert(key, rel);
                continue;
            }
            let path = self.dir.join(&rel);
            if path.is_file() {
                let _ = self.load_texture(&key, &path);
            }
            self.manifest.insert(key, rel);
        }
    }

    fn load_texture(&mut self, key: &str, path: &Path) -> Result<(), String> {
        let img = image::open(path).map_err(|e| e.to_string())?;
        let rgba = img.to_rgba8();
        let (w, h) = rgba.dimensions();
        let tex = upload_tex(&self.gl, w as i32, h as i32, rgba.as_raw())?;
        self.sizes.insert(key.to_string(), (w, h));
        self.textures.insert(key.to_string(), tex);
        Ok(())
    }

    pub fn has(&self, name: &str) -> bool {
        self.textures.contains_key(name)
    }

    pub fn resolve(&self, names: &[&str]) -> Option<String> {
        names
            .iter()
            .find(|n| self.has(**n))
            .map(|s| (*s).to_string())
    }

    pub fn texture(&self, name: &str) -> Option<(glow::Texture, (u32, u32))> {
        self.textures
            .get(name)
            .map(|t| (*t, self.sizes.get(name).copied().unwrap_or((1, 1))))
    }

    pub fn loaded_count(&self) -> usize {
        self.textures.len()
    }
}

fn upload_tex(gl: &glow::Context, w: i32, h: i32, data: &[u8]) -> Result<glow::Texture, String> {
    unsafe {
        let tex = gl.create_texture().map_err(|e| e.to_string())?;
        gl.bind_texture(glow::TEXTURE_2D, Some(tex));
        gl.tex_parameter_i32(
            glow::TEXTURE_2D,
            glow::TEXTURE_MIN_FILTER,
            glow::LINEAR_MIPMAP_LINEAR as i32,
        );
        gl.tex_parameter_i32(
            glow::TEXTURE_2D,
            glow::TEXTURE_MAG_FILTER,
            glow::LINEAR as i32,
        );
        gl.tex_parameter_i32(
            glow::TEXTURE_2D,
            glow::TEXTURE_WRAP_S,
            glow::CLAMP_TO_EDGE as i32,
        );
        gl.tex_parameter_i32(
            glow::TEXTURE_2D,
            glow::TEXTURE_WRAP_T,
            glow::CLAMP_TO_EDGE as i32,
        );
        gl.tex_image_2d(
            glow::TEXTURE_2D,
            0,
            glow::RGBA as i32,
            w,
            h,
            0,
            glow::RGBA,
            glow::UNSIGNED_BYTE,
            glow::PixelUnpackData::Slice(Some(data)),
        );
        gl.generate_mipmap(glow::TEXTURE_2D);
        Ok(tex)
    }
}

pub fn icon_dir() -> PathBuf {
    if let Ok(p) = std::env::var("BITCHORD_ICON_DIR") {
        let path = PathBuf::from(&p);
        if path.is_dir() {
            return path;
        }
    }
    if let Ok(p) = std::env::var("BITCHORD_STATUS_ICONS") {
        let path = PathBuf::from(&p);
        if path.is_dir() {
            if path.ends_with("status-icons") {
                if let Some(parent) = path.parent() {
                    return parent.to_path_buf();
                }
            }
            return path;
        }
    }
    const SYSTEM: &str = "/usr/share/bitchord-shell/icons";
    if Path::new(SYSTEM).is_dir() {
        return PathBuf::from(SYSTEM);
    }
    const LEGACY: &str = "/usr/share/bitchord-shell/status-icons";
    if Path::new(LEGACY).is_dir() {
        return PathBuf::from("/usr/share/bitchord-shell");
    }
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("assets/theme")
}