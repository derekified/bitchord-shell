use crate::font::Fonts;
use crate::gfx::{Gfx, TexId};
use crate::iconset::Icons;
use crate::player::{Player, Sleep};
use crate::system::{BluetoothState, Cmd, Status, System, Update, WifiState};
use crate::theme::{Color, Rect, Theme};
use crate::ui::{ease, now_playing, settings, Action, Drag, Hit, Key, Panel, Screen, Scroll, Ui};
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
}

impl Default for Form {
    fn default() -> Self {
        Form {
            fields: Default::default(),
            focus: 0,
            shift: false,
            symbols: false,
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
}

pub struct Art {
    pub cover: TexId,
    pub blur: TexId,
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
    pub art_scale: f32,
    pub sheet: Option<Sheet>,
    pub sheet_t: f32,
    pub form: Form,
    pub wifi: WifiState,
    pub bt: BluetoothState,
    pub status: Status,
    pub busy: Option<String>,
    pub scanning: bool,
    pub editing: bool,
    pub toast: Option<(String, Instant)>,
    pub scroll: Scroll,
    pub panel_scroll: Scroll,
    pub sheet_scroll: Scroll,
    pub lyrics_follow: bool,
    pub lyrics_y: f32,
    pub lyrics_moving: bool,
    pub scrub: Option<f32>,
    pub dragging_volume: bool,
    pub reorder: Option<(usize, f32)>,
    pub toggle_t: f32,
    pub art: HashMap<PathBuf, Option<Art>>,
    pub thumbs: HashMap<PathBuf, Option<TexId>>,
    pub art_revision: u64,
    pub clock: String,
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
            art_scale: 0.88,
            sheet: None,
            sheet_t: 0.0,
            form: Form::default(),
            wifi: WifiState::default(),
            bt: BluetoothState::default(),
            status: Status::default(),
            busy: None,
            scanning: false,
            editing: false,
            toast: None,
            scroll: Scroll::default(),
            panel_scroll: Scroll::default(),
            sheet_scroll: Scroll::default(),
            lyrics_follow: true,
            lyrics_y: 0.0,
            lyrics_moving: false,
            scrub: None,
            dragging_volume: false,
            reorder: None,
            toggle_t: 0.0,
            art: HashMap::new(),
            thumbs: HashMap::new(),
            art_revision: 0,
            clock: String::new(),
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
        self.enter(s);
    }

    fn enter(&mut self, s: Screen) {
        self.screen = s;
        self.sheet = None;
        self.editing = false;
        self.scroll = Scroll::default();
        self.toggle_t = if self.toggle_on() { 1.0 } else { 0.0 };
        self.watch();
    }

    fn back(&mut self) {
        if self.sheet.is_some() {
            self.close_sheet();
        } else if let Some(s) = self.stack.pop() {
            self.enter(s);
        } else if self.panel != Panel::Art {
            self.set_panel(Panel::Art);
        }
    }

    fn toggle_on(&self) -> bool {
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
        }
    }

    fn open(&mut self, s: Sheet) {
        if self.sheet.is_none() {
            self.sheet_t = 0.0;
        }
        self.sheet = Some(s);
        self.sheet_scroll = Scroll::default();
        self.watch();
    }

    fn close_sheet(&mut self) {
        self.sheet = None;
        self.watch();
    }

    pub fn notify(&mut self, msg: impl Into<String>) {
        self.toast = Some((msg.into(), Instant::now()));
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
        if matches!(self.sheet, Some(Sheet::Join { .. })) {
            let f = &mut self.form;
            f.fields[f.focus].push_str(s);
            self.dirty = true;
        }
    }

    pub fn keyboard(&mut self, k: sdl2::keyboard::Keycode) -> bool {
        use sdl2::keyboard::Keycode as K;
        self.dirty = true;
        if matches!(self.sheet, Some(Sheet::Join { .. })) {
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
        self.ptr = Pointer {
            down: true,
            start: (x, y),
            last: (x, y),
            moved: false,
            action,
            drag,
            vel: 0.0,
            at: Some(Instant::now()),
        };
        if let Some((r, d)) = drag {
            self.apply_drag(r, d, x, y);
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
        }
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
            let delta = self.ptr.last.1 - y;
            let now = Instant::now();
            let dt = self
                .ptr
                .at
                .map_or(0.016, |t| (now - t).as_secs_f32())
                .max(0.004);
            self.ptr.vel = self.ptr.vel * 0.6 + (delta / dt) * 0.4;
            self.ptr.at = Some(now);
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
        self.ptr.last = (x, y);
    }

    pub fn pointer_up(&mut self, x: f32, y: f32, height: f32) {
        if !self.ptr.down {
            return;
        }
        self.dirty = true;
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
        if p.start.1 < self.status_h + 10.0 && dy > 60.0 && self.screen == Screen::Player {
            self.go(Screen::Settings);
        } else if p.start.1 > height - 30.0 && dy < -60.0 {
            self.stack.clear();
            self.enter(Screen::Player);
        } else if self.screen != Screen::Player
            && self.sheet.is_none()
            && p.start.0 < 24.0
            && dx > 80.0
        {
            self.back();
        } else if self.screen == Screen::Player
            && self.sheet.is_none()
            && self.panel == Panel::Art
            && dx.abs() > 70.0
            && dx.abs() > dy.abs() * 1.5
        {
            self.act(if dx < 0.0 {
                Action::Next
            } else {
                Action::Previous
            });
        } else if self.sheet.is_some()
            && self.sheet_scroll.y <= 0.0
            && dy > 120.0
            && !matches!(self.sheet, Some(Sheet::Join { .. }))
        {
            self.close_sheet();
        } else {
            self.active_scroll().vel = p.vel.clamp(-4000.0, 4000.0);
        }
    }

    pub fn update(&mut self, dt: f32) -> bool {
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
        if self
            .toast
            .as_ref()
            .is_some_and(|(_, t)| t.elapsed() > Duration::from_millis(2600))
        {
            self.toast = None;
            self.dirty = true;
        }
        let pt = if self.panel == Panel::Art { 0.0 } else { 1.0 };
        anim |= ease(&mut self.panel_t, pt, dt, 14.0);
        if self.panel_t == 0.0 {
            self.shown_panel = Panel::Art;
        }
        let at = if self.player.audio.playing { 1.0 } else { 0.88 };
        anim |= ease(&mut self.art_scale, at, dt, 10.0);
        if self.sheet.is_some() {
            anim |= ease(&mut self.sheet_t, 1.0, dt, 18.0);
        }
        let tt = if self.toggle_on() { 1.0 } else { 0.0 };
        anim |= ease(&mut self.toggle_t, tt, dt, 20.0);
        if !self.ptr.down {
            anim |= self.active_scroll().step(dt);
        }
        if self.panel == Panel::Lyrics && !self.lyrics_follow {
            self.lyrics_y = self.panel_scroll.y;
        }
        anim || self.busy.is_some()
            || self.scanning
            || (self.screen == Screen::Bluetooth && self.bt.discovering)
    }

    pub fn needs_frame(&self) -> bool {
        self.dirty
            || self.lyrics_moving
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
                let small = cover.resize_exact(128, 128, image::imageops::FilterType::Triangle);
                let blur = image::imageops::blur(&small.to_rgba8(), 14.0);
                Art {
                    cover: g.upload(&cover.to_rgba8()),
                    blur: g.upload(&blur),
                }
            });
        let path = t.path.clone();
        self.art.insert(path, art);
    }

    pub fn render(&mut self, r: &mut Renderer) {
        self.ensure_art(&mut r.g);
        self.lyrics_moving = false;
        let bg = if self.screen == Screen::Player {
            Color::hex(0x121212)
        } else {
            r.theme.grouped
        };
        r.g.begin(bg);
        let pressed = self.ptr.action.clone();
        let time = self.start.elapsed().as_secs_f32();
        let mut ui = Ui::new(&mut r.g, &mut r.fonts, &r.icons, &r.theme, pressed, time);
        match self.screen {
            Screen::Player => now_playing::draw(&mut ui, self),
            _ => settings::draw(&mut ui, self),
        }
        if let Some((msg, _)) = &self.toast {
            let st = ui.t.subheadline.weight(crate::font::Weight::Medium);
            let w = (ui.measure(msg, st) + 36.0).min(ui.w() - 32.0);
            let rect = Rect::new((ui.w() - w) * 0.5, ui.t.status_h + 8.0, w, 40.0);
            ui.g.invalidate_backdrop();
            let dark = self.screen == Screen::Player;
            ui.glass(rect, 20.0, dark);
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
        self.dirty = false;
    }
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
