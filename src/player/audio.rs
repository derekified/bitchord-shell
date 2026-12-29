use super::library;
use sdl2::audio::{AudioQueue, AudioSpecDesired};
use std::collections::VecDeque;
use std::path::PathBuf;
use std::sync::mpsc::{channel, Receiver, Sender, TryRecvError};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use symphonia::core::audio::SampleBuffer;
use symphonia::core::codecs::{DecoderOptions, CODEC_TYPE_NULL};
use symphonia::core::errors::Error;
use symphonia::core::formats::{SeekMode, SeekTo};
use symphonia::core::units::Time;

pub const RATE: u32 = 48_000;

enum Cmd {
    Load(PathBuf, u64),
    Seek(f64, u64),
    Stop,
}

#[derive(Default)]
struct Shared {
    generation: u64,
    samples: VecDeque<f32>,
    eof: bool,
    error: Option<String>,
    base: f64,
}

pub struct Audio {
    tx: Sender<Cmd>,
    shared: Arc<Mutex<Shared>>,
    subsystem: Option<sdl2::AudioSubsystem>,
    queue: Option<AudioQueue<f32>>,
    device: Option<String>,
    generation: u64,
    consumed: u64,
    pub playing: bool,
    pub volume: f32,
    pub gain: f32,
    last: Instant,
    carry: f64,
}

impl Audio {
    pub fn new(subsystem: Option<sdl2::AudioSubsystem>) -> Self {
        let (tx, rx) = channel();
        let shared = Arc::new(Mutex::new(Shared::default()));
        let s = shared.clone();
        std::thread::spawn(move || decoder(rx, s));
        let mut a = Audio {
            tx,
            shared,
            subsystem,
            queue: None,
            device: None,
            generation: 0,
            consumed: 0,
            playing: false,
            volume: 0.8,
            gain: 1.0,
            last: Instant::now(),
            carry: 0.0,
        };
        a.open_device(None);
        a
    }

    pub fn devices(&self) -> Vec<String> {
        let Some(s) = &self.subsystem else {
            return Vec::new();
        };
        (0..s.num_audio_playback_devices().unwrap_or(0))
            .filter_map(|i| s.audio_playback_device_name(i).ok())
            .collect()
    }

    pub fn device(&self) -> Option<&str> {
        self.device.as_deref()
    }

    pub fn open_device(&mut self, name: Option<String>) {
        self.rewind_queued();
        self.queue = None;
        let Some(s) = &self.subsystem else { return };
        let spec = AudioSpecDesired {
            freq: Some(RATE as i32),
            channels: Some(2),
            samples: Some(1024),
        };
        match s.open_queue::<f32, _>(name.as_deref(), &spec) {
            Ok(q) => {
                if self.playing {
                    q.resume();
                }
                self.queue = Some(q);
                self.device = name;
            }
            Err(e) => crate::log::warn(format!("audio output unavailable: {e}")),
        }
    }

    fn rewind_queued(&mut self) {
        let pos = self.position();
        if self.queue.as_ref().is_some_and(|q| q.size() > 0) {
            self.seek(pos);
        }
    }

    fn reset(&mut self) -> u64 {
        self.generation += 1;
        self.consumed = 0;
        if let Some(q) = &self.queue {
            q.clear();
        }
        let mut s = self.shared.lock().unwrap();
        s.generation = self.generation;
        s.samples.clear();
        s.eof = false;
        s.error = None;
        self.generation
    }

    pub fn load(&mut self, path: PathBuf) {
        let g = self.reset();
        self.shared.lock().unwrap().base = 0.0;
        let _ = self.tx.send(Cmd::Load(path, g));
    }

    pub fn stop(&mut self) {
        self.reset();
        self.shared.lock().unwrap().base = 0.0;
        let _ = self.tx.send(Cmd::Stop);
        self.set_playing(false);
    }

    pub fn seek(&mut self, t: f64) {
        let g = self.reset();
        self.shared.lock().unwrap().base = t;
        let _ = self.tx.send(Cmd::Seek(t, g));
    }

    pub fn set_playing(&mut self, on: bool) {
        self.playing = on;
        self.last = Instant::now();
        if let Some(q) = &self.queue {
            if on {
                q.resume();
            } else {
                q.pause();
            }
        }
    }

    pub fn position(&self) -> f64 {
        let base = self.shared.lock().unwrap().base;
        let queued = self
            .queue
            .as_ref()
            .map(|q| q.size() as u64 / 8)
            .unwrap_or(0);
        base + self.consumed.saturating_sub(queued) as f64 / RATE as f64
    }

    pub fn finished(&self) -> bool {
        let s = self.shared.lock().unwrap();
        s.eof && s.samples.is_empty() && self.queue.as_ref().is_none_or(|q| q.size() == 0)
    }

    pub fn take_error(&self) -> Option<String> {
        self.shared.lock().unwrap().error.take()
    }

    pub fn pump(&mut self) {
        let now = Instant::now();
        let dt = (now - self.last).as_secs_f64();
        self.last = now;
        if !self.playing {
            return;
        }
        let mut s = self.shared.lock().unwrap();
        match &self.queue {
            Some(q) => {
                let target = (RATE as usize / 5) * 2;
                let queued = q.size() as usize / 4;
                let n = target.saturating_sub(queued).min(s.samples.len()) & !1;
                if n == 0 {
                    return;
                }
                let vol = self.volume * self.volume * self.gain;
                let buf: Vec<f32> = s.samples.drain(..n).map(|v| v * vol).collect();
                let _ = q.queue_audio(&buf);
                self.consumed += (n / 2) as u64;
            }
            None => {
                self.carry += dt * RATE as f64;
                let frames = (self.carry as usize).min(s.samples.len() / 2);
                self.carry -= frames as f64;
                s.samples.drain(..frames * 2);
                self.consumed += frames as u64;
            }
        }
    }
}

struct Source {
    format: Box<dyn symphonia::core::formats::FormatReader>,
    decoder: Box<dyn symphonia::core::codecs::Decoder>,
    id: u32,
    tb: Option<symphonia::core::units::TimeBase>,
    phase: f64,
    prev: [f32; 2],
    skip: u64,
}

fn source(path: &std::path::Path) -> Result<Source, String> {
    let (format, _) = library::open(path)?;
    let track = format
        .tracks()
        .iter()
        .find(|t| t.codec_params.codec != CODEC_TYPE_NULL)
        .ok_or("no audio track")?;
    let decoder = symphonia::default::get_codecs()
        .make(&track.codec_params, &DecoderOptions::default())
        .map_err(|e| e.to_string())?;
    let (id, tb) = (track.id, track.codec_params.time_base);
    Ok(Source {
        format,
        decoder,
        id,
        tb,
        phase: 0.0,
        prev: [0.0; 2],
        skip: 0,
    })
}

impl Source {
    fn next(&mut self, out: &mut Vec<f32>) -> bool {
        loop {
            let packet = match self.format.next_packet() {
                Ok(p) => p,
                Err(_) => return false,
            };
            if packet.track_id() != self.id {
                continue;
            }
            let decoded = match self.decoder.decode(&packet) {
                Ok(d) => d,
                Err(Error::DecodeError(_)) => continue,
                Err(_) => return false,
            };
            let spec = *decoded.spec();
            let frames = decoded.frames();
            if frames == 0 {
                continue;
            }
            let mut buf = SampleBuffer::<f32>::new(decoded.capacity() as u64, spec);
            buf.copy_interleaved_ref(decoded);
            let ch = spec.channels.count().max(1);
            let data = buf.samples();
            let step = spec.rate as f64 / RATE as f64;
            let frame = |i: usize| -> [f32; 2] {
                let l = data[i * ch];
                let r = if ch > 1 { data[i * ch + 1] } else { l };
                [l, r]
            };
            while self.phase < frames as f64 {
                let i = self.phase.floor() as isize;
                let t = (self.phase - i as f64) as f32;
                let a = if i < 0 { self.prev } else { frame(i as usize) };
                let b = frame(((i + 1).max(0) as usize).min(frames - 1));
                if self.skip > 0 {
                    self.skip -= 1;
                } else {
                    out.push(a[0] + (b[0] - a[0]) * t);
                    out.push(a[1] + (b[1] - a[1]) * t);
                }
                self.phase += step;
            }
            self.phase -= frames as f64;
            self.prev = frame(frames - 1);
            return true;
        }
    }
}

fn decoder(rx: Receiver<Cmd>, shared: Arc<Mutex<Shared>>) {
    let mut src: Option<Source> = None;
    let mut generation = 0;
    let mut done = true;
    let mut buf = Vec::new();
    loop {
        let full = shared.lock().unwrap().samples.len() > RATE as usize * 2;
        let cmd = if done || full {
            match rx.recv_timeout(Duration::from_millis(20)) {
                Ok(c) => Some(c),
                Err(std::sync::mpsc::RecvTimeoutError::Timeout) => continue,
                Err(_) => return,
            }
        } else {
            match rx.try_recv() {
                Ok(c) => Some(c),
                Err(TryRecvError::Empty) => None,
                Err(TryRecvError::Disconnected) => return,
            }
        };
        if let Some(c) = cmd {
            match c {
                Cmd::Load(path, g) => {
                    generation = g;
                    match source(&path) {
                        Ok(s) => {
                            src = Some(s);
                            done = false;
                        }
                        Err(e) => {
                            src = None;
                            done = true;
                            let mut s = shared.lock().unwrap();
                            if s.generation == g {
                                s.error = Some(e);
                                s.eof = true;
                            }
                        }
                    }
                }
                Cmd::Seek(t, g) => {
                    generation = g;
                    if let Some(s) = src.as_mut() {
                        let time = Time::new(t.max(0.0) as u64, t.max(0.0).fract());
                        if let Ok(r) = s.format.seek(
                            SeekMode::Accurate,
                            SeekTo::Time {
                                time,
                                track_id: Some(s.id),
                            },
                        ) {
                            s.decoder.reset();
                            s.phase = 0.0;
                            s.skip = s.tb.map_or(0, |tb| {
                                let d = tb.calc_time(r.required_ts.saturating_sub(r.actual_ts));
                                ((d.seconds as f64 + d.frac) * RATE as f64) as u64
                            });
                        }
                        done = false;
                    } else {
                        shared.lock().unwrap().eof = true;
                    }
                }
                Cmd::Stop => {
                    src = None;
                    done = true;
                }
            }
            continue;
        }
        let Some(s) = src.as_mut() else {
            done = true;
            continue;
        };
        buf.clear();
        let more = s.next(&mut buf);
        let mut sh = shared.lock().unwrap();
        if sh.generation == generation {
            sh.samples.extend(buf.iter().copied());
            if !more {
                sh.eof = true;
            }
        }
        if !more {
            done = true;
        }
    }
}
