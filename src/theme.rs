use crate::font::{Style, Weight};
use crate::gfx::Glass;
use serde_json::Value;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Color {
    pub r: f32,
    pub g: f32,
    pub b: f32,
    pub a: f32,
}

impl Color {
    pub const fn hex(v: u32) -> Self {
        Color {
            r: ((v >> 16) & 0xff) as f32 / 255.0,
            g: ((v >> 8) & 0xff) as f32 / 255.0,
            b: (v & 0xff) as f32 / 255.0,
            a: 1.0,
        }
    }
    pub const fn white(a: f32) -> Self {
        Color {
            r: 1.0,
            g: 1.0,
            b: 1.0,
            a,
        }
    }
    pub const fn black(a: f32) -> Self {
        Color {
            r: 0.0,
            g: 0.0,
            b: 0.0,
            a,
        }
    }
    pub fn alpha(self, a: f32) -> Self {
        Color {
            a: self.a * a,
            ..self
        }
    }
    pub fn mix(self, o: Color, t: f32) -> Self {
        let l = |a: f32, b: f32| a + (b - a) * t;
        Color {
            r: l(self.r, o.r),
            g: l(self.g, o.g),
            b: l(self.b, o.b),
            a: l(self.a, o.a),
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

impl Rect {
    pub const fn new(x: f32, y: f32, w: f32, h: f32) -> Self {
        Rect { x, y, w, h }
    }
    pub fn centered(cx: f32, cy: f32, w: f32, h: f32) -> Self {
        Rect::new(cx - w * 0.5, cy - h * 0.5, w, h)
    }
    pub fn right(&self) -> f32 {
        self.x + self.w
    }
    pub fn bottom(&self) -> f32 {
        self.y + self.h
    }
    pub fn cx(&self) -> f32 {
        self.x + self.w * 0.5
    }
    pub fn cy(&self) -> f32 {
        self.y + self.h * 0.5
    }
    pub fn contains(&self, x: f32, y: f32) -> bool {
        x >= self.x && x < self.right() && y >= self.y && y < self.bottom()
    }
    pub fn inset(&self, d: f32) -> Self {
        Rect::new(self.x + d, self.y + d, self.w - 2.0 * d, self.h - 2.0 * d)
    }
    pub fn offset(&self, dx: f32, dy: f32) -> Self {
        Rect::new(self.x + dx, self.y + dy, self.w, self.h)
    }
    pub fn intersect(&self, o: Rect) -> Self {
        let x = self.x.max(o.x);
        let y = self.y.max(o.y);
        Rect::new(
            x,
            y,
            (self.right().min(o.right()) - x).max(0.0),
            (self.bottom().min(o.bottom()) - y).max(0.0),
        )
    }
    pub fn lerp(&self, o: Rect, t: f32) -> Self {
        let l = |a: f32, b: f32| a + (b - a) * t;
        Rect::new(
            l(self.x, o.x),
            l(self.y, o.y),
            l(self.w, o.w),
            l(self.h, o.h),
        )
    }
}

pub struct Theme {
    pub blue: Color,
    pub green: Color,
    pub red: Color,
    pub label: Color,
    pub secondary: Color,
    pub tertiary: Color,
    pub grouped: Color,
    pub card: Color,
    pub fill: Color,
    pub fill_tertiary: Color,
    pub separator: Color,
    pub gray4: Color,
    pub large_title: Style,
    pub title2: Style,
    pub headline: Style,
    pub body: Style,
    pub subheadline: Style,
    pub footnote: Style,
    pub margin: f32,
    pub status_h: f32,
    pub nav_h: f32,
    pub nav_button: f32,
    pub row_h: f32,
    pub row_pad: f32,
    pub card_radius: f32,
    pub icon_ratio: f32,
    pub sheet_radius: f32,
    pub glass_light: Glass,
    pub glass_dark: Glass,
    pub glass_shadow: (f32, f32, Color),
}

fn color(v: &Value) -> Color {
    let (hex, a) = match v {
        Value::String(s) => (s.as_str(), 1.0),
        _ => (
            v["hex"].as_str().expect("color token"),
            v["a"].as_f64().unwrap_or(1.0) as f32,
        ),
    };
    Color::hex(u32::from_str_radix(hex.trim_start_matches('#'), 16).expect("hex color")).alpha(a)
}

fn num(v: &Value) -> f32 {
    v.as_f64().expect("numeric token") as f32
}

fn weight(s: &str) -> Weight {
    match s {
        "Medium" => Weight::Medium,
        "Semibold" => Weight::Semibold,
        "Bold" => Weight::Bold,
        _ => Weight::Regular,
    }
}

fn style(t: &Value, name: &str, emphasized: bool) -> Style {
    let s = &t["styles"][name];
    let key = if emphasized { "emphasized" } else { "regular" };
    Style {
        size: num(&s["fontSize"]),
        line: num(&s["lineHeight"]),
        tracking: num(&s["letterSpacing"]),
        weight: weight(s[key].as_str().unwrap_or("Regular")),
    }
}

impl Theme {
    pub fn load() -> Self {
        let parse = |s: &str| serde_json::from_str::<Value>(s).expect("design token json");
        let c = parse(include_str!("../assets/colors.json"));
        let t = parse(include_str!("../assets/typography.json"));
        let s = parse(include_str!("../assets/spacing.json"));
        let m = parse(include_str!("../assets/materials.json"));
        let comp = &s["components"];
        let glass = &m["liquidGlass"];
        let medium = &glass["regular"]["medium"];
        let web = &m["webApproximation"];
        let saturate = num(&web["backdropSaturate"]);
        let blur = num(&web["backdropBlur"]["medium"]);
        let shadow = &glass["regular"]["small"]["light"]["shadow"];
        Theme {
            blue: color(&c["accents"]["blue"]["light"]),
            green: color(&c["accents"]["green"]["light"]),
            red: color(&c["accents"]["red"]["light"]),
            label: color(&c["labels"]["primary"]["light"]),
            secondary: color(&c["labels"]["secondary"]["light"]),
            tertiary: color(&c["labels"]["tertiary"]["light"]),
            grouped: color(&c["backgroundsGrouped"]["primary"]["light"]),
            card: color(&c["backgroundsGrouped"]["secondary"]["light"]),
            fill: color(&c["fills"]["primary"]["light"]),
            fill_tertiary: color(&c["fills"]["tertiary"]["light"]),
            separator: color(&c["separators"]["nonOpaque"]["light"]),
            gray4: color(&c["grays"]["gray4"]["light"]),
            large_title: style(&t, "largeTitle", true),
            title2: style(&t, "title2", true),
            headline: style(&t, "headline", false),
            body: style(&t, "body", false),
            subheadline: style(&t, "subheadline", false),
            footnote: style(&t, "footnote", false),
            margin: num(&s["contentMargin"]["iphone"]["horizontal"]),
            status_h: num(&comp["statusBar"]["heightRegular"]),
            nav_h: num(&comp["navigationBar"]["height"]),
            nav_button: num(&comp["navigationBar"]["buttonSize"]),
            row_h: num(&comp["listRow"]["heightRegular"]),
            row_pad: num(&comp["listRow"]["paddingHorizontal"]),
            card_radius: num(&s["radius"]["xxxl"]),
            icon_ratio: num(&s["radius"]["semantic"]["appIcon"]["gridRatio"]),
            sheet_radius: num(&glass["regular"]["medium"]["cornerRadius"]),
            glass_light: Glass {
                tint: color(&medium["light"]["bg"]),
                rim: color(&glass["rim"]["smallLight"]).alpha(0.9),
                saturate,
                blur,
            },
            glass_dark: Glass {
                tint: color(&medium["dark"]["bg"]),
                rim: color(&glass["rim"]["smallDark"]).alpha(0.35),
                saturate,
                blur,
            },
            glass_shadow: (num(&shadow["blur"]), num(&shadow["offsetY"]), color(shadow)),
        }
    }
}
