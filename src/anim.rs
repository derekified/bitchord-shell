use serde_json::Value;
use std::collections::HashMap;
use std::sync::OnceLock;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Curve(pub [f32; 4]);

impl Curve {
    fn parse(s: &str) -> Curve {
        let Some(inner) = s.strip_prefix("cubic-bezier(") else {
            return Curve([0.0, 0.0, 1.0, 1.0]);
        };
        let v: Vec<f32> = inner
            .trim_end_matches(')')
            .split(',')
            .map(|x| x.trim().parse().expect("easing token"))
            .collect();
        Curve([v[0], v[1], v[2], v[3]])
    }

    pub fn at(&self, t: f32) -> f32 {
        let t = t.clamp(0.0, 1.0);
        let [x1, y1, x2, y2] = self.0;
        let bez = |a: f32, b: f32, u: f32| {
            let v = 1.0 - u;
            3.0 * v * v * u * a + 3.0 * v * u * u * b + u * u * u
        };
        let (mut lo, mut hi) = (0.0f32, 1.0f32);
        for _ in 0..20 {
            let mid = (lo + hi) * 0.5;
            if bez(x1, x2, mid) < t {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        bez(y1, y2, (lo + hi) * 0.5)
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Timing {
    pub duration: f32,
    pub curve: Curve,
}

#[derive(Clone, Copy, Debug)]
pub struct SpringSpec {
    pub omega: f32,
    pub zeta: f32,
}

pub const PRESS: SpringSpec = SpringSpec {
    omega: 16.0,
    zeta: 0.6,
};
pub const KNOB: SpringSpec = SpringSpec {
    omega: 15.0,
    zeta: 0.7,
};
pub const DRAG: SpringSpec = SpringSpec {
    omega: 40.0,
    zeta: 1.0,
};
pub const LIGHT_RISE: SpringSpec = SpringSpec {
    omega: std::f32::consts::TAU / 0.24,
    zeta: 0.8,
};
pub const LIGHT_FADE: SpringSpec = SpringSpec {
    omega: std::f32::consts::TAU / 0.42,
    zeta: 1.0,
};

pub struct Motion {
    pub micro: Timing,
    pub fast: Timing,
    pub normal: Timing,
    pub fade_out: Timing,
    pub page: Timing,
    pub sheet_in: Timing,
    pub sheet_out: Timing,
    pub keyboard_in: Timing,
    pub keyboard_out: Timing,
    pub toast_in: Timing,
    pub toast_out: Timing,
    pub scale_in: Timing,
    pub snappy: SpringSpec,
    pub bouncy: SpringSpec,
    pub gentle: SpringSpec,
}

pub fn motion() -> &'static Motion {
    static M: OnceLock<Motion> = OnceLock::new();
    M.get_or_init(|| {
        let a: Value = serde_json::from_str(include_str!("../assets/animations.json"))
            .expect("animation tokens");
        let num = |v: &Value| v.as_f64().expect("animation token") as f32;
        let curve = |path: &str| {
            let mut v = &a["easing"];
            for k in path.split('.') {
                v = &v[k];
            }
            Curve::parse(v.as_str().expect("easing token"))
        };
        let t = |d: f32, c: &str| Timing {
            duration: d,
            curve: curve(c),
        };
        let d = &a["duration"];
        let sem = &d["semantic"];
        let tr = &a["transitions"];
        let from = |v: &Value| t(num(&v["duration"]), v["easing"].as_str().unwrap());
        let spring = |n: &str| {
            let p = &a["spring"]["presets"][n];
            SpringSpec {
                omega: std::f32::consts::TAU / num(&p["response"]),
                zeta: num(&p["dampingRatio"]),
            }
        };
        Motion {
            micro: t(num(&d["micro"]), "easeOut"),
            fast: t(num(&d["fast"]), "appleDefault"),
            normal: t(num(&d["normal"]), "appleDefault"),
            fade_out: from(&tr["fade"]["out"]),
            page: from(&tr["push"]["enter"]),
            sheet_in: from(&tr["modal"]["present"]),
            sheet_out: from(&tr["modal"]["dismiss"]),
            keyboard_in: t(num(&sem["keyboardSlide"]), "spring.gentle"),
            keyboard_out: t(num(&sem["keyboardSlide"]), "easeIn"),
            toast_in: t(num(&sem["notificationSlide"]), "spring.bouncy"),
            toast_out: t(num(&sem["notificationSlide"]), "appleEaseIn"),
            scale_in: from(&tr["scale"]["in"]),
            snappy: spring("snappy"),
            bouncy: spring("bouncy"),
            gentle: spring("gentle"),
        }
    })
}

#[derive(Clone, Copy, Debug)]
pub struct Tween {
    pub value: f32,
    from: f32,
    to: f32,
    elapsed: f32,
    timing: Timing,
}

impl Tween {
    pub fn new(v: f32) -> Self {
        Tween {
            value: v,
            from: v,
            to: v,
            elapsed: 0.0,
            timing: motion().fast,
        }
    }

    pub fn set(&mut self, v: f32) {
        *self = Tween::new(v);
    }

    pub fn go(&mut self, to: f32, timing: Timing) {
        if to == self.to {
            return;
        }
        self.from = self.value;
        self.to = to;
        self.elapsed = 0.0;
        self.timing = timing;
    }

    pub fn step(&mut self, dt: f32) -> bool {
        if self.value == self.to {
            return false;
        }
        self.elapsed += dt;
        let p = self.elapsed / self.timing.duration.max(1e-3);
        self.value = if p >= 1.0 {
            self.to
        } else {
            self.from + (self.to - self.from) * self.timing.curve.at(p)
        };
        true
    }

    pub fn track(&mut self, to: f32, timing: Timing, dt: f32) -> bool {
        self.go(to, timing);
        self.step(dt)
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Spring {
    pub x: f32,
    pub v: f32,
}

impl Spring {
    pub fn new(x: f32) -> Self {
        Spring { x, v: 0.0 }
    }

    pub fn step(&mut self, target: f32, spec: SpringSpec, dt: f32) -> bool {
        let SpringSpec { omega, zeta } = spec;
        let d = self.x - target;
        if d == 0.0 && self.v == 0.0 {
            return false;
        }
        if zeta > 0.9995 {
            let b = self.v + omega * d;
            let e = (-omega * dt).exp();
            self.x = target + (d + b * dt) * e;
            self.v = (self.v - omega * b * dt) * e;
        } else {
            let wd = omega * (1.0 - zeta * zeta).sqrt();
            let b = (self.v + zeta * omega * d) / wd;
            let e = (-zeta * omega * dt).exp();
            let (sin, cos) = (wd * dt).sin_cos();
            let x = (d * cos + b * sin) * e;
            self.x = target + x;
            self.v = e * wd * (b * cos - d * sin) - zeta * omega * x;
        }
        let tol = 5e-4 * target.abs().max(1.0);
        if (self.x - target).abs() < tol && self.v.abs() < 0.005 * target.abs().max(1.0) {
            self.x = target;
            self.v = 0.0;
        }
        true
    }
}

#[derive(Default)]
pub struct Anims {
    map: HashMap<u64, (Tween, u64)>,
    frame: u64,
    pub dt: f32,
    pub moving: bool,
}

pub fn key(parts: impl std::hash::Hash) -> u64 {
    use std::hash::Hasher;
    let mut h = std::collections::hash_map::DefaultHasher::new();
    parts.hash(&mut h);
    h.finish()
}

impl Anims {
    pub fn begin(&mut self) {
        self.frame += 1;
        self.moving = false;
        let f = self.frame;
        self.map.retain(|_, (_, seen)| *seen + 1 >= f);
    }

    pub fn end(&mut self) {
        self.dt = 0.0;
    }

    pub fn get(&mut self, k: u64, target: f32, timing: Timing) -> f32 {
        self.get_from(k, target, target, timing)
    }

    pub fn get_from(&mut self, k: u64, start: f32, target: f32, timing: Timing) -> f32 {
        let dt = self.dt;
        let e = self.map.entry(k).or_insert((Tween::new(start), 0));
        if e.1 != self.frame {
            self.moving |= e.0.track(target, timing, dt);
        }
        e.1 = self.frame;
        e.0.value
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tweens_and_springs_settle() {
        let m = motion();
        assert!((m.page.curve.at(0.0)).abs() < 1e-3);
        assert!((m.page.curve.at(1.0) - 1.0).abs() < 1e-3);
        let mut t = Tween::new(0.0);
        t.go(1.0, m.sheet_in);
        for _ in 0..60 {
            t.step(1.0 / 60.0);
        }
        assert_eq!(t.value, 1.0);
        let mut s = Spring::new(0.0);
        for _ in 0..240 {
            s.step(1.0, m.bouncy, 1.0 / 60.0);
        }
        assert_eq!(s.x, 1.0);
    }
}
