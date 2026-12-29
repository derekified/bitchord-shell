pub mod audio;
pub mod library;
pub mod lyrics;

use audio::Audio;
use library::Track;
use lyrics::Lyrics;
use std::collections::HashSet;
use std::path::PathBuf;
use std::sync::mpsc::{channel, Receiver, Sender};
use std::time::{Duration, Instant};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Repeat {
    Off,
    All,
    One,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Sleep {
    Off,
    At(Instant),
    EndOfTrack,
}

enum Msg {
    Library(Vec<Track>),
    Lyrics(PathBuf, Option<String>),
}

pub struct Player {
    pub audio: Audio,
    pub tracks: Vec<Track>,
    pub queue: Vec<usize>,
    pub index: usize,
    pub source: String,
    pub shuffle: bool,
    pub repeat: Repeat,
    pub autoplay: bool,
    pub sleep: Sleep,
    pub liked: HashSet<PathBuf>,
    pub lyrics: Lyrics,
    pub lyrics_loading: bool,
    pub lyrics_offset: f64,
    pub loading: bool,
    pub error: Option<String>,
    pub revision: u64,
    tx: Sender<Msg>,
    rx: Receiver<Msg>,
    files: Vec<PathBuf>,
    last_scan: Instant,
    seed: u64,
}

pub fn state_dir() -> PathBuf {
    let base = std::env::var("XDG_STATE_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|_| {
            PathBuf::from(std::env::var("HOME").unwrap_or_else(|_| "/tmp".into()))
                .join(".local/state")
        });
    base.join("bitchord-shell")
}

impl Player {
    pub fn new(audio: Audio) -> Self {
        let (tx, rx) = channel();
        let saved: serde_json::Value = std::fs::read_to_string(state_dir().join("player.json"))
            .ok()
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default();
        let liked = saved["liked"]
            .as_array()
            .map(|a| {
                a.iter()
                    .filter_map(|v| v.as_str().map(PathBuf::from))
                    .collect()
            })
            .unwrap_or_default();
        let mut p = Player {
            audio,
            tracks: Vec::new(),
            queue: Vec::new(),
            index: 0,
            source: "Library".into(),
            shuffle: saved["shuffle"].as_bool().unwrap_or(false),
            repeat: match saved["repeat"].as_u64() {
                Some(1) => Repeat::All,
                Some(2) => Repeat::One,
                _ => Repeat::Off,
            },
            autoplay: saved["autoplay"].as_bool().unwrap_or(false),
            sleep: Sleep::Off,
            liked,
            lyrics: Lyrics::default(),
            lyrics_loading: false,
            lyrics_offset: 0.0,
            loading: false,
            error: None,
            revision: 0,
            tx,
            rx,
            files: Vec::new(),
            last_scan: Instant::now(),
            seed: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_nanos() as u64)
                .unwrap_or(1)
                | 1,
        };
        if let Some(v) = saved["volume"].as_f64() {
            p.audio.volume = (v as f32).clamp(0.0, 1.0);
        }
        p.rescan();
        p
    }

    pub fn save(&self) {
        let dir = state_dir();
        let _ = std::fs::create_dir_all(&dir);
        let liked: Vec<String> = self
            .liked
            .iter()
            .map(|p| p.to_string_lossy().into_owned())
            .collect();
        let repeat = match self.repeat {
            Repeat::Off => 0,
            Repeat::All => 1,
            Repeat::One => 2,
        };
        let v = serde_json::json!({
            "liked": liked, "shuffle": self.shuffle, "repeat": repeat,
            "autoplay": self.autoplay, "volume": self.audio.volume,
        });
        let _ = std::fs::write(dir.join("player.json"), v.to_string());
    }

    pub fn rescan(&mut self) {
        if self.loading {
            return;
        }
        self.loading = true;
        self.files = library::audio_files();
        let tx = self.tx.clone();
        std::thread::spawn(move || {
            let _ = tx.send(Msg::Library(library::scan()));
        });
    }

    pub fn current(&self) -> Option<&Track> {
        self.queue.get(self.index).and_then(|i| self.tracks.get(*i))
    }

    pub fn position(&self) -> f64 {
        let d = self.current().map_or(0.0, |t| t.duration);
        let p = self.audio.position();
        if d > 0.0 {
            p.min(d)
        } else {
            p
        }
    }

    pub fn lyric_index(&self) -> Option<usize> {
        self.lyrics.current(self.position() - self.lyrics_offset)
    }

    pub fn tick(&mut self) -> bool {
        let mut changed = false;
        while let Ok(m) = self.rx.try_recv() {
            changed = true;
            match m {
                Msg::Library(tracks) => self.set_library(tracks),
                Msg::Lyrics(path, text) => {
                    if self.current().is_some_and(|t| t.path == path) {
                        self.lyrics_loading = false;
                        self.lyrics = text.map(|t| Lyrics::parse(&t)).unwrap_or_default();
                    }
                }
            }
        }
        if self.last_scan.elapsed() > Duration::from_secs(5) {
            self.last_scan = Instant::now();
            if !self.loading && library::audio_files() != self.files {
                self.rescan();
            }
        }
        self.audio.pump();
        if let Some(e) = self.audio.take_error() {
            self.error = Some(e);
            changed = true;
        }
        if let Sleep::At(t) = self.sleep {
            let left = t.saturating_duration_since(Instant::now()).as_secs_f32();
            self.audio.gain = (left / 10.0).min(1.0);
            if left <= 0.0 {
                self.sleep = Sleep::Off;
                self.audio.gain = 1.0;
                self.audio.set_playing(false);
                changed = true;
            }
        }
        if self.audio.playing && self.audio.finished() {
            self.on_end();
            changed = true;
        }
        changed
    }

    fn set_library(&mut self, tracks: Vec<Track>) {
        self.loading = false;
        let old_queue: Vec<PathBuf> = self
            .queue
            .iter()
            .filter_map(|i| self.tracks.get(*i))
            .map(|t| t.path.clone())
            .collect();
        let current = self.current().map(|t| t.path.clone());
        let old: HashSet<PathBuf> = self.tracks.iter().map(|t| t.path.clone()).collect();
        self.tracks = tracks;
        self.revision += 1;
        let find = |tracks: &[Track], p: &PathBuf| tracks.iter().position(|t| &t.path == p);
        match current.and_then(|c| find(&self.tracks, &c)) {
            Some(cur) => {
                let mut q: Vec<usize> = old_queue
                    .iter()
                    .filter_map(|p| find(&self.tracks, p))
                    .collect();
                for (i, t) in self.tracks.iter().enumerate() {
                    if !old.contains(&t.path) {
                        q.push(i);
                    }
                }
                self.index = q.iter().position(|i| *i == cur).unwrap_or(0);
                self.queue = q;
            }
            None => {
                self.audio.stop();
                self.queue = (0..self.tracks.len()).collect();
                self.index = 0;
                self.source = "Library".into();
                if self.shuffle {
                    self.shuffle_from(0);
                }
                if !self.queue.is_empty() {
                    self.load_current(false);
                }
            }
        }
    }

    fn rand(&mut self) -> usize {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 7;
        self.seed ^= self.seed << 17;
        self.seed as usize
    }

    fn shuffle_from(&mut self, start: usize) {
        for i in (start + 1..self.queue.len()).rev() {
            let j = start + self.rand() % (i - start + 1);
            self.queue.swap(i, j);
        }
    }

    fn load_current(&mut self, play: bool) {
        let Some(t) = self.current().cloned() else {
            return;
        };
        self.error = None;
        self.lyrics_offset = 0.0;
        self.audio.load(t.path.clone());
        self.audio.set_playing(play);
        self.lyrics = Lyrics::default();
        self.lyrics_loading = false;
        match &t.lyrics {
            Some(l) => self.lyrics = Lyrics::parse(l),
            None => {
                self.lyrics_loading = true;
                let tx = self.tx.clone();
                std::thread::spawn(move || {
                    let l = lyrics::fetch(&t.title, &t.artist, t.duration);
                    let _ = tx.send(Msg::Lyrics(t.path, l));
                });
            }
        }
    }

    pub fn play_list(&mut self, list: Vec<usize>, start: usize, source: &str) {
        if list.is_empty() {
            return;
        }
        self.queue = list;
        self.index = start.min(self.queue.len() - 1);
        self.source = source.to_string();
        if self.shuffle {
            self.queue.swap(0, self.index);
            self.index = 0;
            self.shuffle_from(1);
        }
        self.load_current(true);
    }

    pub fn toggle(&mut self) {
        if self.current().is_none() {
            return;
        }
        if !self.audio.playing && self.audio.finished() {
            self.load_current(true);
            return;
        }
        self.audio.set_playing(!self.audio.playing);
    }

    fn on_end(&mut self) {
        if self.sleep == Sleep::EndOfTrack {
            self.sleep = Sleep::Off;
            self.audio.set_playing(false);
            return;
        }
        if self.repeat == Repeat::One && self.error.is_none() {
            self.audio.seek(0.0);
            return;
        }
        if !self.advance() {
            self.audio.set_playing(false);
        }
    }

    fn advance(&mut self) -> bool {
        if self.index + 1 < self.queue.len() {
            self.index += 1;
        } else if self.repeat != Repeat::Off && !self.queue.is_empty() {
            self.index = 0;
        } else if self.autoplay && !self.tracks.is_empty() {
            let cur = self.queue.get(self.index).copied();
            let mut more: Vec<usize> = (0..self.tracks.len()).filter(|i| Some(*i) != cur).collect();
            if more.is_empty() {
                more = (0..self.tracks.len()).collect();
            }
            let start = self.queue.len();
            self.queue.extend(more);
            self.shuffle_from(start);
            self.index = start;
        } else {
            return false;
        }
        self.load_current(true);
        true
    }

    pub fn next(&mut self) {
        if self.current().is_some() {
            self.advance();
        }
    }

    pub fn previous(&mut self) {
        if self.current().is_none() {
            return;
        }
        if self.position() > 3.0 || self.index == 0 {
            self.audio.seek(0.0);
        } else {
            self.index -= 1;
            self.load_current(self.audio.playing);
        }
    }

    pub fn jump(&mut self, i: usize) {
        if i < self.queue.len() {
            self.index = i;
            self.load_current(true);
        }
    }

    pub fn seek(&mut self, t: f64) {
        if let Some(d) = self.current().map(|t| t.duration) {
            self.audio.seek(t.clamp(0.0, (d - 0.25).max(0.0)));
        }
    }

    pub fn toggle_shuffle(&mut self) {
        self.shuffle = !self.shuffle;
        if self.shuffle {
            self.shuffle_from(self.index + 1);
        } else if self.index + 1 < self.queue.len() {
            self.queue[self.index + 1..].sort();
        }
        self.save();
    }

    pub fn cycle_repeat(&mut self) {
        self.repeat = match self.repeat {
            Repeat::Off => Repeat::All,
            Repeat::All => Repeat::One,
            Repeat::One => Repeat::Off,
        };
        self.save();
    }

    pub fn toggle_like(&mut self) {
        if let Some(p) = self.current().map(|t| t.path.clone()) {
            if !self.liked.remove(&p) {
                self.liked.insert(p);
            }
            self.save();
        }
    }

    pub fn is_liked(&self) -> bool {
        self.current().is_some_and(|t| self.liked.contains(&t.path))
    }

    pub fn play_next(&mut self, track: usize) {
        if self.queue.is_empty() {
            self.play_list(vec![track], 0, "Queue");
        } else {
            self.queue.insert(self.index + 1, track);
        }
    }

    pub fn remove(&mut self, i: usize) {
        if i > self.index && i < self.queue.len() {
            self.queue.remove(i);
        }
    }

    pub fn clear_upcoming(&mut self) {
        self.queue.truncate(self.index + 1);
    }

    pub fn move_item(&mut self, from: usize, to: usize) {
        if from > self.index && to > self.index && from < self.queue.len() && to < self.queue.len()
        {
            let v = self.queue.remove(from);
            self.queue.insert(to, v);
        }
    }
}
