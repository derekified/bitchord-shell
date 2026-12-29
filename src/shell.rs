use crate::anim::{self, motion, Anims, Spring, Tween};
use crate::font::Fonts;
use crate::gfx::{Gfx, TexId};
use crate::glass::Surface;
use crate::iconset::Icons;
use crate::player::{Player, Sleep};
use crate::system::{BluetoothState, Cmd, Status, System, Update, WifiState};
use crate::theme::{Color, Rect, Theme};
use crate::ui::{now_playing, settings, Action, Drag, Hit, Key, Panel, Press, Screen, Scroll, Ui};
use std::collections::HashMap;
use std::path::PathBuf;
use std::time::{Duration, Instant};

#[derive(Clone, PartialEq, Debug)]
pub enum Sheet {
    Menu,
    Sleep,
    Info,
    Offset,
    Output,
    Library(Option<Filter>),
    WifiInfo(String),
    BtInfo(String),
    LearnMore,
    Join { ssid: String, hidden: bool },
}

#[derive(Clone, PartialEq, Debug)]
pub enum Filter {
    Album(String),
    Artist(String),
}

pub struct Form {
    pub fields: [String; 2],
    pub focus: usize,
    pub shift: bool,
    pub symbols: bool,
    pub reveal: bool,
}

impl Default for Form {
    fn default() -> Self {
        Form {
            fields: Default::default(),
            focus: 0,
            shift: false,
            symbols: false,
            reveal: false,
        }
    }
}

#[derive(Default)]
struct Pointer {
    down: bool,
    start: (f32, f32),
    last: (f32, f32),
    moved: bool,
    action: Option<Action>,
    drag: Option<(Rect, Drag)>,
    vel: f32,
    at: Option<Instant>,
    gesture: Option<Gesture>,
    origin: f32,
}

#[derive(Clone, Copy, PartialEq)]
enum Gesture {
    Scroll,
    Back,
    Sheet,
    Swipe,
}

pub struct Art {
    pub cover: TexId,
    pub blur: TexId,
}

#[derive(Clone, Copy)]
pub struct Nav {
    pub from: Screen,
    pub push: bool,
    pub scroll: Scroll,
    pub toggle: f32,
    pub t: Tween,
}

pub struct Shell {
    pub status_h: f32,
    pub player: Player,
    pub system: System,
    pub screen: Screen,
    pub stack: Vec<Screen>,
    pub panel: Panel,
    pub shown_panel: Panel,
    pub panel_t: f32,
    panel_tw: Tween,
    pub art_scale: f32,
    art_spring: Spring,
    pub sheet: Option<Sheet>,
    pub sheet_t: f32,
    sheet_tw: Tween,
    pub closing: bool,
    pub sheet_drag: f32,
    sheet_drag_spring: Spring,
    pub keyboard_t: f32,
    keyboard_tw: Tween,
    pub nav: Option<Nav>,
    cancelling: bool,
    dirty_after: bool,
    pub swipe: Spring,
    pub track_fade: Tween,
    shown_track: Option<PathBuf>,
    pub transparency: f32,
    pub dragging_glass: bool,
    pub glass_press: Spring,
    pub toggle_press: Spring,
    toggle_spring: Spring,
    toggle_drag: Option<f32>,
    pub glass_dark: bool,
    glass_hold: f32,
    pub form: Form,
    pub wifi: WifiState,
    pub bt: BluetoothState,
    pub status: Status,
    pub busy: Option<String>,
    pub scanning: bool,
    pub editing: bool,
    pub toast: Option<(String, Instant)>,
    pub toast_t: Tween,
    pub scroll: Scroll,
    pub panel_scroll: Scroll,
    pub sheet_scroll: Scroll,
    pub lyrics_follow: bool,
    pub lyrics_y: f32,
    pub lyrics_target: Option<f32>,
    lyrics_spring: Spring,
    pub scrub: Option<f32>,
    pub dragging_volume: bool,
    pub reorder: Option<(usize, f32)>,
    pub toggle_t: f32,
    pub art: HashMap<PathBuf, Option<Art>>,
    pub thumbs: HashMap<PathBuf, Option<TexId>>,
    pub art_revision: u64,
    pub clock: String,
    anims: Anims,
    press: Press,
    press_spring: Spring,
    light_spring: Spring,
    fade_tw: Tween,
    width: f32,
    hits: Vec<Hit>,
    drags: Vec<(Rect, Drag)>,
    ptr: Pointer,
    start: Instant,
    pub dirty: bool,
}

impl Shell {
    pub fn new(r: &Renderer, audio: Option<sdl2::AudioSubsystem>) -> Self {
        let player = Player::new(crate::player::audio::Audio::new(audio));
        let mut s = Shell {
            status_h: r.theme.status_h,
            player,
            system: System::start(),
            screen: Screen::Player,
            stack: Vec::new(),
            panel: Panel::Art,
            shown_panel: Panel::Art,
            panel_t: 0.0,
            panel_tw: Tween::new(0.0),
            art_scale: 0.88,
            art_spring: Spring::new(0.88),
            sheet: None,
            sheet_t: 0.0,
            sheet_tw: Tween::new(0.0),
            closing: false,
            sheet_drag: 0.0,
            sheet_drag_spring: Spring::default(),
            keyboard_t: 0.0,
            keyboard_tw: Tween::new(0.0),
            nav: None,
            cancelling: false,
            dirty_after: false,
            swipe: Spring::default(),
            track_fade: Tween::new(1.0),
            shown_track: None,
            transparency: load_transparency(),
            dragging_glass: false,
            glass_press: Spring::default(),
            toggle_press: Spring::default(),
            toggle_spring: Spring::default(),
            toggle_drag: None,
            glass_dark: true,
            glass_hold: 0.0,
            form: Form::default(),
            wifi: WifiState::default(),
            bt: BluetoothState::default(),
            status: Status::default(),
            busy: None,
            scanning: false,
            editing: false,
            toast: None,
            toast_t: Tween::new(0.0),
            scroll: Scroll::default(),
            panel_scroll: Scroll::default(),
            sheet_scroll: Scroll::default(),
            lyrics_follow: true,
            lyrics_y: 0.0,
            lyrics_target: None,
            lyrics_spring: Spring::default(),
            scrub: None,
            dragging_volume: false,
            reorder: None,
            toggle_t: 0.0,
            art: HashMap::new(),
            thumbs: HashMap::new(),
            art_revision: 0,
            clock: String::new(),
            anims: Anims::default(),
            press: Press::default(),
            press_spring: Spring::default(),
            light_spring: Spring::default(),
            fade_tw: Tween::new(0.0),
            width: r.g.width,
            hits: Vec::new(),
            drags: Vec::new(),
            ptr: Pointer::default(),
            start: Instant::now(),
            dirty: true,
        };
        match std::env::var("BITCHORD_SHELL_START_MODE")
            .unwrap_or_default()
            .as_str()
        {
            "settings" | "menu" => s.go(Screen::Settings),
            "wifi" => {
                s.go(Screen::Settings);
                s.go(Screen::Wifi);
            }
            "bluetooth" | "bt" => {
                s.go(Screen::Settings);
                s.go(Screen::Bluetooth);
            }
            "glass" => {
                s.go(Screen::Settings);
                s.go(Screen::Glass);
            }
            "sync" => {
                s.go(Screen::Settings);
                s.go(Screen::Sync);
            }
            "lyrics" => s.set_panel(Panel::Lyrics),
            "queue" => s.set_panel(Panel::Queue),
            _ => {}
        }
        match std::env::var("BITCHORD_SHELL_START_MODE")
            .unwrap_or_default()
            .as_str()
        {
            "more" => s.open(Sheet::Menu),
            "output" => s.open(Sheet::Output),
            "library" => s.open(Sheet::Library(None)),
            "join" => {
                s.go(Screen::Settings);
                s.go(Screen::Wifi);
                s.act(Action::WifiOther);
            }
            _ => {}
        }
        s.nav = None;
        s
    }

    fn watch(&self) {
        let output = self.sheet == Some(Sheet::Output);
        self.system.send(Cmd::Watch {
            wifi: self.screen == Screen::Wifi,
            bluetooth: self.screen == Screen::Bluetooth || output,
        });
    }

    fn go(&mut self, s: Screen) {
        if s == self.screen {
            return;
        }
        self.stack.push(self.screen);
        self.transition(s, true, 0.0);
    }

    fn transition(&mut self, to: Screen, push: bool, start: f32) {
        let mut t = Tween::new(start);
        t.go(1.0, motion().page);
        let nav = Nav {
            from: self.screen,
            push,
            scroll: self.scroll,
            toggle: self.toggle_t,
            t,
        };
        self.enter(to);
        self.cancelling = false;
        self.nav = Some(nav);
    }

    fn enter(&mut self, s: Screen) {
        self.screen = s;
        self.sheet = None;
        self.closing = false;
        self.sheet_tw.set(0.0);
        self.sheet_t = 0.0;
        self.sheet_drag = 0.0;
        self.keyboard_tw.set(0.0);
        self.keyboard_t = 0.0;
        self.editing = false;
        self.scroll = Scroll::default();
        self.toggle_t = if self.toggle_on() { 1.0 } else { 0.0 };
        self.toggle_spring = Spring::new(self.toggle_t);
        self.toggle_press = Spring::default();
        self.toggle_drag = None;
        self.watch();
    }

    fn back(&mut self) {
        if self.sheet.is_some() && !self.closing {
            self.close_sheet();
        } else if let Some(s) = self.stack.pop() {
            self.transition(s, false, 0.0);
        } else if self.panel != Panel::Art {
            self.set_panel(Panel::Art);
        }
    }

    fn toggle_for(&self, s: Screen) -> f32 {
        let on = match s {
            Screen::Wifi => self.wifi.radio_on,
            Screen::Bluetooth => self.bt.powered,
            _ => false,
        };
        if on {
            1.0
        } else {
            0.0
        }
    }

    pub fn toggle_on(&self) -> bool {
        match self.screen {
            Screen::Wifi => self.wifi.radio_on,
            Screen::Bluetooth => self.bt.powered,
            _ => false,
        }
    }

    fn set_panel(&mut self, p: Panel) {
        let p = if p == self.panel { Panel::Art } else { p };
        self.panel = p;
        if p != Panel::Art {
            self.shown_panel = p;
            self.panel_scroll = Scroll::default();
            self.lyrics_follow = true;
            self.lyrics_target = None;
            if p == Panel::Lyrics {
                self.lyrics_y = 0.0;
                self.lyrics_spring = Spring::default();
            }
        }
    }

    fn open(&mut self, s: Sheet) {
        if self.sheet.is_none() {
            self.sheet_tw.set(0.0);
            self.sheet_t = 0.0;
            self.keyboard_tw.set(0.0);
        }
        if self.closing {
            self.sheet_tw.set(self.sheet_t);
        }
        self.closing = false;
        self.sheet_drag = 0.0;
        self.sheet_drag_spring = Spring::default();
        self.sheet = Some(s);
        self.sheet_scroll = Scroll::default();
        self.watch();
    }

    fn close_sheet(&mut self) {
        if self.sheet.is_some() {
            self.closing = true;
        }
    }

    pub fn notify(&mut self, msg: impl Into<String>) {
        self.toast = Some((msg.into(), Instant::now()));
        self.toast_t.go(1.0, motion().toast_in);
    }

    pub fn snap_lyrics(&mut self, y: f32) {
        self.lyrics_y = y;
        self.lyrics_spring = Spring::new(y);
    }

    pub fn sheet_offset(&self, travel: f32) -> f32 {
        (1.0 - self.sheet_t) * travel + self.sheet_drag * self.sheet_t
    }

    pub fn act(&mut self, a: Action) {
        self.dirty = true;
        match a {
            Action::Go(s) => self.go(s),
            Action::Back => self.back(),
            Action::PlayPause => self.player.toggle(),
            Action::Next => self.player.next(),
            Action::Previous => self.player.previous(),
            Action::Like => self.player.toggle_like(),
            Action::Panel(p) => self.set_panel(p),
            Action::Shuffle => self.player.toggle_shuffle(),
            Action::Repeat => self.player.cycle_repeat(),
            Action::Autoplay => {
                self.player.autoplay = !self.player.autoplay;
                self.player.save();
            }
            Action::Menu => self.open(Sheet::Menu),
            Action::Output => self.open(Sheet::Output),
            Action::Library => self.open(Sheet::Library(None)),
            Action::CloseSheet => self.close_sheet(),
            Action::Seek(t) => {
                self.player.seek(t + self.player.lyrics_offset);
                self.lyrics_follow = true;
            }
            Action::Jump(i) => self.player.jump(i),
            Action::ClearQueue => self.player.clear_upcoming(),
            Action::RemoveQueued(i) => self.player.remove(i),
            Action::PlayNext(i) => {
                self.player.play_next(i);
                self.notify("Added to Next in queue");
            }
            Action::PlayLibrary(i) => {
                let (list, name) = self.library_view();
                let start = list.iter().position(|x| *x == i).unwrap_or(0);
                self.player.play_list(list, start, &name);
                self.close_sheet();
            }
            Action::SleepMenu => self.open(Sheet::Sleep),
            Action::Sleep(m) => {
                self.player.sleep = Sleep::At(Instant::now() + Duration::from_secs(m as u64 * 60));
                self.close_sheet();
                self.notify(format!("Sleep timer set for {m} min"));
            }
            Action::SleepEnd => {
                self.player.sleep = Sleep::EndOfTrack;
                self.close_sheet();
                self.notify("Pausing after this song");
            }
            Action::SleepOff => {
                self.player.sleep = Sleep::Off;
                self.player.audio.gain = 1.0;
                self.close_sheet();
            }
            Action::SongInfo => self.open(Sheet::Info),
            Action::LyricsOffset => self.open(Sheet::Offset),
            Action::OffsetBy(ms) => {
                if ms == 0 {
                    self.player.lyrics_offset = 0.0;
                } else {
                    self.player.lyrics_offset += ms as f64 / 1000.0;
                }
            }
            Action::OpenAlbum => {
                if let Some(a) = self.player.current().map(|t| t.album.clone()) {
                    self.open(Sheet::Library(Some(Filter::Album(a))));
                }
            }
            Action::OpenArtist => {
                if let Some(a) = self.player.current().map(|t| t.artist.clone()) {
                    self.open(Sheet::Library(Some(Filter::Artist(a))));
                }
            }
            Action::OutputDevice(d) => {
                self.player.audio.open_device(d);
                self.close_sheet();
            }
            Action::WifiToggle => {
                self.wifi.radio_on = !self.wifi.radio_on;
                self.system.send(Cmd::WifiPower(self.wifi.radio_on));
            }
            Action::WifiJoin(ssid) => {
                let Some(n) = self.wifi.networks.iter().find(|n| n.ssid == ssid).cloned() else {
                    return;
                };
                if self.editing {
                    if let Some(name) = n.saved {
                        self.system.send(Cmd::WifiForget(name));
                    }
                } else if n.secured && n.saved.is_none() {
                    self.form = Form {
                        focus: 1,
                        ..Default::default()
                    };
                    self.open(Sheet::Join {
                        ssid,
                        hidden: false,
                    });
                } else {
                    self.system.send(Cmd::WifiConnect {
                        ssid,
                        password: None,
                        hidden: false,
                    });
                }
            }
            Action::WifiOther => {
                self.form = Form::default();
                self.open(Sheet::Join {
                    ssid: String::new(),
                    hidden: true,
                });
            }
            Action::WifiInfo(s) => self.open(Sheet::WifiInfo(s)),
            Action::WifiForget(s) => {
                self.system.send(Cmd::WifiForget(s));
                self.close_sheet();
            }
            Action::Edit => self.editing = !self.editing,
            Action::LearnMore => self.open(Sheet::LearnMore),
            Action::BtToggle => {
                self.bt.powered = !self.bt.powered;
                self.system.send(Cmd::BtPower(self.bt.powered));
            }
            Action::BtDevice(mac) => {
                if let Some(d) = self.bt.devices.iter().find(|d| d.mac == mac).cloned() {
                    self.system.send(Cmd::BtToggle(d));
                }
            }
            Action::BtInfo(m) => self.open(Sheet::BtInfo(m)),
            Action::BtForget(m) => {
                self.system.send(Cmd::BtForget(m));
                self.close_sheet();
            }
            Action::Rescan => {
                self.player.rescan();
                self.notify("Rescanning library");
            }
            Action::Key(k) => self.key(k),
            Action::Field(i) => self.form.focus = i,
            Action::Submit => self.submit(),
            Action::ClearField(i) => self.form.fields[i].clear(),
            Action::Reveal => self.form.reveal = !self.form.reveal,
            Action::GlassPreset(i) => {
                self.transparency = i as f32 / 4.0;
                save_transparency(self.transparency);
            }
            Action::Noop => {}
        }
    }

    pub fn library_view(&self) -> (Vec<usize>, String) {
        let filter = match &self.sheet {
            Some(Sheet::Library(f)) => f.clone(),
            _ => None,
        };
        let list = self
            .player
            .tracks
            .iter()
            .enumerate()
            .filter(|(_, t)| match &filter {
                Some(Filter::Album(a)) => &t.album == a,
                Some(Filter::Artist(a)) => &t.artist == a,
                None => true,
            })
            .map(|(i, _)| i)
            .collect();
        let name = match filter {
            Some(Filter::Album(a)) | Some(Filter::Artist(a)) => a,
            None => "Library".into(),
        };
        (list, name)
    }

    fn key(&mut self, k: Key) {
        let f = &mut self.form;
        match k {
            Key::Char(c) => {
                let c = if f.shift { c.to_ascii_uppercase() } else { c };
                f.fields[f.focus].push(c);
                f.shift = false;
            }
            Key::Shift => f.shift = !f.shift,
            Key::Back => {
                f.fields[f.focus].pop();
            }
            Key::Mode => f.symbols = !f.symbols,
            Key::Space => f.fields[f.focus].push(' '),
            Key::Enter => {
                if f.focus == 0 {
                    f.focus = 1;
                } else {
                    self.submit();
                }
            }
        }
    }

    fn submit(&mut self) {
        let Some(Sheet::Join { ssid, hidden }) = self.sheet.clone() else {
            return;
        };
        let ssid = if hidden {
            self.form.fields[0].trim().to_string()
        } else {
            ssid
        };
        if ssid.is_empty() {
            self.form.focus = 0;
            return;
        }
        let pw = self.form.fields[1].clone();
        self.system.send(Cmd::WifiConnect {
            ssid,
            password: Some(pw),
            hidden,
        });
        self.close_sheet();
    }

    pub fn text_input(&mut self, s: &str) {
        if matches!(self.sheet, Some(Sheet::Join { .. })) && !self.closing {
            let f = &mut self.form;
            f.fields[f.focus].push_str(s);
            self.dirty = true;
        }
    }

    pub fn keyboard(&mut self, k: sdl2::keyboard::Keycode) -> bool {
        use sdl2::keyboard::Keycode as K;
        self.dirty = true;
        if matches!(self.sheet, Some(Sheet::Join { .. })) && !self.closing {
            match k {
                K::Backspace => self.key(Key::Back),
                K::Return | K::KpEnter => self.key(Key::Enter),
                K::Tab => self.form.focus = 1 - self.form.focus,
                K::Escape => self.close_sheet(),
                _ => {}
            }
            return true;
        }
        match k {
            K::Escape => {
                if self.screen == Screen::Player && self.sheet.is_none() && self.panel == Panel::Art
                {
                    return false;
                }
                self.back();
            }
            K::Space | K::AudioPlay => self.act(Action::PlayPause),
            K::Right | K::AudioNext => self.act(Action::Next),
            K::Left | K::AudioPrev => self.act(Action::Previous),
            K::Up | K::VolumeUp => {
                self.player.audio.volume = (self.player.audio.volume + 0.05).min(1.0)
            }
            K::Down | K::VolumeDown => {
                self.player.audio.volume = (self.player.audio.volume - 0.05).max(0.0)
            }
            K::S => self.act(Action::Go(Screen::Settings)),
            K::L => self.act(Action::Panel(Panel::Lyrics)),
            K::Q => self.act(Action::Panel(Panel::Queue)),
            _ => {}
        }
        true
    }

    fn active_scroll(&mut self) -> &mut Scroll {
        if self.sheet.is_some() {
            &mut self.sheet_scroll
        } else if self.screen == Screen::Player {
            &mut self.panel_scroll
        } else {
            &mut self.scroll
        }
    }

    pub fn wheel(&mut self, d: f32) {
        if self.screen == Screen::Player && self.sheet.is_none() && self.panel == Panel::Lyrics {
            self.lyrics_follow = false;
            self.panel_scroll.y = self.lyrics_y;
        }
        self.active_scroll().by(d);
        self.dirty = true;
    }

    pub fn pointer_down(&mut self, x: f32, y: f32) {
        let drag = self
            .drags
            .iter()
            .rev()
            .find(|(r, _)| r.contains(x, y))
            .copied();
        let action = self
            .hits
            .iter()
            .rev()
            .find(|h| h.rect.contains(x, y))
            .map(|h| h.action.clone());
        self.active_scroll().vel = 0.0;
        self.press = Press {
            action: action.clone(),
            at: (x, y),
            held: action.is_some(),
            amount: 0.0,
            light: 0.0,
            fade: if action.is_some() { 1.0 } else { 0.0 },
        };
        self.press_spring = Spring::default();
        self.light_spring = Spring::default();
        self.fade_tw.set(self.press.fade);
        self.ptr = Pointer {
            down: true,
            start: (x, y),
            last: (x, y),
            moved: false,
            action,
            drag,
            vel: 0.0,
            at: Some(Instant::now()),
            gesture: None,
            origin: self.toggle_t,
        };
        if let Some((r, d)) = drag {
            if d != Drag::Toggle {
                self.apply_drag(r, d, x, y);
            }
        }
        self.dirty = true;
    }

    fn apply_drag(&mut self, r: Rect, d: Drag, x: f32, y: f32) {
        let v = ((x - r.x) / r.w).clamp(0.0, 1.0);
        match d {
            Drag::Scrub => self.scrub = Some(v),
            Drag::Volume => {
                self.dragging_volume = true;
                self.player.audio.volume = v;
            }
            Drag::Reorder(i) => {
                let (from, _) = self.reorder.unwrap_or((i, y));
                self.reorder = Some((from, y));
            }
            Drag::Toggle => {
                let dx = x - self.ptr.start.0;
                self.toggle_drag =
                    Some((self.ptr.origin + dx / settings::TOGGLE_TRAVEL).clamp(0.0, 1.0));
            }
            Drag::Transparency => {
                self.dragging_glass = true;
                self.transparency = v;
            }
        }
    }

    fn release_press(&mut self) {
        self.press.held = false;
    }

    pub fn pointer_move(&mut self, x: f32, y: f32) {
        if !self.ptr.down {
            return;
        }
        self.dirty = true;
        let (dx, dy) = (x - self.ptr.start.0, y - self.ptr.start.1);
        if dx.hypot(dy) > 8.0 {
            self.ptr.moved = true;
        }
        if let Some((r, d)) = self.ptr.drag {
            if d == Drag::Toggle && !self.ptr.moved {
                return;
            }
            self.apply_drag(r, d, x, y);
            if let Drag::Reorder(i) = d {
                let row = now_playing::QUEUE_ROW;
                let steps = ((y - self.ptr.start.1) / row).round() as isize;
                if steps != 0 {
                    let to = (i as isize + steps).clamp(
                        self.player.index as isize + 1,
                        self.player.queue.len() as isize - 1,
                    ) as usize;
                    if to != i {
                        self.player.move_item(i, to);
                        self.ptr.start.1 += (to as isize - i as isize) as f32 * row;
                        self.ptr.drag = Some((r, Drag::Reorder(to)));
                        self.reorder = Some((to, y));
                    }
                }
            }
            self.ptr.last = (x, y);
            return;
        }
        if self.ptr.moved {
            self.ptr.action = None;
            self.release_press();
            let delta = self.ptr.last.1 - y;
            let now = Instant::now();
            let dt = self
                .ptr
                .at
                .map_or(0.016, |t| (now - t).as_secs_f32())
                .max(0.004);
            let open = self.sheet.is_some() && !self.closing;
            let gesture = *self.ptr.gesture.get_or_insert_with(|| {
                let horizontal = dx.abs() > dy.abs();
                if open {
                    if !horizontal
                        && dy > 0.0
                        && self.sheet_scroll.y <= 0.0
                        && !matches!(self.sheet, Some(Sheet::Join { .. }))
                    {
                        Gesture::Sheet
                    } else {
                        Gesture::Scroll
                    }
                } else if self.screen != Screen::Player
                    && horizontal
                    && dx > 0.0
                    && self.ptr.start.0 < 24.0
                {
                    Gesture::Back
                } else if self.screen == Screen::Player && self.panel == Panel::Art && horizontal {
                    Gesture::Swipe
                } else {
                    Gesture::Scroll
                }
            });
            let step = if matches!(gesture, Gesture::Back | Gesture::Swipe) {
                x - self.ptr.last.0
            } else {
                delta
            };
            self.ptr.vel = self.ptr.vel * 0.6 + (step / dt) * 0.4;
            self.ptr.at = Some(now);
            match gesture {
                Gesture::Back => {
                    let t = (dx / self.width).clamp(0.0, 1.0);
                    if let Some(&prev) = self.stack.last() {
                        self.cancelling = false;
                        self.nav = Some(Nav {
                            from: prev,
                            push: false,
                            scroll: Scroll::default(),
                            toggle: self.toggle_for(prev),
                            t: Tween::new(t),
                        });
                    }
                }
                Gesture::Sheet => {
                    self.sheet_drag = dy.max(0.0);
                    self.sheet_drag_spring = Spring::new(self.sheet_drag);
                }
                Gesture::Swipe => self.swipe = Spring::new(dx * 0.35),
                Gesture::Scroll => {
                    if self.screen == Screen::Player
                        && self.sheet.is_none()
                        && self.panel == Panel::Lyrics
                        && self.lyrics_follow
                    {
                        self.lyrics_follow = false;
                        self.panel_scroll.y = self.lyrics_y;
                    }
                    self.active_scroll().by(delta);
                }
            }
        }
        self.ptr.last = (x, y);
    }

    pub fn pointer_up(&mut self, x: f32, y: f32, height: f32) {
        if !self.ptr.down {
            return;
        }
        self.dirty = true;
        self.release_press();
        let p = std::mem::take(&mut self.ptr);
        if let Some((_, d)) = p.drag {
            match d {
                Drag::Scrub => {
                    if let (Some(v), Some(dur)) =
                        (self.scrub.take(), self.player.current().map(|t| t.duration))
                    {
                        self.player.seek(v as f64 * dur);
                    }
                }
                Drag::Volume => {
                    self.dragging_volume = false;
                    self.player.save();
                }
                Drag::Reorder(_) => self.reorder = None,
                Drag::Toggle => {
                    let next = match self.toggle_drag.take() {
                        Some(v) => v > 0.5,
                        None => !self.toggle_on(),
                    };
                    if next != self.toggle_on() {
                        self.act(if self.screen == Screen::Wifi {
                            Action::WifiToggle
                        } else {
                            Action::BtToggle
                        });
                    }
                }
                Drag::Transparency => {
                    self.dragging_glass = false;
                    save_transparency(self.transparency);
                }
            }
            return;
        }
        if !p.moved {
            if let Some(a) = p.action {
                self.act(a);
            }
            return;
        }
        let (dx, dy) = (x - p.start.0, y - p.start.1);
        match p.gesture {
            Some(Gesture::Back) => {
                let t = self.nav.map_or(0.0, |n| n.t.value);
                self.nav = None;
                if t > 0.35 || p.vel > 500.0 {
                    if let Some(prev) = self.stack.pop() {
                        self.transition(prev, false, t);
                    }
                } else if let Some(&prev) = self.stack.last() {
                    let mut tw = Tween::new(t);
                    tw.go(0.0, motion().page);
                    self.nav = Some(Nav {
                        from: prev,
                        push: false,
                        scroll: Scroll::default(),
                        toggle: self.toggle_for(prev),
                        t: tw,
                    });
                    self.cancelling = true;
                }
                return;
            }
            Some(Gesture::Sheet) => {
                if self.sheet_drag > 100.0 || p.vel < -600.0 {
                    self.close_sheet();
                }
                return;
            }
            Some(Gesture::Swipe) => {
                if dx.abs() > 70.0 {
                    self.act(if dx < 0.0 {
                        Action::Next
                    } else {
                        Action::Previous
                    });
                    self.swipe = Spring::new(-dx.signum() * 40.0);
                }
                return;
            }
            _ => {}
        }
        if p.start.1 < self.status_h + 10.0 && dy > 60.0 && self.screen == Screen::Player {
            self.go(Screen::Settings);
        } else if p.start.1 > height - 30.0 && dy < -60.0 && self.screen != Screen::Player {
            self.stack.clear();
            self.transition(Screen::Player, false, 0.0);
        } else {
            self.active_scroll().vel = p.vel.clamp(-4000.0, 4000.0);
        }
    }

    pub fn update(&mut self, dt: f32) -> bool {
        let m = motion();
        let mut anim = false;
        for u in self.system.drain() {
            self.dirty = true;
            match u {
                Update::Wifi(s) => self.wifi = s,
                Update::Bluetooth(s) => self.bt = s,
                Update::Status(s) => self.status = s,
                Update::Busy(b) => self.busy = b,
                Update::Scanning(s) => self.scanning = s,
                Update::Error(e) => self.notify(e),
            }
        }
        if self.player.tick() {
            self.dirty = true;
        }
        let clock = chrono::Local::now().format("%-I:%M").to_string();
        if clock != self.clock {
            self.clock = clock;
            self.dirty = true;
        }
        let track = self.player.current().map(|t| t.path.clone());
        if track != self.shown_track {
            if self.shown_track.is_some() {
                self.track_fade.set(0.0);
                self.track_fade.go(1.0, m.normal);
            }
            self.shown_track = track;
        }
        anim |= self.track_fade.step(dt);

        if let Some((_, t)) = &self.toast {
            if t.elapsed() > Duration::from_millis(2600) {
                self.toast_t.go(0.0, m.toast_out);
            }
            anim |= self.toast_t.step(dt);
            if self.toast_t.value == 0.0 && t.elapsed() > Duration::from_millis(2600) {
                self.toast = None;
                self.dirty = true;
            }
        }

        let pt = if self.panel == Panel::Art { 0.0 } else { 1.0 };
        anim |= self.panel_tw.track(pt, m.page, dt);
        self.panel_t = self.panel_tw.value;
        if self.panel_t == 0.0 {
            self.shown_panel = Panel::Art;
        }
        let at = if self.player.audio.playing { 1.0 } else { 0.88 };
        anim |= self.art_spring.step(at, m.bouncy, dt);
        self.art_scale = self.art_spring.x;

        if self.sheet.is_some() {
            let (to, timing) = if self.closing {
                (0.0, m.sheet_out)
            } else {
                (1.0, m.sheet_in)
            };
            anim |= self.sheet_tw.track(to, timing, dt);
            self.sheet_t = self.sheet_tw.value;
            let kb = matches!(self.sheet, Some(Sheet::Join { .. })) && !self.closing;
            anim |= self.keyboard_tw.track(
                if kb { 1.0 } else { 0.0 },
                if kb { m.keyboard_in } else { m.keyboard_out },
                dt,
            );
            self.keyboard_t = self.keyboard_tw.value;
            if !self.closing && self.ptr.gesture != Some(Gesture::Sheet) {
                anim |= self.sheet_drag_spring.step(0.0, m.gentle, dt);
                self.sheet_drag = self.sheet_drag_spring.x;
            }
            if self.closing && self.sheet_t == 0.0 {
                self.sheet = None;
                self.closing = false;
                self.sheet_drag = 0.0;
                self.sheet_drag_spring = Spring::default();
                self.watch();
                self.dirty = true;
            }
        }

        if self.ptr.gesture != Some(Gesture::Back) {
            if let Some(nav) = &mut self.nav {
                if nav.t.step(dt) {
                    anim = true;
                } else {
                    self.nav = None;
                    self.cancelling = false;
                    self.dirty = true;
                }
            }
        }
        if self.ptr.gesture != Some(Gesture::Swipe) {
            anim |= self.swipe.step(0.0, m.snappy, dt);
        }

        let target = self
            .toggle_drag
            .unwrap_or(if self.toggle_on() { 1.0 } else { 0.0 });
        let spec = if self.toggle_drag.is_some() {
            anim::DRAG
        } else {
            anim::KNOB
        };
        anim |= self.toggle_spring.step(target, spec, dt);
        self.toggle_t = self.toggle_spring.x;
        let held = matches!(self.ptr.drag, Some((_, Drag::Toggle)));
        let travelling = self.toggle_drag.is_none() && (self.toggle_t - target).abs() > 0.08;
        anim |= self
            .toggle_press
            .step(if held || travelling { 1.0 } else { 0.0 }, anim::PRESS, dt);
        anim |= self
            .glass_press
            .step(if self.dragging_glass { 1.0 } else { 0.0 }, anim::PRESS, dt);

        let held = self.press.held;
        anim |= self
            .press_spring
            .step(if held { 1.0 } else { 0.0 }, anim::PRESS, dt);
        anim |= self.light_spring.step(
            if held { 1.0 } else { 0.0 },
            if held {
                anim::LIGHT_RISE
            } else {
                anim::LIGHT_FADE
            },
            dt,
        );
        if !held {
            anim |= self.fade_tw.track(0.0, m.fade_out, dt);
        }
        self.press.amount = self.press_spring.x;
        self.press.light = self.light_spring.x;
        self.press.fade = self.fade_tw.value;

        if self.panel == Panel::Lyrics {
            if self.lyrics_follow {
                if let Some(t) = self.lyrics_target {
                    anim |= self.lyrics_spring.step(t, m.gentle, dt);
                    self.lyrics_y = self.lyrics_spring.x;
                    self.panel_scroll.y = self.lyrics_y;
                }
            } else {
                self.lyrics_y = self.panel_scroll.y;
                self.lyrics_spring = Spring::new(self.lyrics_y);
            }
        }
        if !self.ptr.down {
            anim |= self.active_scroll().step(dt);
        }
        self.anims.dt += dt;
        anim || self.anims.moving
            || self.busy.is_some()
            || self.scanning
            || (self.screen == Screen::Bluetooth && self.bt.discovering)
            || (matches!(self.sheet, Some(Sheet::Join { .. })) && !self.closing)
    }

    pub fn needs_frame(&self) -> bool {
        self.dirty
            || self.anims.moving
            || self.player.audio.playing
            || self.player.loading
            || self.player.lyrics_loading
    }

    fn ensure_art(&mut self, g: &mut Gfx) {
        if self.art_revision != self.player.revision {
            self.art_revision = self.player.revision;
            for a in self.art.drain().filter_map(|(_, a)| a) {
                g.release(a.cover);
                g.release(a.blur);
            }
            for t in self.thumbs.drain().filter_map(|(_, t)| t) {
                g.release(t);
            }
        }
        let Some(t) = self.player.current() else {
            return;
        };
        if self.art.contains_key(&t.path) {
            return;
        }
        if self.art.len() > 4 {
            for a in self.art.drain().filter_map(|(_, a)| a) {
                g.release(a.cover);
                g.release(a.blur);
            }
        }
        let art = t
            .art
            .as_ref()
            .and_then(|b| image::load_from_memory(b).ok())
            .map(|img| {
                let cover = if img.width() > 1200 {
                    img.resize(1200, 1200, image::imageops::FilterType::Triangle)
                } else {
                    img
                };
                let small = cover.resize_exact(256, 256, image::imageops::FilterType::Triangle);
                let blur = image::imageops::blur(&small.to_rgba8(), 28.0);
                Art {
                    cover: g.upload(&cover.to_rgba8()),
                    blur: g.upload(&blur),
                }
            });
        let path = t.path.clone();
        self.art.insert(path, art);
    }

    fn draw_screen(&mut self, ui: &mut Ui) {
        match self.screen {
            Screen::Player => now_playing::draw(ui, self),
            _ => settings::draw(ui, self),
        }
    }

    fn draw_other(&mut self, ui: &mut Ui, nav: Nav, offset: f32) {
        let saved = (
            self.screen,
            self.scroll,
            self.toggle_t,
            self.editing,
            self.sheet.take(),
        );
        self.screen = nav.from;
        self.scroll = nav.scroll;
        self.toggle_t = nav.toggle;
        self.editing = false;
        let press = std::mem::take(&mut self.toggle_press);
        ui.g.offset_x = offset;
        self.draw_screen(ui);
        ui.g.offset_x = 0.0;
        self.toggle_press = press;
        (
            self.screen,
            self.scroll,
            self.toggle_t,
            self.editing,
            self.sheet,
        ) = saved;
    }

    pub fn render(&mut self, r: &mut Renderer) {
        self.ensure_art(&mut r.g);
        self.width = r.g.width;
        let bg = if self.screen == Screen::Player {
            Color::hex(0x121212)
        } else {
            r.theme.grouped
        };
        r.g.begin(bg);
        let time = self.start.elapsed().as_secs_f32();
        let mut anims = std::mem::take(&mut self.anims);
        anims.dt = anims.dt.min(0.05);
        anims.begin();
        let mut ui = Ui::new(
            &mut r.g,
            &mut r.fonts,
            &r.icons,
            &r.theme,
            self.press.clone(),
            anims,
            self.transparency,
            time,
        );
        let (w, h) = (ui.w(), ui.h());
        match self.nav {
            Some(nav) => {
                let t = nav.t.value;
                let interactive = self.ptr.gesture == Some(Gesture::Back) || self.cancelling;
                let (under_x, over_x, dim) = if nav.push {
                    (-0.3 * w * t, w * (1.0 - t), 0.2 * t)
                } else {
                    (-0.3 * w * (1.0 - t), w * t, 0.2 * (1.0 - t))
                };
                let current_on_top = nav.push || interactive;
                if current_on_top {
                    self.draw_other(&mut ui, nav, under_x);
                } else {
                    ui.g.offset_x = under_x;
                    self.draw_screen(&mut ui);
                    ui.g.offset_x = 0.0;
                }
                ui.g.rect(Rect::new(0.0, 0.0, w, h), 0.0, Color::black(dim));
                ui.g.shadow(
                    Rect::new(over_x, 0.0, w, h),
                    0.0,
                    24.0,
                    0.0,
                    Color::black(0.12),
                );
                ui.g.push_clip(Rect::new(over_x, 0.0, w, h));
                if current_on_top {
                    ui.hits.clear();
                    ui.drags.clear();
                    ui.g.offset_x = over_x;
                    self.draw_screen(&mut ui);
                    ui.g.offset_x = 0.0;
                } else {
                    let hits = std::mem::take(&mut ui.hits);
                    let drags = std::mem::take(&mut ui.drags);
                    self.draw_other(&mut ui, nav, over_x);
                    ui.hits = hits;
                    ui.drags = drags;
                }
                ui.g.pop_clip();
            }
            None => self.draw_screen(&mut ui),
        }
        if let Some((msg, _)) = &self.toast {
            let st = ui.t.subheadline.weight(crate::font::Weight::Semibold);
            let tw = (ui.measure(msg, st) + 32.0).min(w - ui.t.margin * 2.0);
            let rest = ui.t.safe_top + 8.0;
            let y = -60.0 + (rest + 60.0) * self.toast_t.value;
            let rect = Rect::new((w - tw) * 0.5, y, tw, 44.0);
            let dark = self.screen == Screen::Player;
            ui.glass(rect, ui.t.toast_radius, Surface::Panel, dark);
            let ink = if dark { Color::white(1.0) } else { ui.t.label };
            ui.line(
                Rect::new(rect.x + 16.0, rect.y, rect.w - 32.0, rect.h),
                msg,
                st,
                ink,
                crate::font::Align::Center,
            );
        }
        self.hits = ui.hits;
        self.drags = ui.drags;
        self.anims = ui.anims;
        self.anims.end();
        self.dirty = std::mem::take(&mut self.dirty_after);
    }

    pub fn adapt_tone(&mut self, l: crate::gfx::Levels) {
        let want = crate::glass::tone_over(l, self.glass_dark);
        if want == self.glass_dark {
            self.glass_hold = 0.0;
        } else {
            self.glass_hold += 1.0 / 60.0;
            if self.glass_hold >= 0.35 {
                self.glass_dark = want;
                self.glass_hold = 0.0;
            } else {
                self.dirty_after = true;
            }
        }
    }
}

fn load_transparency() -> f32 {
    std::fs::read_to_string(crate::player::state_dir().join("glass"))
        .ok()
        .and_then(|s| s.trim().parse::<f32>().ok())
        .map_or(0.5, |v| v.clamp(0.0, 1.0))
}

fn save_transparency(v: f32) {
    let dir = crate::player::state_dir();
    let _ = std::fs::create_dir_all(&dir);
    let _ = std::fs::write(dir.join("glass"), v.to_string());
}

pub struct Renderer {
    pub g: Gfx,
    pub fonts: Fonts,
    pub icons: Icons,
    pub theme: Theme,
}

impl Renderer {
    pub fn new(mut g: Gfx) -> Result<Self, String> {
        let fonts = Fonts::load()?;
        let icons = Icons::load(&mut g, &fonts);
        Ok(Renderer {
            g,
            fonts,
            icons,
            theme: Theme::load(),
        })
    }
}
