use glow::HasContext;
use std::rc::Rc;

pub struct TextEngine {
    atlas: glow::Texture,
    gl: Rc<glow::Context>,
}

impl TextEngine {
    pub fn new(gl: Rc<glow::Context>) -> Self {
        let data = build_font_atlas();
        let atlas = upload_atlas(&gl, 1280, 128, &data);
        Self { atlas, gl }
    }

    pub fn measure(&self, text: &str, size: f32) -> f32 {
        text.len() as f32 * size * 0.55
    }

    pub fn draw(
        &self,
        mut draw: impl FnMut(glow::Texture, f32, f32, f32, f32, [f32; 4]),
        x: f32,
        y: f32,
        text: &str,
        size: f32,
    ) {
        let mut cx = x;
        let cell = size * 0.55;
        for ch in text.chars() {
            let idx = char_index(ch);
            if idx < 0 {
                cx += cell * 0.35;
                continue;
            }
            let u0 = (idx as f32 * 64.0) / 1280.0;
            let u1 = u0 + 64.0 / 1280.0;
            draw(self.atlas, cx, y, cell, size, [u0, 0.0, u1, 1.0]);
            cx += cell;
        }
    }
}

fn char_index(ch: char) -> i32 {
    match ch {
        '0'..='9' => ch as i32 - '0' as i32,
        ':' => 10,
        ' ' => -1,
        'A'..='Z' => ch as i32 - 'A' as i32 + 11,
        'a'..='z' => ch as i32 - 'a' as i32 + 11,
        ',' => 37,
        '.' => 38,
        '-' => 39,
        _ => 40,
    }
}

fn build_font_atlas() -> Vec<u8> {
    let w = 1280usize;
    let h = 128usize;
    let mut buf = vec![0u8; w * h * 4];
    for slot in 0..10 {
        draw_digit(&mut buf, w, slot * 64, slot);
    }
    draw_colon(&mut buf, w, 10 * 64);
    for (i, ch) in (b'A'..=b'Z').enumerate() {
        draw_letter(&mut buf, w, (11 + i) * 64, ch);
    }
    buf
}

fn draw_letter(buf: &mut [u8], w: usize, ox: usize, _ch: u8) {
    fill(buf, w, ox + 20, 28, 24, 72);
}

fn draw_digit(buf: &mut [u8], w: usize, ox: usize, d: usize) {
    const PATTERNS: [[u8; 5]; 10] = [
        [0b111, 0b101, 0b101, 0b101, 0b111],
        [0b010, 0b110, 0b010, 0b010, 0b111],
        [0b111, 0b001, 0b111, 0b100, 0b111],
        [0b111, 0b001, 0b111, 0b001, 0b111],
        [0b101, 0b101, 0b111, 0b001, 0b001],
        [0b111, 0b100, 0b111, 0b001, 0b111],
        [0b111, 0b100, 0b111, 0b101, 0b111],
        [0b111, 0b001, 0b010, 0b010, 0b010],
        [0b111, 0b101, 0b111, 0b101, 0b111],
        [0b111, 0b101, 0b111, 0b001, 0b111],
    ];
    let pat = PATTERNS[d % 10];
    for (row, bits) in pat.iter().enumerate() {
        for col in 0..3 {
            if (bits >> (2 - col)) & 1 == 1 {
                fill(buf, w, ox + 16 + col * 12, 24 + row * 16, 10, 12);
            }
        }
    }
}

fn draw_colon(buf: &mut [u8], w: usize, ox: usize) {
    fill(buf, w, ox + 28, 40, 8, 8);
    fill(buf, w, ox + 28, 72, 8, 8);
}

fn fill(buf: &mut [u8], w: usize, x: usize, y: usize, rw: usize, rh: usize) {
    let stride = w * 4;
    for yy in y..y + rh {
        for xx in x..x + rw {
            let i = yy * stride + xx * 4;
            if i + 3 >= buf.len() {
                continue;
            }
            buf[i] = 255;
            buf[i + 1] = 255;
            buf[i + 2] = 255;
            buf[i + 3] = 255;
        }
    }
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
