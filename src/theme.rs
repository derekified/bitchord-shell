use crate::font::{Style, Weight};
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
    pub fill_tertiary: Color,
    pub separator: Color,
    pub overlay: Color,
    pub overlay_dark: Color,
    pub grabber: Color,
    pub grabber_dark: Color,
    pub chrome: Color,
    pub gray: Color,
    pub large_title: Style,
    pub title2: Style,
    pub headline: Style,
    pub body: Style,
    pub subheadline: Style,
    pub footnote: Style,
    pub caption: Style,
    pub toolbar: Style,
    pub margin: f32,
    pub readable: f32,
    pub status_h: f32,
    pub safe_top: f32,
    pub safe_bottom: f32,
    pub nav_h: f32,
    pub nav_large: f32,
    pub nav_button: f32,
    pub row_h: f32,
    pub row_pad: f32,
    pub sep_inset: f32,
    pub header_h: f32,
    pub header_pad: f32,
    pub footer_h: f32,
    pub card_radius: f32,
    pub field_radius: f32,
    pub icon_extent: f32,
    pub icon_glyph: f32,
    pub sheet_radius: f32,
    pub sheet_bottom: f32,
    pub sheet_large_radius: f32,
    pub sheet_inset: f32,
    pub sheet_top: f32,
    pub grabber_size: (f32, f32, f32),
    pub sheet_pad: f32,
    pub toast_radius: f32,
    pub spinner: f32,
    pub spinner_small: f32,
    pub spinner_gap: f32,
    pub edge_blur: f32,
    pub edge_opacity: f32,
    pub glass_opacity: (f32, f32),
    pub glass_blur: (f32, f32),
    pub glass_presets: Vec<(&'static str, f32)>,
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
        let i = parse(include_str!("../assets/icons.json"));
        let comp = &s["components"];
        let row = &comp["listRow"];
        let sheet = &comp["sheet"];
        let spin = &comp["progressIndicator"];
        let radius = &s["radius"]["semantic"];
        let safe = &s["safeArea"]["iphone16Pro"];
        let edge = &m["scrollEdgeEffect"]["soft"];
        let tr = &m["transparency"];
        let derive = |k: &str| {
            (
                num(&tr["_derive"][k]["base"]),
                num(&tr["_derive"][k]["slope"]),
            )
        };
        let grabber = &c["miscellaneous"]["windowGrabber"];
        let canvas = &i["canvas"];
        Theme {
            blue: color(&c["accents"]["blue"]["light"]),
            green: color(&c["accents"]["green"]["light"]),
            red: color(&c["accents"]["red"]["light"]),
            label: color(&c["labels"]["primary"]["light"]),
            secondary: color(&c["labels"]["secondary"]["light"]),
            tertiary: color(&c["labels"]["tertiary"]["light"]),
            grouped: color(&c["backgroundsGrouped"]["primary"]["light"]),
            card: color(&c["backgroundsGrouped"]["secondary"]["light"]),
            fill_tertiary: color(&c["fills"]["tertiary"]["light"]),
            separator: color(&c["separators"]["nonOpaque"]["light"]),
            overlay: color(&c["overlays"]["default"]["light"]),
            overlay_dark: color(&c["overlays"]["default"]["dark"]),
            grabber: color(&grabber["light"]).alpha(0.18),
            grabber_dark: color(&grabber["dark"]).alpha(0.18),
            gray: color(&c["grays"]["gray"]["light"]),
            chrome: color(&m["backgroundMaterials"]["chrome"]["light"]),
            large_title: style(&t, "largeTitle", true),
            title2: style(&t, "title2", true),
            headline: style(&t, "headline", false),
            body: style(&t, "body", false),
            subheadline: style(&t, "subheadline", false),
            footnote: style(&t, "footnote", false),
            caption: style(&t, "caption1", false),
            toolbar: Style {
                size: 17.0,
                line: 20.29,
                tracking: 0.0,
                weight: Weight::Medium,
            },
            margin: num(&s["contentMargin"]["iphone"]["horizontal"]),
            readable: num(&s["contentMargin"]["readableWidth"]["max"]),
            status_h: num(&comp["statusBar"]["heightRegular"]),
            safe_top: num(&safe["top"]),
            safe_bottom: num(&safe["bottom"]),
            nav_h: num(&comp["navigationBar"]["height"]),
            nav_large: num(&comp["navigationBar"]["largeTitleHeight"]),
            nav_button: num(&comp["navigationBar"]["buttonSize"]),
            row_h: num(&row["heightRegular"]),
            row_pad: num(&row["paddingHorizontal"]),
            sep_inset: num(&row["separatorInset"]),
            header_h: num(&row["sectionHeaderProminent"]),
            header_pad: num(&row["sectionHeaderPaddingVertical"]),
            footer_h: num(&row["footerHeight"]),
            card_radius: num(&comp["alert"]["textFieldCornerRadius"]),
            field_radius: num(&s["radius"]["md"]),
            icon_extent: num(&canvas["squircle"]["curvatureExtentRatio"]),
            icon_glyph: num(&canvas["safeAreas"]["medium"]["ratio"]),
            sheet_radius: num(&radius["sheet"]["iphoneMediumTop"]),
            sheet_bottom: num(&radius["sheet"]["iphoneMediumBottom"]),
            sheet_large_radius: num(&radius["sheet"]["iphoneLargeTop"]),
            sheet_inset: num(&sheet["mediumSideInset"]),
            sheet_top: num(&sheet["largeTopInset"]),
            grabber_size: (
                num(&sheet["grabberWidth"]),
                num(&sheet["grabberHeight"]),
                num(&sheet["grabberTop"]),
            ),
            sheet_pad: num(&sheet["contentPaddingTop"]),
            toast_radius: num(&radius["notification"]),
            spinner: num(&spin["spinnerRegular"]),
            spinner_small: num(&spin["spinnerSmall"]),
            spinner_gap: num(&spin["spinnerLabelGapSmall"]),
            edge_blur: num(&edge["containerBlur"]),
            edge_opacity: num(&edge["layerOpacity"]),
            glass_opacity: derive("opacityScale"),
            glass_blur: derive("blurScale"),
            glass_presets: [
                ("fullyTinted", "Fully Tinted"),
                ("tinted", "Tinted"),
                ("default", "Default"),
                ("clear", "Clear"),
                ("ultraClear", "Ultra Clear"),
            ]
            .into_iter()
            .map(|(k, label)| (label, num(&tr["presets"][k]["value"])))
            .collect(),
        }
    }

    pub fn glass_preset(&self, v: f32) -> &'static str {
        self.glass_presets
            .iter()
            .min_by(|a, b| (a.1 - v).abs().total_cmp(&(b.1 - v).abs()))
            .map_or("", |p| p.0)
    }
}
