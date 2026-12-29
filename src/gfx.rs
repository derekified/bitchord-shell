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

pub struct Glass {
    pub tint: Color,
    pub rim: Color,
    pub saturate: f32,
    pub blur: f32,
}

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
    blur_a: Option<Target>,
    blur_b: Option<Target>,
    backdrop_ready: bool,
    pub fb_w: u32,
    pub fb_h: u32,
    pub scale: f32,
    pub width: f32,
    pub height: f32,
    clip: Vec<Rect>,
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
                blur_a: None,
                blur_b: None,
                backdrop_ready: false,
                fb_w: 1,
                fb_h: 1,
                scale: 1.0,
                width: 390.0,
                height: 844.0,
                clip: Vec::new(),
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
            for t in [self.frame.take(), self.blur_a.take(), self.blur_b.take()]
                .into_iter()
                .flatten()
            {
                self.gl.delete_framebuffer(t.fbo);
                self.gl.delete_texture(t.tex);
            }
            let (w, h) = (w as i32, h as i32);
            self.frame = Some(target(&self.gl, w, h));
            self.blur_a = Some(target(&self.gl, (w / 4).max(1), (h / 4).max(1)));
            self.blur_b = Some(target(&self.gl, (w / 4).max(1), (h / 4).max(1)));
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
        self.offset_y = 0.0;
        self.opacity = 1.0;
        self.backdrop_ready = false;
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
        let mut r = r.offset(0.0, self.offset_y);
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
        (r.x * s, (r.y + self.offset_y) * s, r.w * s, r.h * s)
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
        let b = blur * self.scale * 0.5;
        self.quad(x, y, w, h, b + 1.0, [0.0; 4], c, c, [rad, 3.0, b, 0.0]);
    }

    pub fn circle(&mut self, cx: f32, cy: f32, d: f32, c: Color) {
        self.rect(Rect::new(cx - d * 0.5, cy - d * 0.5, d, d), d * 0.5, c);
    }

    pub fn hairline(&mut self, x: f32, y: f32, w: f32, c: Color) {
        let s = self.scale;
        let t = (s / 3.0).max(1.0).round();
        let py = ((y + self.offset_y) * s).round();
        self.quad(x * s, py, w * s, t, 0.0, [0.0; 4], c, c, [0.0; 4]);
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

    pub fn capture_backdrop(&mut self, blur: f32) {
        self.flush();
        let f = self.frame.as_ref().unwrap();
        let a = self.blur_a.as_ref().unwrap();
        let b = self.blur_b.as_ref().unwrap();
        let sigma = (blur * self.scale / 4.0).max(0.5);
        let passes = 2;
        let step = sigma / (1.7 * (passes as f32).sqrt());
        unsafe {
            let gl = &self.gl;
            gl.disable(glow::SCISSOR_TEST);
            gl.disable(glow::BLEND);
            gl.bind_framebuffer(glow::READ_FRAMEBUFFER, Some(f.fbo));
            gl.bind_framebuffer(glow::DRAW_FRAMEBUFFER, Some(a.fbo));
            gl.blit_framebuffer(
                0,
                0,
                f.w,
                f.h,
                0,
                0,
                a.w,
                a.h,
                glow::COLOR_BUFFER_BIT,
                glow::LINEAR,
            );
            gl.use_program(Some(self.blur));
            gl.bind_vertex_array(Some(self.empty_vao));
            gl.viewport(0, 0, a.w, a.h);
            gl.active_texture(glow::TEXTURE0);
            let loc = gl.get_uniform_location(self.blur, "u_step");
            for _ in 0..passes {
                gl.bind_framebuffer(glow::FRAMEBUFFER, Some(b.fbo));
                gl.bind_texture(glow::TEXTURE_2D, Some(a.tex));
                gl.uniform_2_f32(loc.as_ref(), step / a.w as f32, 0.0);
                gl.draw_arrays(glow::TRIANGLES, 0, 3);
                gl.bind_framebuffer(glow::FRAMEBUFFER, Some(a.fbo));
                gl.bind_texture(glow::TEXTURE_2D, Some(b.tex));
                gl.uniform_2_f32(loc.as_ref(), 0.0, step / a.h as f32);
                gl.draw_arrays(glow::TRIANGLES, 0, 3);
            }
        }
        self.bind_frame();
        self.apply_clip();
        self.backdrop_ready = true;
    }

    pub fn glass(&mut self, r: Rect, radius: f32, g: &Glass) {
        if !self.backdrop_ready {
            self.capture_backdrop(g.blur);
        }
        self.flush();
        let (x, y, w, h) = self.px(r);
        let rad = (radius * self.scale).min(w * 0.5).min(h * 0.5);
        let a = self.blur_a.as_ref().unwrap();
        let s = self.scale;
        unsafe {
            let gl = &self.gl;
            gl.use_program(Some(self.glass));
            let u = |n: &str| gl.get_uniform_location(self.glass, n);
            gl.uniform_2_f32(u("u_screen").as_ref(), self.fb_w as f32, self.fb_h as f32);
            gl.uniform_4_f32(u("u_panel").as_ref(), x, y, w, h);
            gl.uniform_4_f32(u("u_tint").as_ref(), g.tint.r, g.tint.g, g.tint.b, g.tint.a);
            gl.uniform_4_f32(u("u_rim").as_ref(), g.rim.r, g.rim.g, g.rim.b, g.rim.a);
            let bezel = (10.0 * s).min(w.min(h) * 0.4);
            gl.uniform_4_f32(u("u_params").as_ref(), rad, g.saturate, bezel, 1.2 * s);
            gl.active_texture(glow::TEXTURE0);
            gl.bind_texture(glow::TEXTURE_2D, Some(a.tex));
            gl.bind_vertex_array(Some(self.empty_vao));
            gl.enable(glow::SCISSOR_TEST);
            let (sx, sy, sw, sh) = (
                x.floor() as i32 - 1,
                y.floor() as i32 - 1,
                w.ceil() as i32 + 2,
                h.ceil() as i32 + 2,
            );
            gl.scissor(sx, self.fb_h as i32 - (sy + sh), sw, sh);
            gl.draw_arrays(glow::TRIANGLES, 0, 3);
        }
        self.apply_clip();
    }

    pub fn invalidate_backdrop(&mut self) {
        self.backdrop_ready = false;
    }
}
