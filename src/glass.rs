use crate::gfx::{Glass, Levels};
use crate::theme::{Color, Rect, Theme};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Surface {
    Control,
    Panel,
    Clear,
    Lens,
}

fn smooth(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

pub fn face(
    t: &Theme,
    transparency: f32,
    surface: Surface,
    r: Rect,
    dark: bool,
    levels: Option<Levels>,
) -> Glass {
    let shorter = r.w.min(r.h).max(1.0);
    let panel = ((shorter - 64.0) / 96.0).clamp(0.0, 1.0);
    let mut g = if dark {
        Glass {
            frost: 10.0,
            lift: 30.0 / 255.0,
            gain: 0.62,
            curve: 0.34,
            saturation: 1.3,
            bezel: (shorter * 0.25).min(20.0),
            pull: (120.0 / shorter).min(1.0),
            dim: 0.0,
            split: 0.0,
            shine: 0.275 * 1.5,
            sheen: 0.0825,
            hairline: 0.46,
            hairline_cap: 0.0,
            shadow: (0.0, 1.0, 0.0),
            tint: Color::black(0.0),
            bottom_radius: None,
            press: None,
        }
    } else {
        Glass {
            frost: 10.0,
            lift: 128.0 / 255.0,
            gain: 0.55,
            curve: 0.06,
            saturation: 1.2,
            bezel: (shorter * 0.25).min(20.0),
            pull: (120.0 / shorter).min(1.0),
            dim: 0.0,
            split: 0.0,
            shine: 0.198 * 1.5,
            sheen: 0.099,
            hairline: 0.38,
            hairline_cap: 0.3,
            shadow: (0.0, 1.0, 0.0),
            tint: Color::black(0.0),
            bottom_radius: None,
            press: None,
        }
    };
    g.shadow = match surface {
        Surface::Panel => (8.0, 24.0, if dark { 0.18 } else { 0.12 }),
        _ => (
            lerp(7.0, 8.0, panel),
            lerp(2.2, 12.0, panel),
            lerp(0.012, 0.06, panel),
        ),
    };

    if matches!(surface, Surface::Clear | Surface::Lens) {
        g.frost = 0.0;
        g.lift = 0.0;
        g.gain = 1.0;
        g.curve = 0.0;
        g.saturation = 1.0;
        g.split = 0.22;
        g.bezel = (shorter * 0.36).min(20.0);
        g.pull = (120.0 / shorter).min(1.3);
        (g.shine, g.sheen, g.hairline, g.hairline_cap) = if dark {
            (0.22, 0.0825, 0.34, 0.0)
        } else {
            (0.165, 0.099, 0.34, 0.3)
        };
        if surface == Surface::Lens {
            g.split = 0.12;
            g.shine = 0.55;
            g.shadow = (4.0, 6.0, 0.12);
            return g;
        }
        if let Some(l) = levels {
            let busy = smooth(0.1, 0.4, l.detail);
            let dim = 0.35 * smooth(0.3, 0.75, l.luma.max(2.0 * l.bright))
                + 0.25 * busy * smooth(0.03, 0.2, l.bright);
            g.frost = ((3.0 * busy) / 1.5).round() * 1.5;
            let k = if dark { 1.0 } else { 0.0 };
            g.dim = dim * k;
        }
        return g;
    }

    let v = transparency.clamp(0.0, 1.0);
    if dark && surface == Surface::Panel {
        let cover = (0.7 * (t.glass_opacity.0 + t.glass_opacity.1 * v)).clamp(0.0, 1.0);
        g.tint = Color::hex(0x333333).alpha(cover);
    }
    let opacity = t.glass_opacity.0 + t.glass_opacity.1 * v;
    let blur = t.glass_blur.0 + t.glass_blur.1 * v;
    let more = (0.5 - v).clamp(-0.5, 0.5);
    let range = 1.0 - (if dark { 0.3 } else { 0.5 }) * more;
    if !dark {
        g.lift = (g.lift * (1.0 + 0.5 * more)).clamp(0.0, 1.0);
    }
    g.gain *= range;
    g.curve *= range;
    g.saturation *= 1.0 - 0.4 * more;
    g.frost = 10.0 * blur;
    let cover = (0.7 * opacity).clamp(0.0, 1.0);
    let veil = ((cover - 0.735) * 1.6).clamp(0.0, 0.6);
    if veil > 0.0 {
        g.lift = g.lift * (1.0 - veil) + if dark { veil * 0.1 } else { veil };
        g.gain *= 1.0 - veil;
        g.curve *= 1.0 - veil;
    }

    if let Some(l) = levels {
        let busy = smooth(0.1, 0.4, l.detail);
        let veil = (busy * 12.0).round() / 64.0;
        g.lift = g.lift * (1.0 - veil) + if dark { 0.0 } else { veil };
        g.gain *= 1.0 - veil;
        g.curve *= 1.0 - veil;
        g.saturation *= 1.0 - veil;
        let flat = l.luma * (1.0 - busy) * (1.0 - smooth(0.1, 0.4, l.contrast));
        g.shadow.2 =
            (g.shadow.2 * (1.0 + 1.5 * busy) * (1.0 - 0.5 * smooth(0.6, 0.95, flat))).min(1.0);
    }
    g
}

pub fn tone_over(l: Levels, was_dark: bool) -> bool {
    if was_dark {
        !(l.luma > 0.7 && l.contrast < 0.22)
    } else {
        l.luma < 0.6 || l.contrast > 0.32
    }
}
