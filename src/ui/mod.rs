pub mod now_playing;
pub mod settings;

use crate::anim::{self, Anims, Timing};
use crate::font::{Align, Fonts, Style, Weight};
use crate::gfx::{Gfx, Glass};
use crate::glass::{self, Surface};
use crate::iconset::Icons;
use crate::system::{Status, WifiState};
use crate::theme::{Color, Rect, Theme};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Screen {
    Player,
    Settings,
    Wifi,
    Bluetooth,
    Sync,
    Glass,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Panel {
    Art,
    Lyrics,
    Queue,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Key {
    Char(char),
    Shift,
    Back,
    Mode,
    Space,
    Enter,
}

#[derive(Clone, PartialEq, Debug)]
pub enum Action {
    Go(Screen),
    Back,
    PlayPause,
    Next,
    Previous,
    Like,
    Panel(Panel),
    Shuffle,
    Repeat,
    Autoplay,
    Menu,
    Output,
    Library,
    CloseSheet,
    Seek(f64),
    Jump(usize),
    ClearQueue,
    RemoveQueued(usize),
    PlayNext(usize),
    PlayLibrary(usize),
    SleepMenu,
    Sleep(u32),
    SleepEnd,
    SleepOff,
    SongInfo,
    LyricsOffset,
    OffsetBy(i32),
    OpenAlbum,
    OpenArtist,
    OutputDevice(Option<String>),
    WifiToggle,
    WifiJoin(String),
    WifiOther,
    WifiInfo(String),
    WifiForget(String),
    Edit,
    LearnMore,
    BtToggle,
    BtDevice(String),
    BtInfo(String),
    BtForget(String),
    Rescan,
    Key(Key),
    Field(usize),
    Submit,
    ClearField(usize),
    Reveal,
    GlassPreset(usize),
    Noop,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Drag {
    Scrub,
    Volume,
    Reorder(usize),
    Toggle,
    Transparency,
}

pub struct Hit {
    pub rect: Rect,
    pub action: Action,
}

#[derive(Clone, Default)]
pub struct Press {
    pub action: Option<Action>,
    pub at: (f32, f32),
    pub held: bool,
    pub amount: f32,
    pub light: f32,
    pub fade: f32,
}

pub struct Ui<'a> {
    pub g: &'a mut Gfx,
    pub f: &'a mut Fonts,
    pub i: &'a Icons,
    pub t: &'a Theme,
    pub hits: Vec<Hit>,
    pub drags: Vec<(Rect, Drag)>,
    pub press: Press,
    pub anims: Anims,
    pub transparency: f32,
    pub time: f32,
    clip: Option<Rect>,
    pub card: Option<Rect>,
}

impl<'a> Ui<'a> {
    pub fn new(
        g: &'a mut Gfx,
        f: &'a mut Fonts,
        i: &'a Icons,
        t: &'a Theme,
        press: Press,
        anims: Anims,
        transparency: f32,
        time: f32,
    ) -> Self {
        Ui {
            g,
            f,
            i,
            t,
            hits: Vec::new(),
            drags: Vec::new(),
            press,
            anims,
            transparency,
            time,
            clip: None,
            card: None,
        }
    }

    pub fn w(&self) -> f32 {
        self.g.width
    }
    pub fn h(&self) -> f32 {
        self.g.height
    }

    pub fn hit(&mut self, r: Rect, a: Action) {
        let mut r = self.shift(r);
        if let Some(c) = self.clip {
            r = r.intersect(c);
        }
        if r.w > 0.0 && r.h > 0.0 {
            self.hits.push(Hit { rect: r, action: a });
        }
    }

    pub fn drag(&mut self, r: Rect, d: Drag) {
        let r = self.shift(r);
        self.drags.push((r, d));
    }

    fn shift(&self, r: Rect) -> Rect {
        r.offset(self.g.offset_x, self.g.offset_y)
    }

    pub fn is_pressed(&self, a: &Action) -> bool {
        self.press.held && self.press.action.as_ref() == Some(a)
    }

    pub fn press_of(&self, a: &Action) -> f32 {
        if self.press.action.as_ref() == Some(a) {
            self.press.amount
        } else {
            0.0
        }
    }

    pub fn highlight(&self, a: &Action) -> f32 {
        if self.press.action.as_ref() == Some(a) {
            self.press.fade
        } else {
            0.0
        }
    }

    pub fn anim(&mut self, k: impl std::hash::Hash, target: f32, timing: Timing) -> f32 {
        self.anims.get(anim::key(k), target, timing)
    }

    pub fn appear(&mut self, k: impl std::hash::Hash, timing: Timing) -> f32 {
        self.anims.get_from(anim::key(k), 0.0, 1.0, timing)
    }

    pub fn toggle_anim(&mut self, k: impl std::hash::Hash, on: bool) -> f32 {
        self.anim(k, if on { 1.0 } else { 0.0 }, anim::motion().fast)
    }

    pub fn clip(&mut self, r: Rect) {
        self.g.push_clip(r);
        self.clip = Some(self.shift(r));
    }

    pub fn unclip(&mut self) {
        self.g.pop_clip();
        self.clip = None;
    }

    pub fn text(&mut self, x: f32, y: f32, s: &str, st: Style, c: Color) -> f32 {
        self.f.draw(self.g, x, y, s, st, c)
    }

    pub fn line(&mut self, r: Rect, s: &str, st: Style, c: Color, a: Align) {
        self.f.line(self.g, r, s, st, c, a)
    }

    pub fn measure(&mut self, s: &str, st: Style) -> f32 {
        self.f.measure(self.g, s, st)
    }

    pub fn wrap(&mut self, s: &str, st: Style, w: f32) -> Vec<String> {
        self.f.wrap(self.g, s, st, w)
    }

    pub fn para(&mut self, x: f32, y: f32, w: f32, s: &str, st: Style, c: Color, a: Align) -> f32 {
        let lines = self.wrap(s, st, w);
        for (n, l) in lines.iter().enumerate() {
            self.line(
                Rect::new(x, y + n as f32 * st.line, w, st.line),
                l,
                st,
                c,
                a,
            );
        }
        lines.len() as f32 * st.line
    }

    pub fn icon(&mut self, name: &str, cx: f32, cy: f32, size: f32, c: Color) {
        self.icon_w(name, cx, cy, size, Weight::Regular, c);
    }

    pub fn icon_w(&mut self, name: &str, cx: f32, cy: f32, size: f32, w: Weight, c: Color) {
        self.i.draw(
            self.g,
            self.f,
            name,
            Rect::centered(cx, cy, size, size),
            w,
            c,
        );
    }

    pub fn spinner(&mut self, cx: f32, cy: f32, size: f32, c: Color) {
        let phase = (self.time * 12.0) as usize % 12;
        let width = (size * 0.09).max(1.5);
        let len = size * 0.3;
        let r = size * 0.5 - len * 0.5;
        for k in 0..12 {
            let a = k as f32 / 12.0 * std::f32::consts::TAU - std::f32::consts::FRAC_PI_2;
            let age = (phase + 12 - k) % 12;
            let alpha = 1.0 - age as f32 / 12.0 * 0.8;
            self.g.spoke(
                cx + a.cos() * r,
                cy + a.sin() * r,
                len,
                width,
                a,
                c.alpha(alpha),
            );
        }
    }

    pub fn face(&mut self, r: Rect, surface: Surface, dark: bool) -> Glass {
        let levels = (surface != Surface::Lens).then(|| self.g.levels(r));
        glass::face(self.t, self.transparency, surface, r, dark, levels)
    }

    pub fn glass(&mut self, r: Rect, radius: f32, surface: Surface, dark: bool) {
        let f = self.face(r, surface, dark);
        self.g.glass(r, radius, &f);
    }

    pub fn glass_button(&mut self, r: Rect, a: &Action, dark: bool, tint: Option<Color>) -> Rect {
        let k = self.press_of(a);
        let grow = |d: f32| ((d * 0.08).min(6.0)) * k;
        let b = Rect::centered(r.cx(), r.cy(), r.w + grow(r.w), r.h + grow(r.h));
        let mut f = self.face(b, Surface::Control, dark);
        if let Some(t) = tint {
            f.tint = t.alpha(0.94);
        }
        if self.press.action.as_ref() == Some(a) {
            let strength = if dark || tint.is_some() { 0.16 } else { 0.3 };
            let (x, y) = self.press.at;
            f.press = Some((
                x - self.g.offset_x,
                y - self.g.offset_y,
                strength * self.press.light.clamp(0.0, 1.2),
            ));
        }
        self.g.glass(b, b.h * 0.5, &f);
        self.hit(r, a.clone());
        b
    }

    pub fn symbol_button(&mut self, r: Rect, icon: &str, a: Action, tint: Option<Color>) {
        let b = self.glass_button(r, &a, false, tint);
        let ink = if tint.is_some() {
            Color::white(1.0)
        } else {
            self.t.label
        };
        let k = b.w / r.w;
        self.icon_w(icon, b.cx(), b.cy(), 17.0 * k, Weight::Medium, ink);
    }

    pub fn status_bar(&mut self, clock: &str, s: &Status, wifi: &WifiState, ink: Color) {
        let cy = self.t.status_h * 0.5;
        let st = self.t.headline;
        let m = self.t.margin + 12.0;
        self.line(
            Rect::new(m, cy - 11.0, 100.0, 22.0),
            clock,
            st,
            ink,
            Align::Left,
        );
        let mut x = self.w() - m;
        if let Some(level) = s.battery {
            let body = Rect::new(x - 25.0, cy - 6.0, 25.0, 12.0);
            if !self.i.draw_deb(self.g, "status.battery", body, ink) {
                let fill = if s.charging {
                    self.t.green
                } else if level <= 20 {
                    self.t.red
                } else {
                    ink
                };
                if s.charging {
                    self.i.draw(
                        self.g,
                        self.f,
                        "battery.100percent.bolt",
                        body,
                        Weight::Regular,
                        fill,
                    );
                } else if level >= 95 {
                    self.i.draw(
                        self.g,
                        self.f,
                        "battery.100percent",
                        body,
                        Weight::Regular,
                        fill,
                    );
                } else if level > 20 && level <= 30 {
                    self.i.draw(
                        self.g,
                        self.f,
                        "battery.25percent",
                        body,
                        Weight::Regular,
                        fill,
                    );
                } else {
                    let fit = self.i.fit(self.f, "battery.0percent", body);
                    self.i.draw(
                        self.g,
                        self.f,
                        "battery.0percent",
                        body,
                        Weight::Regular,
                        ink.alpha(0.45),
                    );
                    let inner = Rect::new(fit.x + 2.0, fit.y + 2.0, fit.w - 6.5, fit.h - 4.0);
                    let w = (inner.w * level as f32 / 100.0).max(1.5);
                    self.g
                        .rect(Rect::new(inner.x, inner.y, w, inner.h), 1.5, fill);
                }
            }
            x = body.x - 6.0;
        }
        if wifi.connected.is_some() {
            let r = Rect::new(x - 15.0, cy - 6.0, 15.0, 12.0);
            if !self.i.draw_deb(self.g, "status.wifi", r, ink) {
                self.i
                    .draw(self.g, self.f, "wifi", r, Weight::Semibold, ink);
            }
            x = r.x - 6.0;
        }
        if let Some(bars) = s.cellular {
            let r = Rect::new(x - 17.0, cy - 6.0, 17.0, 12.0);
            if !self.i.draw_deb(self.g, "status.cellular", r, ink) {
                for k in 0..4 {
                    let h = 4.5 + k as f32 * 2.5;
                    let c = if k < bars { ink } else { ink.alpha(0.3) };
                    self.g.rect(
                        Rect::new(r.x + k as f32 * 4.6, r.bottom() - h, 3.2, h),
                        1.0,
                        c,
                    );
                }
            }
        }
        self.hit(
            Rect::new(0.0, 0.0, self.w(), self.t.status_h),
            Action::Go(Screen::Settings),
        );
    }

    pub fn home_indicator(&mut self, ink: Color) {
        let r = Rect::new(self.w() * 0.5 - 67.0, self.h() - 13.0, 134.0, 5.0);
        self.g.rect(r, 2.5, ink);
    }
}

#[derive(Default, Clone, Copy)]
pub struct Scroll {
    pub y: f32,
    pub max: f32,
    pub vel: f32,
}

impl Scroll {
    pub fn set_content(&mut self, content: f32, view: f32) {
        self.max = (content - view).max(0.0);
        self.y = self.y.clamp(0.0, self.max);
    }
    pub fn by(&mut self, d: f32) {
        self.y = (self.y + d).clamp(0.0, self.max);
    }
    pub fn step(&mut self, dt: f32) -> bool {
        if self.vel.abs() < 5.0 {
            self.vel = 0.0;
            return false;
        }
        self.by(self.vel * dt);
        self.vel *= (-4.0 * dt).exp();
        true
    }
}
