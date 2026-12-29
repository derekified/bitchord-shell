use crate::theme::{Color, Rect};
use bytemuck::{Pod, Zeroable};
use glow::HasContext;
use std::collections::HashMap;

const ATLAS: u32 = 2048;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Vertex {
    pos: [f32; 2],
    local: [f32; 2],
    uv: [f32; 2],
    color: [f32; 4],
    half: [f32; 2],
    params: [f32; 4],
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct TexId(u32);

struct Tex {
    id: glow::Texture,
    w: u32,
    h: u32,
}

struct Target {
    fbo: glow::Framebuffer,
    tex: glow::Texture,
    w: i32,
    h: i32,
}

#[derive(Clone, Copy)]
pub struct AtlasSlot {
    pub x: u32,
    pub y: u32,
}

#[derive(Clone, Copy)]
pub struct Glass {
    pub frost: f32,
    pub lift: f32,
    pub gain: f32,
    pub curve: f32,
    pub saturation: f32,
    pub bezel: f32,
    pub pull: f32,
    pub dim: f32,
    pub split: f32,
    pub shine: f32,
    pub sheen: f32,
    pub hairline: f32,
    pub hairline_cap: f32,
    pub shadow: (f32, f32, f32),
    pub tint: Color,
    pub bottom_radius: Option<f32>,
    pub press: Option<(f32, f32, f32)>,
}

#[derive(Clone, Copy, Default, Debug)]
pub struct Levels {
    pub luma: f32,
    pub contrast: f32,
    pub bright: f32,
    pub detail: f32,
}

const PROBE_W: i32 = 48;
const PROBE_H: i32 = 96;

pub struct Gfx {
    gl: glow::Context,
    ui: glow::Program,
    blur: glow::Program,
    glass: glow::Program,
    vao: glow::VertexArray,
    vbo: glow::Buffer,
    empty_vao: glow::VertexArray,
    verts: Vec<Vertex>,
    atlas: glow::Texture,
    shelf: (u32, u32, u32),
    pub atlas_generation: u32,
    textures: HashMap<TexId, Tex>,
    next_tex: u32,
    bound_image: Option<TexId>,
    frame: Option<Target>,
    backdrop: Option<Target>,
    pyramid: Vec<Target>,
    blur_a: Vec<Target>,
    blur_b: Vec<Target>,
    probe: Option<Target>,
    probe_data: Option<Vec<u8>>,
    backdrop_ready: bool,
    blurred: Option<(usize, f32)>,
    dirty: Option<[f32; 4]>,
    uniforms: HashMap<(u8, &'static str), Option<glow::UniformLocation>>,
    pub fb_w: u32,
    pub fb_h: u32,
    pub scale: f32,
    pub width: f32,
    pub height: f32,
    clip: Vec<Rect>,
    pub offset_x: f32,
    pub offset_y: f32,
    pub opacity: f32,
}

fn program(gl: &glow::Context, vs: &str, fs: &str) -> Result<glow::Program, String> {
    unsafe {
        let p = gl.create_program()?;
        for (ty, src) in [(glow::VERTEX_SHADER, vs), (glow::FRAGMENT_SHADER, fs)] {
            let s = gl.create_shader(ty)?;
            gl.shader_source(s, src);
            gl.compile_shader(s);
            if !gl.get_shader_compile_status(s) {
                return Err(gl.get_shader_info_log(s));
            }
            gl.attach_shader(p, s);
            gl.delete_shader(s);
        }
        gl.link_program(p);
        if !gl.get_program_link_status(p) {
            return Err(gl.get_program_info_log(p));
        }
        Ok(p)
    }
}

unsafe fn texture(
    gl: &glow::Context,
    w: i32,
    h: i32,
    internal: u32,
    format: u32,
    data: Option<&[u8]>,
) -> glow::Texture {
    let t = gl.create_texture().unwrap();
    gl.bind_texture(glow::TEXTURE_2D, Some(t));
    gl.pixel_store_i32(glow::UNPACK_ALIGNMENT, 1);
    gl.tex_image_2d(
        glow::TEXTURE_2D,
        0,
        internal as i32,
        w,
        h,
        0,
        format,
        glow::UNSIGNED_BYTE,
        glow::PixelUnpackData::Slice(data),
    );
    for (k, v) in [
        (glow::TEXTURE_MIN_FILTER, glow::LINEAR),
        (glow::TEXTURE_MAG_FILTER, glow::LINEAR),
        (glow::TEXTURE_WRAP_S, glow::CLAMP_TO_EDGE),
        (glow::TEXTURE_WRAP_T, glow::CLAMP_TO_EDGE),
    ] {
        gl.tex_parameter_i32(glow::TEXTURE_2D, k, v as i32);
    }
    t
}

unsafe fn target(gl: &glow::Context, w: i32, h: i32) -> Target {
    let tex = texture(gl, w, h, glow::RGBA8, glow::RGBA, None);
    let fbo = gl.create_framebuffer().unwrap();
    gl.bind_framebuffer(glow::FRAMEBUFFER, Some(fbo));
    gl.framebuffer_texture_2d(
        glow::FRAMEBUFFER,
        glow::COLOR_ATTACHMENT0,
        glow::TEXTURE_2D,
        Some(tex),
        0,
    );
    Target { fbo, tex, w, h }
}

impl Gfx {
    pub fn new(gl: glow::Context) -> Result<Self, String> {
        let ui = program(
            &gl,
            include_str!("../shaders/ui.vert"),
            include_str!("../shaders/ui.frag"),
        )?;
        let blur = program(
            &gl,
            include_str!("../shaders/fullscreen.vert"),
            include_str!("../shaders/blur.frag"),
        )?;
        let glass = program(
            &gl,
            include_str!("../shaders/fullscreen.vert"),
            include_str!("../shaders/glass.frag"),
        )?;
        unsafe {
            let vao = gl.create_vertex_array()?;
            let vbo = gl.create_buffer()?;
            gl.bind_vertex_array(Some(vao));
            gl.bind_buffer(glow::ARRAY_BUFFER, Some(vbo));
            let stride = std::mem::size_of::<Vertex>() as i32;
            let mut off = 0;
            for (i, n) in [2, 2, 2, 4, 2, 4].into_iter().enumerate() {
                gl.enable_vertex_attrib_array(i as u32);
                gl.vertex_attrib_pointer_f32(i as u32, n, glow::FLOAT, false, stride, off);
                off += n * 4;
            }
            let empty_vao = gl.create_vertex_array()?;
            gl.bind_vertex_array(None);
            let zero = vec![0u8; (ATLAS * ATLAS) as usize];
            let atlas = texture(
                &gl,
                ATLAS as i32,
                ATLAS as i32,
                glow::R8,
                glow::RED,
                Some(&zero),
            );
            gl.use_program(Some(ui));
            gl.uniform_1_i32(gl.get_uniform_location(ui, "u_atlas").as_ref(), 0);
            gl.uniform_1_i32(gl.get_uniform_location(ui, "u_image").as_ref(), 1);
            gl.use_program(Some(blur));
            gl.uniform_1_i32(gl.get_uniform_location(blur, "u_tex").as_ref(), 0);
            gl.use_program(Some(glass));
            gl.uniform_1_i32(gl.get_uniform_location(glass, "u_blur").as_ref(), 0);
            gl.uniform_1_i32(gl.get_uniform_location(glass, "u_sharp").as_ref(), 1);
            gl.blend_func_separate(
                glow::SRC_ALPHA,
                glow::ONE_MINUS_SRC_ALPHA,
                glow::ONE,
                glow::ONE_MINUS_SRC_ALPHA,
            );
            Ok(Gfx {
                gl,
                ui,
                blur,
                glass,
                vao,
                vbo,
                empty_vao,
                verts: Vec::with_capacity(16384),
                atlas,
                shelf: (1, 1, 0),
                atlas_generation: 0,
                textures: HashMap::new(),
                next_tex: 0,
                bound_image: None,
                frame: None,
                backdrop: None,
                pyramid: Vec::new(),
                blur_a: Vec::new(),
                blur_b: Vec::new(),
                probe: None,
                probe_data: None,
                backdrop_ready: false,
                blurred: None,
                dirty: None,
                uniforms: HashMap::new(),
                fb_w: 1,
                fb_h: 1,
                scale: 1.0,
                width: 390.0,
                height: 844.0,
                clip: Vec::new(),
                offset_x: 0.0,
                offset_y: 0.0,
                opacity: 1.0,
            })
        }
    }

    pub fn resize(&mut self, w: u32, h: u32) {
        let (w, h) = (w.max(1), h.max(1));
        if self.frame.is_some() && w == self.fb_w && h == self.fb_h {
            return;
        }
        self.fb_w = w;
        self.fb_h = h;
        let short = w.min(h) as f32;
        self.scale = short / 390.0;
        self.width = w as f32 / self.scale;
        self.height = h as f32 / self.scale;
        unsafe {
            let old = [self.frame.take(), self.backdrop.take(), self.probe.take()]
                .into_iter()
                .flatten()
                .chain(self.pyramid.drain(..))
                .chain(self.blur_a.drain(..))
                .chain(self.blur_b.drain(..));
            for t in old {
                self.gl.delete_framebuffer(t.fbo);
                self.gl.delete_texture(t.tex);
            }
            let (w, h) = (w as i32, h as i32);
            self.frame = Some(target(&self.gl, w, h));
            self.backdrop = Some(target(&self.gl, w, h));
            self.probe = Some(target(&self.gl, PROBE_W, PROBE_H));
            let (mut lw, mut lh) = (w, h);
            for _ in 0..5 {
                lw = ((lw + 1) / 2).max(1);
                lh = ((lh + 1) / 2).max(1);
                self.pyramid.push(target(&self.gl, lw, lh));
                self.blur_a.push(target(&self.gl, lw, lh));
                self.blur_b.push(target(&self.gl, lw, lh));
            }
            self.backdrop_ready = false;
            self.blurred = None;
        }
        self.reset_atlas();
    }

    fn reset_atlas(&mut self) {
        self.shelf = (1, 1, 0);
        self.atlas_generation += 1;
    }

    pub fn atlas_insert(&mut self, w: u32, h: u32, data: &[u8]) -> AtlasSlot {
        let (mut x, mut y, mut row) = self.shelf;
        if x + w + 1 >= ATLAS {
            x = 1;
            y += row + 1;
            row = 0;
        }
        if y + h + 1 >= ATLAS {
            self.flush();
            self.reset_atlas();
            (x, y, row) = self.shelf;
        }
        unsafe {
            self.gl.active_texture(glow::TEXTURE0);
            self.gl.bind_texture(glow::TEXTURE_2D, Some(self.atlas));
            self.gl.pixel_store_i32(glow::UNPACK_ALIGNMENT, 1);
            self.gl.tex_sub_image_2d(
                glow::TEXTURE_2D,
                0,
                x as i32,
                y as i32,
                w as i32,
                h as i32,
                glow::RED,
                glow::UNSIGNED_BYTE,
                glow::PixelUnpackData::Slice(Some(data)),
            );
        }
        self.shelf = (x + w + 1, y, row.max(h));
        AtlasSlot { x, y }
    }

    pub fn upload(&mut self, img: &image::RgbaImage) -> TexId {
        self.flush();
        let (w, h) = img.dimensions();
        let id = unsafe {
            self.gl.active_texture(glow::TEXTURE1);
            let t = texture(
                &self.gl,
                w as i32,
                h as i32,
                glow::RGBA8,
                glow::RGBA,
                Some(img.as_raw()),
            );
            self.gl.generate_mipmap(glow::TEXTURE_2D);
            self.gl.tex_parameter_i32(
                glow::TEXTURE_2D,
                glow::TEXTURE_MIN_FILTER,
                glow::LINEAR_MIPMAP_LINEAR as i32,
            );
            t
        };
        self.bound_image = None;
        self.next_tex += 1;
        let key = TexId(self.next_tex);
        self.textures.insert(key, Tex { id, w, h });
        key
    }

    pub fn release(&mut self, key: TexId) {
        self.flush();
        if let Some(t) = self.textures.remove(&key) {
            unsafe { self.gl.delete_texture(t.id) };
        }
        self.bound_image = None;
    }

    pub fn tex_size(&self, key: TexId) -> (f32, f32) {
        self.textures
            .get(&key)
            .map(|t| (t.w as f32, t.h as f32))
            .unwrap_or((1.0, 1.0))
    }

    pub fn begin(&mut self, clear: Color) {
        self.clip.clear();
        self.offset_x = 0.0;
        self.offset_y = 0.0;
        self.opacity = 1.0;
        self.backdrop_ready = false;
        self.dirty = None;
        self.bind_frame();
        unsafe {
            self.gl.disable(glow::SCISSOR_TEST);
            self.gl.clear_color(clear.r, clear.g, clear.b, 1.0);
            self.gl.clear(glow::COLOR_BUFFER_BIT);
        }
    }

    fn bind_frame(&self) {
        let f = self.frame.as_ref().unwrap();
        unsafe {
            self.gl.bind_framebuffer(glow::FRAMEBUFFER, Some(f.fbo));
            self.gl.viewport(0, 0, f.w, f.h);
            self.gl.enable(glow::BLEND);
        }
    }

    pub fn present(&mut self) {
        self.flush();
        let f = self.frame.as_ref().unwrap();
        unsafe {
            self.gl.disable(glow::SCISSOR_TEST);
            self.gl
                .bind_framebuffer(glow::READ_FRAMEBUFFER, Some(f.fbo));
            self.gl.bind_framebuffer(glow::DRAW_FRAMEBUFFER, None);
            self.gl.blit_framebuffer(
                0,
                0,
                f.w,
                f.h,
                0,
                0,
                f.w,
                f.h,
                glow::COLOR_BUFFER_BIT,
                glow::NEAREST,
            );
        }
    }

    pub fn read_pixels(&mut self) -> image::RgbaImage {
        self.flush();
        let f = self.frame.as_ref().unwrap();
        let (w, h) = (f.w as u32, f.h as u32);
        let mut buf = vec![0u8; (w * h * 4) as usize];
        unsafe {
            self.gl.bind_framebuffer(glow::FRAMEBUFFER, Some(f.fbo));
            self.gl.pixel_store_i32(glow::PACK_ALIGNMENT, 1);
            self.gl.read_pixels(
                0,
                0,
                f.w,
                f.h,
                glow::RGBA,
                glow::UNSIGNED_BYTE,
                glow::PixelPackData::Slice(Some(&mut buf)),
            );
        }
        let mut img = image::RgbaImage::from_raw(w, h, buf).unwrap();
        image::imageops::flip_vertical_in_place(&mut img);
        for p in img.pixels_mut() {
            p.0[3] = 255;
        }
        img
    }

    fn flush(&mut self) {
        if self.verts.is_empty() {
            return;
        }
        unsafe {
            let gl = &self.gl;
            gl.use_program(Some(self.ui));
            gl.uniform_2_f32(
                gl.get_uniform_location(self.ui, "u_screen").as_ref(),
                self.fb_w as f32,
                self.fb_h as f32,
            );
            gl.active_texture(glow::TEXTURE0);
            gl.bind_texture(glow::TEXTURE_2D, Some(self.atlas));
            gl.active_texture(glow::TEXTURE1);
            let img = self
                .bound_image
                .and_then(|k| self.textures.get(&k))
                .map(|t| t.id)
                .unwrap_or(self.atlas);
            gl.bind_texture(glow::TEXTURE_2D, Some(img));
            gl.bind_vertex_array(Some(self.vao));
            gl.bind_buffer(glow::ARRAY_BUFFER, Some(self.vbo));
            gl.buffer_data_u8_slice(
                glow::ARRAY_BUFFER,
                bytemuck::cast_slice(&self.verts),
                glow::STREAM_DRAW,
            );
            gl.draw_arrays(glow::TRIANGLES, 0, self.verts.len() as i32);
        }
        self.verts.clear();
    }

    pub fn push_clip(&mut self, r: Rect) {
        self.flush();
        let mut r = r.offset(self.offset_x, self.offset_y);
        if let Some(prev) = self.clip.last() {
            r = r.intersect(*prev);
        }
        self.clip.push(r);
        self.apply_clip();
    }

    pub fn pop_clip(&mut self) {
        self.flush();
        self.clip.pop();
        self.apply_clip();
    }

    fn apply_clip(&self) {
        unsafe {
            match self.clip.last() {
                Some(r) => {
                    let s = self.scale;
                    let x = (r.x * s).floor() as i32;
                    let y = (r.y * s).floor() as i32;
                    let w = (r.w * s).ceil().max(0.0) as i32;
                    let h = (r.h * s).ceil().max(0.0) as i32;
                    self.gl.enable(glow::SCISSOR_TEST);
                    self.gl.scissor(x, self.fb_h as i32 - (y + h), w, h);
                }
                None => self.gl.disable(glow::SCISSOR_TEST),
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn quad(
        &mut self,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        pad: f32,
        uv: [f32; 4],
        top: Color,
        bottom: Color,
        params: [f32; 4],
    ) {
        let (hw, hh) = (w * 0.5, h * 0.5);
        let (cx, cy) = (x + hw, y + hh);
        let o = self.opacity;
        if o <= 0.0 || (top.a <= 0.0 && bottom.a <= 0.0) {
            return;
        }
        self.mark_dirty(x - pad, y - pad, x + w + pad, y + h + pad);
        let c0 = [top.r, top.g, top.b, top.a * o];
        let c1 = [bottom.r, bottom.g, bottom.b, bottom.a * o];
        let du = (uv[2] - uv[0]) / w.max(1e-3) * pad;
        let dv = (uv[3] - uv[1]) / h.max(1e-3) * pad;
        let v = |sx: f32, sy: f32, u: f32, t: f32, color: [f32; 4]| Vertex {
            pos: [cx + sx * (hw + pad), cy + sy * (hh + pad)],
            local: [sx * (hw + pad), sy * (hh + pad)],
            uv: [u, t],
            color,
            half: [hw, hh],
            params,
        };
        let a = v(-1.0, -1.0, uv[0] - du, uv[1] - dv, c0);
        let b = v(1.0, -1.0, uv[2] + du, uv[1] - dv, c0);
        let c = v(1.0, 1.0, uv[2] + du, uv[3] + dv, c1);
        let d = v(-1.0, 1.0, uv[0] - du, uv[3] + dv, c1);
        self.verts.extend_from_slice(&[a, b, c, a, c, d]);
    }

    fn px(&self, r: Rect) -> (f32, f32, f32, f32) {
        let s = self.scale;
        (
            (r.x + self.offset_x) * s,
            (r.y + self.offset_y) * s,
            r.w * s,
            r.h * s,
        )
    }

    pub fn rect(&mut self, r: Rect, radius: f32, c: Color) {
        self.gradient(r, radius, c, c);
    }

    pub fn gradient(&mut self, r: Rect, radius: f32, top: Color, bottom: Color) {
        if r.w <= 0.0 || r.h <= 0.0 {
            return;
        }
        let (x, y, w, h) = self.px(r);
        let rad = (radius * self.scale).min(w * 0.5).min(h * 0.5);
        self.quad(x, y, w, h, 1.0, [0.0; 4], top, bottom, [rad, 0.0, 0.0, 0.0]);
    }

    pub fn squircle(&mut self, r: Rect, extent: f32, top: Color, bottom: Color) {
        let (x, y, w, h) = self.px(r);
        let rad = (extent * self.scale).min(w * 0.5).min(h * 0.5);
        self.quad(
            x,
            y,
            w,
            h,
            1.0,
            [0.0; 4],
            top,
            bottom,
            [rad, 0.0, 0.0, -1.0],
        );
    }

    pub fn spoke(&mut self, cx: f32, cy: f32, len: f32, width: f32, angle: f32, c: Color) {
        let s = self.scale;
        let half = len * 0.5 * s;
        let x = (cx + self.offset_x) * s - half;
        let y = (cy + self.offset_y) * s - half;
        self.quad(
            x,
            y,
            half * 2.0,
            half * 2.0,
            1.0,
            [0.0; 4],
            c,
            c,
            [width * 0.5 * s, 5.0, angle, 0.0],
        );
    }

    pub fn stroke(&mut self, r: Rect, radius: f32, width: f32, c: Color) {
        let (x, y, w, h) = self.px(r);
        let rad = (radius * self.scale).min(w * 0.5).min(h * 0.5);
        self.quad(
            x,
            y,
            w,
            h,
            1.0,
            [0.0; 4],
            c,
            c,
            [rad, 0.0, (width * self.scale).max(1.0), 0.0],
        );
    }

    pub fn shadow(&mut self, r: Rect, radius: f32, blur: f32, dy: f32, c: Color) {
        let (x, y, w, h) = self.px(r.offset(0.0, dy));
        let rad = (radius * self.scale).min(w * 0.5).min(h * 0.5);
        let b = (blur * self.scale * 0.5).max(0.5);
        self.quad(
            x,
            y,
            w,
            h,
            b * 3.0 + 1.0,
            [0.0; 4],
            c,
            c,
            [rad, 3.0, b, 0.0],
        );
    }

    pub fn circle(&mut self, cx: f32, cy: f32, d: f32, c: Color) {
        self.rect(Rect::new(cx - d * 0.5, cy - d * 0.5, d, d), d * 0.5, c);
    }

    pub fn hairline(&mut self, x: f32, y: f32, w: f32, c: Color) {
        let s = self.scale;
        let t = (s / 3.0).max(1.0).round();
        let py = ((y + self.offset_y) * s).round();
        self.quad(
            (x + self.offset_x) * s,
            py,
            w * s,
            t,
            0.0,
            [0.0; 4],
            c,
            c,
            [0.0; 4],
        );
    }

    pub fn glyph(&mut self, slot: AtlasSlot, gw: u32, gh: u32, px: f32, py: f32, c: Color) {
        let a = ATLAS as f32;
        let uv = [
            slot.x as f32 / a,
            slot.y as f32 / a,
            (slot.x + gw) as f32 / a,
            (slot.y + gh) as f32 / a,
        ];
        self.quad(
            px.round(),
            py.round(),
            gw as f32,
            gh as f32,
            0.0,
            uv,
            c,
            c,
            [0.0, 1.0, 0.0, 0.0],
        );
    }

    fn bind_image(&mut self, key: TexId) -> bool {
        if !self.textures.contains_key(&key) {
            return false;
        }
        if self.bound_image != Some(key) {
            self.flush();
            self.bound_image = Some(key);
        }
        true
    }

    pub fn image(&mut self, key: TexId, r: Rect, radius: f32, alpha: f32) {
        self.image_inner(key, r, radius, alpha, 0.0);
    }

    pub fn image_fade(&mut self, key: TexId, r: Rect, fade: f32, alpha: f32) {
        self.image_inner(key, r, 0.0, alpha, fade);
    }

    fn image_inner(&mut self, key: TexId, r: Rect, radius: f32, alpha: f32, fade: f32) {
        if !self.bind_image(key) {
            return;
        }
        let (tw, th) = self.tex_size(key);
        let (ta, ra) = (tw / th, r.w / r.h.max(1e-3));
        let uv = if ta > ra {
            let u = ra / ta;
            [(1.0 - u) * 0.5, 0.0, (1.0 + u) * 0.5, 1.0]
        } else {
            let v = ta / ra;
            [0.0, (1.0 - v) * 0.5, 1.0, (1.0 + v) * 0.5]
        };
        let (x, y, w, h) = self.px(r);
        let rad = (radius * self.scale).min(w * 0.5).min(h * 0.5);
        let c = Color::white(alpha);
        self.quad(x, y, w, h, 0.0, uv, c, c, [rad, 2.0, fade, 0.0]);
    }

    pub fn mask(&mut self, key: TexId, r: Rect, uv: [f32; 4], c: Color) {
        if !self.bind_image(key) {
            return;
        }
        let (x, y, w, h) = self.px(r);
        self.quad(x, y, w, h, 0.0, uv, c, c, [0.0, 4.0, 0.0, 0.0]);
    }

    fn mark_dirty(&mut self, x0: f32, y0: f32, x1: f32, y1: f32) {
        let (mut x0, mut y0, mut x1, mut y1) = (x0, y0, x1, y1);
        if let Some(c) = self.clip.last() {
            let s = self.scale;
            x0 = x0.max(c.x * s);
            y0 = y0.max(c.y * s);
            x1 = x1.min(c.right() * s);
            y1 = y1.min(c.bottom() * s);
            if x1 <= x0 || y1 <= y0 {
                return;
            }
        }
        self.dirty = Some(match self.dirty {
            Some([a, b, c, d]) => [a.min(x0), b.min(y0), c.max(x1), d.max(y1)],
            None => [x0, y0, x1, y1],
        });
    }

    fn loc(&mut self, which: u8, name: &'static str) -> Option<glow::UniformLocation> {
        let prog = if which == 0 { self.blur } else { self.glass };
        let gl = &self.gl;
        *self
            .uniforms
            .entry((which, name))
            .or_insert_with(|| unsafe { gl.get_uniform_location(prog, name) })
    }

    fn pass(
        &mut self,
        src: glow::Texture,
        dst: (glow::Framebuffer, i32, i32),
        texel: (f32, f32),
        sigma: f32,
    ) {
        let t = self.loc(0, "u_texel");
        let sg = self.loc(0, "u_sigma");
        let gm = self.loc(0, "u_gamma");
        unsafe {
            let gl = &self.gl;
            gl.bind_framebuffer(glow::FRAMEBUFFER, Some(dst.0));
            gl.viewport(0, 0, dst.1, dst.2);
            gl.bind_texture(glow::TEXTURE_2D, Some(src));
            gl.uniform_2_f32(t.as_ref(), texel.0, texel.1);
            gl.uniform_1_f32(sg.as_ref(), sigma);
            gl.uniform_1_f32(gm.as_ref(), 1.0);
            gl.draw_arrays(glow::TRIANGLES, 0, 3);
        }
    }

    fn begin_passes(&mut self) {
        self.flush();
        unsafe {
            let gl = &self.gl;
            gl.disable(glow::SCISSOR_TEST);
            gl.disable(glow::BLEND);
            gl.use_program(Some(self.blur));
            gl.bind_vertex_array(Some(self.empty_vao));
            gl.active_texture(glow::TEXTURE0);
        }
    }

    fn end_passes(&self) {
        self.bind_frame();
        self.apply_clip();
    }

    fn capture(&mut self) {
        self.begin_passes();
        let f = self.frame.as_ref().unwrap();
        let b = self.backdrop.as_ref().unwrap();
        let (mut src, mut sw, mut sh) = (b.tex, b.w, b.h);
        unsafe {
            let gl = &self.gl;
            gl.bind_framebuffer(glow::READ_FRAMEBUFFER, Some(f.fbo));
            gl.bind_framebuffer(glow::DRAW_FRAMEBUFFER, Some(b.fbo));
            gl.blit_framebuffer(
                0,
                0,
                f.w,
                f.h,
                0,
                0,
                f.w,
                f.h,
                glow::COLOR_BUFFER_BIT,
                glow::NEAREST,
            );
        }
        for i in 0..self.pyramid.len() {
            let l = &self.pyramid[i];
            let (dst, tex) = ((l.fbo, l.w, l.h), l.tex);
            self.pass(src, dst, (0.5 / sw as f32, 0.5 / sh as f32), 0.0);
            (src, sw, sh) = (tex, dst.1, dst.2);
        }
        self.end_passes();
        self.backdrop_ready = true;
        self.blurred = None;
        self.probe_data = None;
        self.dirty = None;
    }

    fn ensure_backdrop(&mut self, x0: f32, y0: f32, x1: f32, y1: f32) {
        let stale = self
            .dirty
            .is_some_and(|[a, b, c, d]| a < x1 && c > x0 && b < y1 && d > y0);
        if !self.backdrop_ready || stale {
            self.capture();
        }
    }

    fn blur_level(&mut self, sigma_px: f32) -> glow::Texture {
        let mut level = 0;
        while level + 1 < self.pyramid.len() {
            let k = self.pyramid[level].w as f32 / self.fb_w as f32;
            if sigma_px * k <= 4.0 {
                break;
            }
            level += 1;
        }
        let k = self.pyramid[level].w as f32 / self.fb_w as f32;
        let sigma = (sigma_px * k).clamp(0.3, 4.5);
        if let Some((l, s)) = self.blurred {
            if l == level && (s - sigma).abs() < 0.05 {
                return self.blur_a[level].tex;
            }
        }
        self.begin_passes();
        let src = self.pyramid[level].tex;
        let a = &self.blur_a[level];
        let b = &self.blur_b[level];
        let (ad, at, bd, bt) = ((a.fbo, a.w, a.h), a.tex, (b.fbo, b.w, b.h), b.tex);
        self.pass(src, bd, (1.0 / ad.1 as f32, 0.0), sigma);
        self.pass(bt, ad, (0.0, 1.0 / ad.2 as f32), sigma);
        self.end_passes();
        self.blurred = Some((level, sigma));
        at
    }

    pub fn levels(&mut self, r: Rect) -> Levels {
        let (x, y, w, h) = self.px(r);
        self.ensure_backdrop(x, y, x + w, y + h);
        if self.probe_data.is_none() {
            self.begin_passes();
            let l = &self.pyramid[3];
            let (src, lw, lh) = (l.tex, l.w, l.h);
            let p = self.probe.as_ref().unwrap();
            let dst = (p.fbo, p.w, p.h);
            self.pass(src, dst, (0.5 / lw as f32, 0.5 / lh as f32), 0.0);
            let mut buf = vec![0u8; (PROBE_W * PROBE_H * 4) as usize];
            unsafe {
                self.gl.pixel_store_i32(glow::PACK_ALIGNMENT, 1);
                self.gl.read_pixels(
                    0,
                    0,
                    PROBE_W,
                    PROBE_H,
                    glow::RGBA,
                    glow::UNSIGNED_BYTE,
                    glow::PixelPackData::Slice(Some(&mut buf)),
                );
            }
            self.end_passes();
            self.probe_data = Some(buf);
        }
        let data = self.probe_data.as_ref().unwrap();
        let at = |px: i32, py: i32| {
            let px = px.clamp(0, PROBE_W - 1);
            let py = PROBE_H - 1 - py.clamp(0, PROBE_H - 1);
            let i = ((py * PROBE_W + px) * 4) as usize;
            (0.2126 * data[i] as f32 + 0.7152 * data[i + 1] as f32 + 0.0722 * data[i + 2] as f32)
                / 255.0
        };
        let (mut sum, mut sq, mut bright, mut detail) = (0.0, 0.0, 0.0, 0.0);
        let n = 8;
        for j in 0..n {
            for i in 0..n {
                let fx = x + w * (i as f32 + 0.5) / n as f32;
                let fy = y + h * (j as f32 + 0.5) / n as f32;
                let px = (fx / self.fb_w as f32 * PROBE_W as f32) as i32;
                let py = (fy / self.fb_h as f32 * PROBE_H as f32) as i32;
                let l = at(px, py);
                sum += l;
                sq += l * l;
                if l >= 0.6 {
                    bright += 1.0;
                }
                detail += (at(px + 1, py) - l).abs() + (at(px, py + 1) - l).abs();
            }
        }
        let c = (n * n) as f32;
        let luma = sum / c;
        Levels {
            luma,
            contrast: (2.0 * (sq / c - luma * luma).max(0.0).sqrt()).min(1.0),
            bright: bright / c,
            detail: (4.0 * detail / c).min(1.0),
        }
    }

    fn draw_glass(
        &mut self,
        blur: glow::Texture,
        bounds: [f32; 4],
        params: &[(&'static str, [f32; 4])],
    ) {
        let sharp = self.backdrop.as_ref().unwrap().tex;
        let screen = self.loc(1, "u_screen");
        let scale = self.loc(1, "u_scale");
        let locs: Vec<_> = params.iter().map(|(n, v)| (self.loc(1, n), *v)).collect();
        let [mut x0, mut y0, mut x1, mut y1] = bounds;
        if let Some(c) = self.clip.last() {
            let s = self.scale;
            x0 = x0.max(c.x * s);
            y0 = y0.max(c.y * s);
            x1 = x1.min(c.right() * s);
            y1 = y1.min(c.bottom() * s);
        }
        let (sx, sy) = (x0.floor() as i32, y0.floor() as i32);
        let (sw, sh) = (x1.ceil() as i32 - sx, y1.ceil() as i32 - sy);
        if sw <= 0 || sh <= 0 {
            return;
        }
        unsafe {
            let gl = &self.gl;
            gl.use_program(Some(self.glass));
            gl.uniform_2_f32(screen.as_ref(), self.fb_w as f32, self.fb_h as f32);
            gl.uniform_1_f32(scale.as_ref(), self.scale);
            for (l, v) in locs {
                gl.uniform_4_f32(l.as_ref(), v[0], v[1], v[2], v[3]);
            }
            gl.active_texture(glow::TEXTURE1);
            gl.bind_texture(glow::TEXTURE_2D, Some(sharp));
            gl.active_texture(glow::TEXTURE0);
            gl.bind_texture(glow::TEXTURE_2D, Some(blur));
            gl.bind_vertex_array(Some(self.empty_vao));
            gl.enable(glow::SCISSOR_TEST);
            gl.scissor(sx, self.fb_h as i32 - (sy + sh), sw, sh);
            gl.draw_arrays(glow::TRIANGLES, 0, 3);
        }
        self.apply_clip();
    }

    pub fn glass(&mut self, r: Rect, radius: f32, g: &Glass) {
        if r.w <= 0.5 || r.h <= 0.5 || self.opacity <= 0.0 {
            return;
        }
        let (x, y, w, h) = self.px(r);
        let s = self.scale;
        let reach = g.frost * 2.0 * s;
        self.ensure_backdrop(x - reach, y - reach, x + w + reach, y + h + reach);
        self.flush();
        let blur = if g.frost > 0.0 {
            self.blur_level(g.frost * s)
        } else {
            self.backdrop.as_ref().unwrap().tex
        };
        let lim = (w * 0.5).min(h * 0.5);
        let top = (radius * s).min(lim);
        let bottom = (g.bottom_radius.unwrap_or(radius) * s).min(lim);
        let (dy, sigma, alpha) = g.shadow;
        let pad = (sigma * 3.0 + dy + 3.0) * s;
        let press = match g.press {
            Some((px, py, k)) if k > 0.0 => {
                let rad = (r.w.max(r.h) * 0.9).clamp(36.0, 180.0) * s;
                [(px + self.offset_x) * s, (py + self.offset_y) * s, rad, k]
            }
            _ => [0.0; 4],
        };
        let params = [
            ("u_panel", [x, y, w, h]),
            ("u_shape", [top, bottom, 0.0, self.opacity]),
            ("u_face", [g.lift, g.gain, g.curve, g.saturation]),
            ("u_bend", [g.bezel, g.pull, g.dim.clamp(0.0, 1.0), 1.0]),
            ("u_light", [g.shine, g.sheen, g.hairline, g.hairline_cap]),
            ("u_cast", [dy, sigma, alpha, 0.0]),
            ("u_tint", [g.tint.r, g.tint.g, g.tint.b, g.tint.a]),
            ("u_press", press),
            ("u_extra", [g.frost, g.split, 0.0, 0.0]),
        ];
        self.draw_glass(blur, [x - pad, y - pad, x + w + pad, y + h + pad], &params);
        self.mark_dirty(x, y, x + w, y + h);
    }

    pub fn scroll_edge(&mut self, r: Rect, solid: f32, blur: f32, tint: Color, opacity: f32) {
        if opacity <= 0.0 || r.h <= 0.0 {
            return;
        }
        let (x, y, w, h) = self.px(r);
        self.ensure_backdrop(x, y, x + w, y + h);
        self.flush();
        let tex = self.blur_level(blur * self.scale);
        let params = [
            ("u_panel", [x, y, w, h]),
            ("u_shape", [0.0, 0.0, 0.0, opacity * self.opacity]),
            ("u_bend", [0.0, 0.0, 0.0, 1.0]),
            ("u_tint", [tint.r, tint.g, tint.b, tint.a]),
            ("u_extra", [blur, 0.0, 1.0, (solid / r.h).clamp(0.0, 0.99)]),
        ];
        self.draw_glass(tex, [x, y, x + w, y + h], &params);
        self.mark_dirty(x, y, x + w, y + h);
    }
}
