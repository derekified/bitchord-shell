use crate::icons::IconLibrary;
use crate::layout::{H, W};
use crate::render::gl_util::{load_shader_pair, uniform_location};
use crate::text::TextEngine;
use glow::HasContext;
use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::rc::Rc;

pub struct Renderer {
    pub gl: Rc<glow::Context>,
    shader_root: PathBuf,
    quad_vao: glow::VertexArray,
    quad_vbo: glow::Buffer,
    prog_wall: glow::Program,
    prog_blur: glow::Program,
    prog_glass: glow::Program,
    prog_solid: glow::Program,
    prog_rounded: glow::Program,
    prog_tex: glow::Program,
    wall_tex: glow::Texture,
    quarter_tex: glow::Texture,
    blur_tex: glow::Texture,
    quarter_fbo: glow::Framebuffer,
    blur_fbo: glow::Framebuffer,
    icons: RefCell<IconLibrary>,
    pub qw: i32,
    pub qh: i32,
    wall_w: i32,
    wall_h: i32,
    fb_w: i32,
    fb_h: i32,
    pub text: RefCell<TextEngine>,
}

const MAX_WALL_DIM: i32 = 2160;

impl Renderer {
    fn sx(&self) -> f32 {
        self.fb_w as f32 / W
    }

    fn sy(&self) -> f32 {
        self.fb_h as f32 / H
    }

    fn screen_fb(&self) -> [f32; 4] {
        [0.0, 0.0, self.fb_w as f32, self.fb_h as f32]
    }

    fn panel_fb(&self, logical: [f32; 4]) -> [f32; 4] {
        [
            logical[0] * self.sx(),
            logical[1] * self.sy(),
            logical[2] * self.sx(),
            logical[3] * self.sy(),
        ]
    }

    fn bind_screen_panel(&self, prog: glow::Program, logical: [f32; 4]) {
        set_screen_panel(
            &self.gl,
            prog,
            self.screen_fb(),
            self.panel_fb(logical),
        );
    }
}

impl Renderer {
    pub fn new(gl: Rc<glow::Context>, shader_root: PathBuf) -> Result<Self, String> {
        let wall_w = W as i32;
        let wall_h = H as i32;
        let qw = wall_w / 2;
        let qh = wall_h / 2;

        let (quad_vao, quad_vbo) = unsafe {
            let vbo = gl.create_buffer().map_err(|e| format!("vbo: {e}"))?;
            gl.bind_buffer(glow::ARRAY_BUFFER, Some(vbo));
            let verts: [f32; 8] = [-1.0, -1.0, 1.0, -1.0, -1.0, 1.0, 1.0, 1.0];
            gl.buffer_data_u8_slice(
                glow::ARRAY_BUFFER,
                bytemuck::cast_slice(&verts),
                glow::STATIC_DRAW,
            );
            let vao = gl.create_vertex_array().map_err(|e| format!("vao: {e}"))?;
            gl.bind_vertex_array(Some(vao));
            gl.enable_vertex_attrib_array(0);
            gl.vertex_attrib_pointer_f32(0, 2, glow::FLOAT, false, 8, 0);
            gl.bind_vertex_array(None);
            (vao, vbo)
        };

        let prog_wall = load_shader_pair(
            &gl,
            &shader_root.join("fullscreen.vert"),
            &shader_root.join("textured.frag"),
        )?;
        let prog_blur = load_shader_pair(
            &gl,
            &shader_root.join("fullscreen.vert"),
            &shader_root.join("blur.frag"),
        )?;
        let prog_glass = load_shader_pair(
            &gl,
            &shader_root.join("fullscreen.vert"),
            &shader_root.join("glass.frag"),
        )?;
        let prog_solid = load_shader_pair(
            &gl,
            &shader_root.join("fullscreen.vert"),
            &shader_root.join("solid.frag"),
        )?;
        let prog_rounded = load_shader_pair(
            &gl,
            &shader_root.join("fullscreen.vert"),
            &shader_root.join("rounded.frag"),
        )?;
        let prog_tex = prog_wall;

        let wall_bytes = generate_wallpaper(wall_w, wall_h);
        let wall_tex = upload_rgba(&gl, wall_w, wall_h, &wall_bytes)?;
        let quarter_tex = empty_tex(&gl, qw, qh)?;
        let blur_tex = empty_tex(&gl, qw, qh)?;
        let quarter_fbo = fbo_with_tex(&gl, quarter_tex)?;
        let blur_fbo = fbo_with_tex(&gl, blur_tex)?;
        let icon_dir = crate::icons::icon_dir();
        let icons = IconLibrary::load(gl.clone(), icon_dir.clone())?;
        crate::log::info(format!(
            "icons: {} ({} PNGs from {})",
            icons.loaded_count(),
            icons.loaded_count(),
            icon_dir.display()
        ));
        apply_manifest_font_env(&icon_dir);

        let text = RefCell::new(TextEngine::new(gl.clone())?);

        Ok(Self {
            gl,
            shader_root,
            fb_w: W as i32,
            fb_h: H as i32,
            quad_vao,
            quad_vbo,
            prog_wall,
            prog_blur,
            prog_glass,
            prog_solid,
            prog_rounded,
            prog_tex,
            wall_tex,
            quarter_tex,
            blur_tex,
            quarter_fbo,
            blur_fbo,
            icons: RefCell::new(icons),
            qw,
            qh,
            wall_w,
            wall_h,
            text,
        })
    }

    pub fn px_scale(&self) -> f32 {
        (self.sx() + self.sy()) * 0.5
    }

    pub fn draw_text_left(&self, x: f32, y: f32, text: &str, size: f32) {
        let scale = self.px_scale();
        let mut te = self.text.borrow_mut();
        te.draw(
            |t, px, py, w, h, uv, a| {
                self.draw_texture_region(t, px, py, w, h, uv, a);
            },
            x,
            y,
            text,
            size,
            scale,
            1.0,
        );
    }

    pub fn draw_text_centered(&self, cx: f32, y: f32, text: &str, size: f32) {
        let scale = self.px_scale();
        let w = self.text.borrow_mut().measure(text, size, scale);
        self.draw_text_left(cx - w * 0.5, y, text, size);
    }

    pub fn text_width(&self, text: &str, size: f32) -> f32 {
        self.text
            .borrow_mut()
            .measure(text, size, self.px_scale())
    }

    pub fn draw_icon(&self, names: &[&str], x: f32, y: f32, size: f32, alpha: f32) {
        let icons = self.icons.borrow();
        let Some(name) = icons.resolve(names) else {
            return;
        };
        let Some((tex, (iw, ih))) = icons.texture(&name) else {
            return;
        };
        let aspect = iw as f32 / ih.max(1) as f32;
        let (w, h) = if aspect >= 1.0 {
            (size, size / aspect)
        } else {
            (size * aspect, size)
        };
        self.draw_texture_region(tex, x, y, w, h, [0.0, 0.0, 1.0, 1.0], alpha);
    }

    pub fn draw_glyph(&self, index: usize, x: f32, y: f32, size: f32, alpha: f32) {
        let names: &[&str] = match index {
            0 => &["wifi"],
            1 => &["cellular"],
            2 => &["battery"],
            3 => &["lock"],
            4 => &["bluetooth"],
            _ => &[],
        };
        if !names.is_empty() {
            self.draw_icon(names, x, y, size, alpha);
        }
    }

    pub fn draw_solid_rounded(&self, x: f32, y: f32, w: f32, h: f32, corner: f32, color: [f32; 4]) {
        let gl = &self.gl;
        unsafe {
            gl.use_program(Some(self.prog_rounded));
            self.bind_screen_panel(self.prog_rounded, [x, y, w, h]);
            set_uniform_f1(gl, self.prog_rounded, "u_corner", corner);
            set_uniform_f4(gl, self.prog_rounded, "u_color", color);
            self.draw_fullscreen();
        }
    }

    pub fn draw_spinner(&self, x: f32, y: f32, size: f32) {
        let t = chrono::Local::now().timestamp_subsec_millis() as f32 * 0.012;
        for i in 0..8 {
            let a = t + i as f32 * std::f32::consts::FRAC_PI_4;
            let alpha = 0.15 + 0.85 * (1.0 - i as f32 / 8.0);
            let cx = x + size * 0.5 + a.cos() * size * 0.35;
            let cy = y + size * 0.5 + a.sin() * size * 0.35;
            self.draw_solid_rounded(cx - 2.0, cy - 2.0, 4.0, 4.0, 2.0, [0.5, 0.5, 0.55, alpha]);
        }
    }

    fn draw_fullscreen(&self) {
        unsafe {
            self.gl.bind_vertex_array(Some(self.quad_vao));
            self.gl.draw_arrays(glow::TRIANGLE_STRIP, 0, 4);
            self.gl.bind_vertex_array(None);
        }
    }

    pub fn update_blur_chain(&self) {
        let gl = &self.gl;
        unsafe {
            gl.bind_framebuffer(glow::FRAMEBUFFER, Some(self.quarter_fbo));
            gl.viewport(0, 0, self.qw, self.qh);
            gl.use_program(Some(self.prog_wall));
            if let Some(loc) = uniform_location(gl, self.prog_wall, "u_tex") {
                gl.uniform_1_i32(Some(&loc), 0);
            }
            set_screen_panel(
                gl,
                self.prog_wall,
                [0.0, 0.0, self.wall_w as f32, self.wall_h as f32],
                [0.0, 0.0, self.wall_w as f32, self.wall_h as f32],
            );
            if let Some(loc) = uniform_location(gl, self.prog_wall, "u_uvrect") {
                gl.uniform_4_f32(Some(&loc), 0.0, 0.0, 1.0, 1.0);
            }
            gl.active_texture(glow::TEXTURE0);
            gl.bind_texture(glow::TEXTURE_2D, Some(self.wall_tex));
            self.draw_fullscreen();

            gl.bind_framebuffer(glow::FRAMEBUFFER, Some(self.blur_fbo));
            blur_pass(
                gl,
                self.prog_blur,
                self.quarter_tex,
                self.qw,
                self.qh,
                1.0,
                0.0,
            );
            self.draw_fullscreen();

            gl.bind_framebuffer(glow::FRAMEBUFFER, Some(self.quarter_fbo));
            blur_pass(
                gl,
                self.prog_blur,
                self.blur_tex,
                self.qw,
                self.qh,
                0.0,
                1.0,
            );
            self.draw_fullscreen();
        }
    }

    pub fn fb_size(&self) -> (u32, u32) {
        (self.fb_w as u32, self.fb_h as u32)
    }

    pub fn set_framebuffer_size(&mut self, w: u32, h: u32) {
        self.fb_w = (w.max(1)) as i32;
        self.fb_h = (h.max(1)) as i32;
        let tw = self.fb_w.clamp(W as i32, MAX_WALL_DIM);
        let th = self.fb_h.clamp(H as i32, MAX_WALL_DIM * 2);
        if tw != self.wall_w || th != self.wall_h {
            if let Err(e) = self.resize_render_targets(tw, th) {
                eprintln!("[bitchord-shell] render resize: {e}");
            }
        }
    }

    fn resize_render_targets(&mut self, tw: i32, th: i32) -> Result<(), String> {
        let gl = &self.gl;
        unsafe {
            gl.delete_texture(self.wall_tex);
            gl.delete_texture(self.quarter_tex);
            gl.delete_texture(self.blur_tex);
            gl.delete_framebuffer(self.quarter_fbo);
            gl.delete_framebuffer(self.blur_fbo);
        }
        let wall_bytes = generate_wallpaper(tw, th);
        self.wall_tex = upload_rgba(gl, tw, th, &wall_bytes)?;
        self.wall_w = tw;
        self.wall_h = th;
        self.qw = (tw / 2).max(1);
        self.qh = (th / 2).max(1);
        self.quarter_tex = empty_tex(gl, self.qw, self.qh)?;
        self.blur_tex = empty_tex(gl, self.qw, self.qh)?;
        self.quarter_fbo = fbo_with_tex(gl, self.quarter_tex)?;
        self.blur_fbo = fbo_with_tex(gl, self.blur_tex)?;
        crate::log::info(format!(
            "render targets {tw}x{th} (blur {}x{})",
            self.qw, self.qh
        ));
        Ok(())
    }

    pub fn begin_frame(&self, player_overlay: bool) {
        unsafe {
            self.gl.bind_framebuffer(glow::FRAMEBUFFER, None);
            self.gl.viewport(0, 0, self.fb_w, self.fb_h);
            if player_overlay {
                self.gl.clear_color(0.0, 0.0, 0.0, 0.0);
            } else {
                self.gl.clear_color(0.02, 0.02, 0.05, 1.0);
            }
            self.gl.clear(glow::COLOR_BUFFER_BIT);
            self.gl.enable(glow::BLEND);
            self.gl
                .blend_func(glow::SRC_ALPHA, glow::ONE_MINUS_SRC_ALPHA);
        }
    }

    pub fn draw_wallpaper(&self) {
        let gl = &self.gl;
        unsafe {
            gl.use_program(Some(self.prog_wall));
            self.bind_screen_panel(self.prog_wall, [0.0, 0.0, W, H]);
            set_uniform_f4(gl, self.prog_wall, "u_uvrect", [0.0, 0.0, 1.0, 1.0]);
            set_uniform_f1(gl, self.prog_wall, "u_alpha", 1.0);
            gl.active_texture(glow::TEXTURE0);
            gl.bind_texture(glow::TEXTURE_2D, Some(self.wall_tex));
            self.draw_fullscreen();
        }
    }

    pub fn draw_glass_panel(
        &self,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        corner: f32,
        glass_alpha: f32,
        appearance: GlassAppearance,
    ) {
        let (rim, refraction, contrast, tint, sat) = appearance.params();
        let gl = &self.gl;
        unsafe {
            gl.use_program(Some(self.prog_glass));
            self.bind_screen_panel(self.prog_glass, [x, y, w, h]);
            set_uniform_f1(gl, self.prog_glass, "u_corner", corner);
            set_uniform_f1(gl, self.prog_glass, "u_glass_alpha", glass_alpha);
            set_uniform_f1(gl, self.prog_glass, "u_rim", rim);
            set_uniform_f1(gl, self.prog_glass, "u_refraction", refraction);
            set_uniform_f1(gl, self.prog_glass, "u_contrast", contrast);
            set_uniform_f3(gl, self.prog_glass, "u_tint", tint);
            set_uniform_f1(gl, self.prog_glass, "u_saturation", sat);
            gl.active_texture(glow::TEXTURE0);
            gl.bind_texture(glow::TEXTURE_2D, Some(self.wall_tex));
            if let Some(loc) = uniform_location(gl, self.prog_glass, "u_wall") {
                gl.uniform_1_i32(Some(&loc), 0);
            }
            gl.active_texture(glow::TEXTURE1);
            gl.bind_texture(glow::TEXTURE_2D, Some(self.quarter_tex));
            if let Some(loc) = uniform_location(gl, self.prog_glass, "u_blur") {
                gl.uniform_1_i32(Some(&loc), 1);
            }
            self.draw_fullscreen();
        }
    }

    pub fn draw_solid_rect(&self, x: f32, y: f32, w: f32, h: f32, color: [f32; 4]) {
        // Simplified: draw glass with alpha 0 and tint — use scissor
        let gl = &self.gl;
        unsafe {
            gl.enable(glow::SCISSOR_TEST);
            let p = self.panel_fb([x, y, w, h]);
            gl.scissor(
                p[0] as i32,
                (self.fb_h as f32 - p[1] - p[3]) as i32,
                p[2] as i32,
                p[3] as i32,
            );
            gl.use_program(Some(self.prog_solid));
            set_uniform_f4(gl, self.prog_solid, "u_color", color);
            self.draw_fullscreen();
            gl.disable(glow::SCISSOR_TEST);
        }
    }

    fn draw_texture_region(
        &self,
        tex: glow::Texture,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        uv: [f32; 4],
        alpha: f32,
    ) {
        let gl = &self.gl;
        unsafe {
            gl.use_program(Some(self.prog_tex));
            self.bind_screen_panel(self.prog_tex, [x, y, w, h]);
            set_uniform_f4(gl, self.prog_tex, "u_uvrect", uv);
            set_uniform_f1(gl, self.prog_tex, "u_alpha", alpha);
            gl.active_texture(glow::TEXTURE0);
            gl.bind_texture(glow::TEXTURE_2D, Some(tex));
            if let Some(loc) = uniform_location(gl, self.prog_tex, "u_tex") {
                gl.uniform_1_i32(Some(&loc), 0);
            }
            self.draw_fullscreen();
        }
    }

    pub fn shader_root(&self) -> &Path {
        &self.shader_root
    }

    pub fn read_framebuffer_rgba(&self) -> Result<Vec<u8>, String> {
        let w = self.fb_w;
        let h = self.fb_h;
        let mut buf = vec![0u8; (w * h * 4) as usize];
        unsafe {
            self.gl.viewport(0, 0, w, h);
            self.gl.read_pixels(
                0,
                0,
                w,
                h,
                glow::RGBA,
                glow::UNSIGNED_BYTE,
                glow::PixelPackData::Slice(Some(&mut buf)),
            );
        }
        if std::env::var("BITCHORD_SCREENSHOT_FLIP")
            .map(|v| v == "1")
            .unwrap_or(false)
        {
            flip_rows_vertical(&mut buf, w as usize, h as usize);
        }
        Ok(buf)
    }
}

fn flip_rows_vertical(buf: &mut [u8], w: usize, h: usize) {
    let stride = w * 4;
    for y in 0..h / 2 {
        let a = y * stride;
        let b = (h - 1 - y) * stride;
        for i in 0..stride {
            buf.swap(a + i, b + i);
        }
    }
}

#[derive(Clone, Copy)]
pub enum GlassAppearance {
    Default,
    Dark,
    Clear,
    Tinted,
}

impl GlassAppearance {
    pub fn params(self) -> (f32, f32, f32, [f32; 3], f32) {
        let sat = crate::design::web_backdrop_saturate();
        match self {
            GlassAppearance::Default => (0.12, 0.022, 1.05, [0.0, 0.0, 0.0], sat),
            GlassAppearance::Dark => (0.18, 0.018, 0.95, [0.05, 0.06, 0.12], sat * 0.85),
            GlassAppearance::Clear => (0.08, 0.035, 1.12, [0.2, 0.35, 0.55], sat * 1.1),
            GlassAppearance::Tinted => (0.14, 0.025, 1.0, [0.35, 0.15, 0.55], sat * 0.95),
        }
    }
}

fn set_screen_panel(gl: &glow::Context, prog: glow::Program, screen: [f32; 4], panel: [f32; 4]) {
    set_uniform_f4(gl, prog, "u_screen", screen);
    set_uniform_f4(gl, prog, "u_panel", panel);
}

fn set_uniform_f1(gl: &glow::Context, prog: glow::Program, name: &str, v: f32) {
    if let Some(loc) = uniform_location(gl, prog, name) {
        unsafe { gl.uniform_1_f32(Some(&loc), v) };
    }
}

fn set_uniform_f3(gl: &glow::Context, prog: glow::Program, name: &str, v: [f32; 3]) {
    if let Some(loc) = uniform_location(gl, prog, name) {
        unsafe { gl.uniform_3_f32(Some(&loc), v[0], v[1], v[2]) };
    }
}

fn set_uniform_f4(gl: &glow::Context, prog: glow::Program, name: &str, v: [f32; 4]) {
    if let Some(loc) = uniform_location(gl, prog, name) {
        unsafe { gl.uniform_4_f32(Some(&loc), v[0], v[1], v[2], v[3]) };
    }
}

fn apply_manifest_font_env(icon_dir: &Path) {
    if std::env::var("BITCHORD_FONT_PATH")
        .map(|v| !v.is_empty())
        .unwrap_or(false)
    {
        return;
    }
    let manifest_path = icon_dir.join("manifest.json");
    let Ok(raw) = std::fs::read_to_string(manifest_path) else {
        return;
    };
    let Ok(v) = serde_json::from_str::<serde_json::Value>(&raw) else {
        return;
    };
    if let Some(rel) = v
        .pointer("/fonts/sf_pro_text_regular")
        .and_then(|x| x.as_str())
    {
        let p = icon_dir.join(rel);
        if p.is_file() {
            unsafe { std::env::set_var("BITCHORD_FONT_PATH", &p) };
            crate::log::info(format!("font from manifest: {}", p.display()));
        }
    }
}

unsafe fn blur_pass(
    gl: &glow::Context,
    prog: glow::Program,
    tex: glow::Texture,
    w: i32,
    h: i32,
    dx: f32,
    dy: f32,
) {
    gl.use_program(Some(prog));
    if let Some(loc) = uniform_location(gl, prog, "u_tex") {
        gl.uniform_1_i32(Some(&loc), 0);
    }
    if let Some(loc) = uniform_location(gl, prog, "u_texel") {
        gl.uniform_2_f32(Some(&loc), 1.0 / w as f32, 1.0 / h as f32);
    }
    if let Some(loc) = uniform_location(gl, prog, "u_dir") {
        gl.uniform_2_f32(Some(&loc), dx, dy);
    }
    gl.active_texture(glow::TEXTURE0);
    gl.bind_texture(glow::TEXTURE_2D, Some(tex));
}

fn upload_rgba(gl: &glow::Context, w: i32, h: i32, data: &[u8]) -> Result<glow::Texture, String> {
    unsafe {
        let tex = gl.create_texture().map_err(|e| e.to_string())?;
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
        Ok(tex)
    }
}

fn empty_tex(gl: &glow::Context, w: i32, h: i32) -> Result<glow::Texture, String> {
    upload_rgba(gl, w, h, &vec![0u8; (w * h * 4) as usize])
}

fn fbo_with_tex(gl: &glow::Context, tex: glow::Texture) -> Result<glow::Framebuffer, String> {
    unsafe {
        let fbo = gl.create_framebuffer().map_err(|e| e.to_string())?;
        gl.bind_framebuffer(glow::FRAMEBUFFER, Some(fbo));
        gl.framebuffer_texture_2d(
            glow::FRAMEBUFFER,
            glow::COLOR_ATTACHMENT0,
            glow::TEXTURE_2D,
            Some(tex),
            0,
        );
        if gl.check_framebuffer_status(glow::FRAMEBUFFER) != glow::FRAMEBUFFER_COMPLETE {
            return Err("incomplete fbo".into());
        }
        gl.bind_framebuffer(glow::FRAMEBUFFER, None);
        Ok(fbo)
    }
}

fn generate_wallpaper(wall_w: i32, wall_h: i32) -> Vec<u8> {
    let w = wall_w as usize;
    let h = wall_h as usize;
    let mut out = vec![0u8; w * h * 4];
    for y in 0..h {
        for x in 0..w {
            let t = y as f32 / h as f32;
            let u = x as f32 / w as f32;
            let r = 0.12 + 0.25 * (1.0 - t) + 0.08 * (u * 3.1415).sin();
            let g = 0.18 + 0.35 * (1.0 - t * 0.8);
            let b = 0.45 + 0.25 * t + 0.1 * (u * 6.28).cos();
            let i = (y * w + x) * 4;
            out[i] = (r * 255.0) as u8;
            out[i + 1] = (g * 255.0) as u8;
            out[i + 2] = (b * 255.0) as u8;
            out[i + 3] = 255;
        }
    }
    out
}

fn bake_glyphs_atlas() -> Vec<u8> {
    let w = 640usize;
    let h = 128usize;
    let mut buf = vec![0u8; w * h * 4];
    draw_wifi(&mut buf, w, h, 0);
    draw_cell(&mut buf, w, h, 1);
    draw_battery(&mut buf, w, h, 2);
    draw_lock(&mut buf, w, h, 3);
    draw_bluetooth_glyph(&mut buf, w, h, 4);
    buf
}

fn bake_icon_atlas() -> Vec<u8> {
    let size = 512usize;
    let cell = 128usize;
    let mut buf = vec![0u8; size * size * 4];
    let hues: [(f32, f32, f32); 8] = [
        (0.95, 0.35, 0.32),
        (0.25, 0.55, 0.98),
        (0.32, 0.78, 0.45),
        (0.98, 0.72, 0.22),
        (0.62, 0.42, 0.92),
        (0.98, 0.42, 0.62),
        (0.28, 0.82, 0.88),
        (0.55, 0.55, 0.58),
    ];
    for idx in 0..8 {
        let col = idx % 4;
        let row = idx / 4;
        let ox = col * cell;
        let oy = row * cell;
        let (r, g, b) = hues[idx];
        for y in 0..cell {
            for x in 0..cell {
                let cx = x as f32 - cell as f32 * 0.5;
                let cy = y as f32 - cell as f32 * 0.5;
                let dist = (cx * cx + cy * cy).sqrt() / (cell as f32 * 0.48);
                let rim = (1.0 - dist).max(0.0);
                let gloss = ((cy / cell as f32 + 0.35) * 1.2).clamp(0.0, 1.0);
                let i = ((oy + y) * size + ox + x) * 4;
                buf[i] = ((r * rim + gloss * 0.35) * 255.0) as u8;
                buf[i + 1] = ((g * rim + gloss * 0.35) * 255.0) as u8;
                buf[i + 2] = ((b * rim + gloss * 0.4) * 255.0) as u8;
                buf[i + 3] = (rim * 255.0) as u8;
            }
        }
    }
    buf
}

fn draw_wifi(buf: &mut [u8], atlas_w: usize, atlas_h: usize, slot: usize) {
    let ox = slot * 128;
    stroke_arc(buf, atlas_w, atlas_h, ox + 64, 80, 36.0, 0.4, 1.2);
    stroke_arc(buf, atlas_w, atlas_h, ox + 64, 80, 24.0, 0.5, 1.2);
    stroke_arc(buf, atlas_w, atlas_h, ox + 64, 80, 12.0, 0.6, 1.2);
    fill_dot(buf, atlas_w, ox + 64, 88, 6);
}

fn draw_cell(buf: &mut [u8], atlas_w: usize, _h: usize, slot: usize) {
    let ox = slot * 128 + 28;
    for i in 0..4 {
        let bh = 16 + i * 12;
        fill_rect(buf, atlas_w, ox + i * 20, 96 - bh, 12, bh);
    }
}

fn draw_battery(buf: &mut [u8], atlas_w: usize, _h: usize, slot: usize) {
    let ox = slot * 128 + 24;
    stroke_rect(buf, atlas_w, ox, 44, 72, 36, 4);
    fill_rect(buf, atlas_w, ox + 76, 56, 8, 16);
    fill_rect(buf, atlas_w, ox + 8, 52, 56, 20);
}

fn draw_lock(buf: &mut [u8], atlas_w: usize, _h: usize, slot: usize) {
    let ox = slot * 128 + 40;
    stroke_arc(
        buf,
        atlas_w,
        128,
        ox + 24,
        60,
        20.0,
        0.0,
        std::f32::consts::PI,
    );
    fill_rect(buf, atlas_w, ox, 64, 48, 36);
}

fn draw_bluetooth_glyph(buf: &mut [u8], atlas_w: usize, _h: usize, slot: usize) {
    let ox = slot * 128 + 64;
    for i in 0..12 {
        let t = i as f32 / 12.0;
        let y = 32 + (t * 64.0) as usize;
        let w = 8 + (i % 3) * 2;
        fill_rect(buf, atlas_w, ox - 12, y, w, 4);
        fill_rect(buf, atlas_w, ox + 4, y, w, 4);
    }
    fill_rect(buf, atlas_w, ox - 2, 36, 4, 56);
}

fn fill_rect(buf: &mut [u8], w: usize, x: usize, y: usize, rw: usize, rh: usize) {
    for yy in y..y + rh {
        for xx in x..x + rw {
            put(buf, w, xx, yy, 255, 255, 255, 255);
        }
    }
}

fn stroke_rect(buf: &mut [u8], w: usize, x: usize, y: usize, rw: usize, rh: usize, t: usize) {
    for i in 0..t {
        for xx in x..x + rw {
            put(buf, w, xx, y + i, 255, 255, 255, 255);
            put(buf, w, xx, y + rh - 1 - i, 255, 255, 255, 255);
        }
        for yy in y..y + rh {
            put(buf, w, x + i, yy, 255, 255, 255, 255);
            put(buf, w, x + rw - 1 - i, yy, 255, 255, 255, 255);
        }
    }
}

fn fill_dot(buf: &mut [u8], w: usize, cx: usize, cy: usize, r: usize) {
    for y in cy.saturating_sub(r)..=cy + r {
        for x in cx.saturating_sub(r)..=cx + r {
            if (x as i32 - cx as i32).pow(2) + (y as i32 - cy as i32).pow(2) <= (r * r) as i32 {
                put(buf, w, x, y, 255, 255, 255, 255);
            }
        }
    }
}

fn stroke_arc(
    buf: &mut [u8],
    w: usize,
    _h: usize,
    cx: usize,
    cy: usize,
    radius: f32,
    a0: f32,
    a1: f32,
) {
    let steps = 48;
    for s in 0..steps {
        let t = a0 + (a1 - a0) * s as f32 / steps as f32;
        let x = cx as f32 + t.cos() * radius;
        let y = cy as f32 - t.sin() * radius;
        put(buf, w, x as usize, y as usize, 255, 255, 255, 255);
        put(buf, w, x as usize + 1, y as usize, 255, 255, 255, 255);
    }
}

fn load_deb_status_icons(dir: &str, atlas: &mut [u8]) {
    let map = [("wifi", 0usize), ("cellular", 1), ("battery", 2)];
    for (name, slot) in map {
        let path = std::path::Path::new(dir).join(format!("{name}.png"));
        if let Ok(img) = image::open(&path) {
            blit_glyph(atlas, 640, 128, slot, &img.to_rgba8());
        }
    }
}

fn blit_glyph(
    atlas: &mut [u8],
    atlas_w: usize,
    atlas_h: usize,
    slot: usize,
    src: &image::RgbaImage,
) {
    let cell = 128usize;
    let ox = slot * cell;
    for y in 0..cell.min(src.height() as usize) {
        for x in 0..cell.min(src.width() as usize) {
            let p = src.get_pixel(x as u32, y as u32);
            if p[3] == 0 {
                continue;
            }
            let i = (y * atlas_w + ox + x) * 4;
            if i + 3 < atlas.len() {
                atlas[i] = p[0];
                atlas[i + 1] = p[1];
                atlas[i + 2] = p[2];
                atlas[i + 3] = p[3];
            }
        }
    }
    let _ = atlas_h;
}

fn put(buf: &mut [u8], w: usize, x: usize, y: usize, r: u8, g: u8, b: u8, a: u8) {
    if x >= w {
        return;
    }
    let i = (y * w + x) * 4;
    if i + 3 >= buf.len() {
        return;
    }
    buf[i] = r;
    buf[i + 1] = g;
    buf[i + 2] = b;
    buf[i + 3] = a;
}
