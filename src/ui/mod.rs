pub mod now_playing;
pub mod settings;

use crate::font::{Align, Fonts, Style, Weight};
use crate::gfx::Gfx;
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
    Noop,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Drag {
    Scrub,
    Volume,
    Reorder(usize),
}

pub struct Hit {
    pub rect: Rect,
    pub action: Action,
}

pub struct Ui<'a> {
    pub g: &'a mut Gfx,
    pub f: &'a mut Fonts,
    pub i: &'a Icons,
    pub t: &'a Theme,
    pub hits: Vec<Hit>,
    pub drags: Vec<(Rect, Drag)>,
    pub pressed: Option<Action>,
    pub time: f32,
    clip: Option<Rect>,
}

impl<'a> Ui<'a> {
    pub fn new(
        g: &'a mut Gfx,
        f: &'a mut Fonts,
        i: &'a Icons,
        t: &'a Theme,
        pressed: Option<Action>,
        time: f32,
    ) -> Self {
        Ui {
            g,
            f,
            i,
            t,
            hits: Vec::new(),
            drags: Vec::new(),
            pressed,
            time,
            clip: None,
        }
    }

    pub fn w(&self) -> f32 {
        self.g.width
    }
    pub fn h(&self) -> f32 {
        self.g.height
    }

    pub fn hit(&mut self, r: Rect, a: Action) {
        let mut r = r.offset(0.0, self.g.offset_y);
        if let Some(c) = self.clip {
            r = r.intersect(c);
        }
        if r.w > 0.0 && r.h > 0.0 {
            self.hits.push(Hit { rect: r, action: a });
        }
    }

    pub fn drag(&mut self, r: Rect, d: Drag) {
        self.drags.push((r.offset(0.0, self.g.offset_y), d));
    }

    pub fn is_pressed(&self, a: &Action) -> bool {
        self.pressed.as_ref() == Some(a)
    }

    pub fn clip(&mut self, r: Rect) {
        self.g.push_clip(r);
        self.clip = Some(r.offset(0.0, self.g.offset_y));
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
        let phase = (self.time * 10.0) as usize;
        for k in 0..8 {
            let a = k as f32 / 8.0 * std::f32::consts::TAU;
            let age = (phase + 8 - k % 8) % 8;
            let alpha = 1.0 - age as f32 / 8.0 * 0.85;
            let r = size * 0.36;
            self.g.circle(
                cx + a.cos() * r,
                cy + a.sin() * r,
                size * 0.2,
                c.alpha(alpha),
            );
        }
    }

    pub fn glass(&mut self, r: Rect, radius: f32, dark: bool) {
        let (blur, dy, sc) = self.t.glass_shadow;
        let shadow = if dark {
            Color::black(0.35)
        } else {
            sc.alpha(3.0)
        };
        self.g.shadow(r, radius, blur.max(18.0), dy, shadow);
        let gl = if dark {
            &self.t.glass_dark
        } else {
            &self.t.glass_light
        };
        self.g.glass(r, radius, gl);
        if !dark {
            self.g.stroke(r, radius, 0.5, Color::black(0.08));
        }
    }

    pub fn status_bar(&mut self, clock: &str, s: &Status, wifi: &WifiState, ink: Color) {
        let cy = self.t.status_h * 0.5;
        let st = self.t.headline;
        self.line(
            Rect::new(28.0, cy - 11.0, 100.0, 22.0),
            clock,
            st,
            ink,
            Align::Left,
        );
        let mut x = self.w() - 26.0;
        if let Some(level) = s.battery {
            let body = Rect::new(x - 27.0, cy - 6.5, 25.0, 13.0);
            if !self.i.draw_deb(self.g, "status.battery", body, ink) {
                self.g.stroke(body, 3.5, 1.0, ink.alpha(0.4));
                self.g.rect(
                    Rect::new(body.right() + 1.0, cy - 2.5, 1.6, 5.0),
                    0.8,
                    ink.alpha(0.4),
                );
                let inner = body.inset(2.0);
                let fill = if s.charging {
                    self.t.green
                } else if level <= 20 {
                    self.t.red
                } else {
                    ink
                };
                self.g.rect(
                    Rect::new(
                        inner.x,
                        inner.y,
                        (inner.w * level as f32 / 100.0).max(2.0),
                        inner.h,
                    ),
                    2.0,
                    fill,
                );
                if s.charging {
                    self.icon("bolt.fill", body.cx(), cy, 11.0, ink);
                }
            }
            x = body.x - 7.0;
        }
        if wifi.connected.is_some() {
            let r = Rect::new(x - 17.0, cy - 6.5, 17.0, 13.0);
            if !self.i.draw_deb(self.g, "status.wifi", r, ink) {
                self.i
                    .draw(self.g, self.f, "wifi", r, Weight::Semibold, ink);
            }
            x = r.x - 6.0;
        }
        if let Some(bars) = s.cellular {
            let r = Rect::new(x - 18.0, cy - 6.0, 18.0, 12.0);
            if !self.i.draw_deb(self.g, "status.cellular", r, ink) {
                for k in 0..4 {
                    let h = 4.5 + k as f32 * 2.5;
                    let c = if k < bars { ink } else { ink.alpha(0.3) };
                    self.g.rect(
                        Rect::new(r.x + k as f32 * 4.8, r.bottom() - h, 3.2, h),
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

pub fn ease(v: &mut f32, target: f32, dt: f32, rate: f32) -> bool {
    let d = target - *v;
    if d.abs() < 0.002 {
        *v = target;
        return false;
    }
    *v += d * (1.0 - (-rate * dt).exp());
    true
}
