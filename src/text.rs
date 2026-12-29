use fontdue::{Font, FontSettings};
use glow::HasContext;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::rc::Rc;

pub struct TextEngine {
  atlas: glow::Texture,
  gl: Rc<glow::Context>,
  font: Font,
  font_label: String,
  cache: HashMap<(char, u32), GlyphSlot>,
  atlas_w: i32,
  atlas_h: i32,
  pen_x: u32,
  pen_y: u32,
  row_h: u32,
}

struct GlyphSlot {
  u0: f32,
  v0: f32,
  u1: f32,
  v1: f32,
  advance: f32,
  bearing_x: f32,
  bearing_y: f32,
  width: f32,
  height: f32,
}

impl TextEngine {
  pub fn new(gl: Rc<glow::Context>) -> Result<Self, String> {
    let (bytes, label) = load_sf_pro_font()?;
    let font = Font::from_bytes(bytes, FontSettings {
      scale: 48.0,
      ..FontSettings::default()
    })
    .map_err(|e| e.to_string())?;
    crate::log::info(format!("font: {label}"));
    let atlas_w = 2048;
    let atlas_h = 2048;
    let atlas = upload_atlas(&gl, atlas_w, atlas_h, &vec![0u8; (atlas_w * atlas_h * 4) as usize]);
    Ok(Self {
      atlas,
      gl,
      font,
      font_label: label,
      cache: HashMap::new(),
      atlas_w,
      atlas_h,
      pen_x: 0,
      pen_y: 0,
      row_h: 0,
    })
  }

  fn scale_for(&self, size: f32, px_scale: f32) -> f32 {
    (size * px_scale).max(12.0)
  }

  fn ensure_glyph(&mut self, ch: char, size: f32, px_scale: f32) -> GlyphSlot {
    let px = self.scale_for(size, px_scale) as u32;
    let key = (ch, px);
    if let Some(g) = self.cache.get(&key) {
      return g.clone();
    }
    let (metrics, bitmap) = self.font.rasterize(ch, px as f32);
    if ch == ' ' || bitmap.is_empty() {
      let slot = GlyphSlot {
        u0: 0.0,
        v0: 0.0,
        u1: 0.0,
        v1: 0.0,
        advance: metrics.advance_width * size / px as f32,
        bearing_x: 0.0,
        bearing_y: 0.0,
        width: 0.0,
        height: 0.0,
      };
      self.cache.insert(key, slot.clone());
      return slot;
    }
    let gw = metrics.width.max(1);
    let gh = metrics.height.max(1);
    if self.pen_x + gw as u32 + 2 > self.atlas_w as u32 {
      self.pen_x = 0;
      self.pen_y += self.row_h + 2;
      self.row_h = 0;
    }
    if self.pen_y + gh as u32 + 2 > self.atlas_h as u32 {
      self.pen_x = 0;
      self.pen_y = 0;
      self.row_h = 0;
      self.cache.clear();
    }
    let ox = self.pen_x;
    let oy = self.pen_y;
    self.blit_glyph(ox, oy, gw, gh, &bitmap);
    self.pen_x += gw as u32 + 2;
    self.row_h = self.row_h.max(gh as u32);
    let slot = GlyphSlot {
      u0: ox as f32 / self.atlas_w as f32,
      v0: oy as f32 / self.atlas_h as f32,
      u1: (ox + gw as u32) as f32 / self.atlas_w as f32,
      v1: (oy + gh as u32) as f32 / self.atlas_h as f32,
      advance: metrics.advance_width * size / px as f32,
      bearing_x: metrics.xmin as f32 * size / px as f32,
      bearing_y: metrics.ymin as f32 * size / px as f32,
      width: gw as f32 * size / px as f32,
      height: gh as f32 * size / px as f32,
    };
    self.cache.insert(key, slot.clone());
    slot
  }

  fn blit_glyph(&self, ox: u32, oy: u32, gw: usize, gh: usize, alpha: &[u8]) {
    let mut scratch = vec![0u8; gw * gh * 4];
    for y in 0..gh {
      for x in 0..gw {
        let a = alpha[y * gw + x];
        let i = (y * gw + x) * 4;
        scratch[i] = 255;
        scratch[i + 1] = 255;
        scratch[i + 2] = 255;
        scratch[i + 3] = a;
      }
    }
    unsafe {
      self.gl.bind_texture(glow::TEXTURE_2D, Some(self.atlas));
      self.gl.tex_sub_image_2d(
        glow::TEXTURE_2D,
        0,
        ox as i32,
        oy as i32,
        gw as i32,
        gh as i32,
        glow::RGBA,
        glow::UNSIGNED_BYTE,
        glow::PixelUnpackData::Slice(Some(&scratch)),
      );
    }
  }

  pub fn measure(&mut self, text: &str, size: f32, px_scale: f32) -> f32 {
    let mut w = 0.0_f32;
    for ch in text.chars() {
      let g = self.ensure_glyph(ch, size, px_scale);
      w += g.advance;
    }
    w
  }

  pub fn draw(
    &mut self,
    mut draw: impl FnMut(glow::Texture, f32, f32, f32, f32, [f32; 4], f32),
    x: f32,
    y: f32,
    text: &str,
    size: f32,
    px_scale: f32,
    alpha: f32,
  ) {
    let mut cx = x;
    let baseline = y + size * 0.82;
    for ch in text.chars() {
      let g = self.ensure_glyph(ch, size, px_scale);
      let gx = cx + g.bearing_x;
      let gy = baseline + g.bearing_y;
      draw(
        self.atlas,
        gx,
        gy,
        g.width,
        g.height,
        [g.u0, g.v0, g.u1, g.v1],
        alpha,
      );
      cx += g.advance;
    }
  }

  pub fn font_name(&self) -> &str {
    &self.font_label
  }
}

impl Clone for GlyphSlot {
  fn clone(&self) -> Self {
    Self {
      u0: self.u0,
      v0: self.v0,
      u1: self.u1,
      v1: self.v1,
      advance: self.advance,
      bearing_x: self.bearing_x,
      bearing_y: self.bearing_y,
      width: self.width,
      height: self.height,
    }
  }
}

fn load_sf_pro_font() -> Result<(Vec<u8>, String), String> {
  if let Ok(path) = std::env::var("BITCHORD_FONT_PATH") {
    let p = PathBuf::from(&path);
    if p.is_file() {
      let bytes = std::fs::read(&p).map_err(|e| e.to_string())?;
      return Ok((bytes, p.display().to_string()));
    }
  }
  let dirs = font_dirs();
  let prefer = [
    "SF-Pro-Text-Regular.otf",
    "SFProText-Regular.otf",
    "SF-Pro-Display-Regular.otf",
    "SFProDisplay-Regular.otf",
  ];
  for dir in &dirs {
    for name in prefer {
      let p = dir.join(name);
      if p.is_file() {
        let bytes = std::fs::read(&p).map_err(|e| e.to_string())?;
        return Ok((bytes, p.display().to_string()));
      }
    }
    if let Ok(read) = std::fs::read_dir(dir) {
      for ent in read.flatten() {
        let p = ent.path();
        if !p.is_file() {
          continue;
        }
        let low = p.file_name().and_then(|s| s.to_str()).unwrap_or("").to_lowercase();
        if low.contains("sf") && low.contains("pro") && (low.ends_with(".otf") || low.ends_with(".ttf"))
        {
          let bytes = std::fs::read(&p).map_err(|e| e.to_string())?;
          return Ok((bytes, p.display().to_string()));
        }
      }
    }
  }
  for fallback in [
    "/usr/share/fonts/TTF/SF-Pro-Text-Regular.otf",
    "/usr/share/fonts/opentype/sf-pro/SF-Pro-Text-Regular.otf",
    "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
  ] {
    let p = Path::new(fallback);
    if p.is_file() {
      crate::log::warn(format!(
        "SF Pro not found — using fallback {}",
        p.display()
      ));
      let bytes = std::fs::read(p).map_err(|e| e.to_string())?;
      return Ok((bytes, p.display().to_string()));
    }
  }
  Err(
    "no font: extract theme .deb (fonts/) or set BITCHORD_FONT_PATH to SF-Pro-Text-Regular.otf"
      .into(),
  )
}

fn font_dirs() -> Vec<PathBuf> {
  let mut out = Vec::new();
  if let Ok(d) = std::env::var("BITCHORD_FONT_DIR") {
    out.push(PathBuf::from(d));
  }
  out.push(PathBuf::from("/usr/share/bitchord-shell/fonts"));
  out.push(crate::design::assets_dir().join("theme/fonts"));
  out.push(crate::design::assets_dir().join("fonts"));
  out
}

fn upload_atlas(gl: &glow::Context, w: i32, h: i32, data: &[u8]) -> glow::Texture {
  unsafe {
    let tex = gl.create_texture().unwrap();
    gl.bind_texture(glow::TEXTURE_2D, Some(tex));
    gl.tex_parameter_i32(
      glow::TEXTURE_2D,
      glow::TEXTURE_MIN_FILTER,
      glow::LINEAR as i32,
    );
    gl.tex_parameter_i32(
      glow::TEXTURE_2D,
      glow::TEXTURE_MAG_FILTER,
      glow::LINEAR as i32,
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
    tex
  }
}