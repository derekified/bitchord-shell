use crate::layout::{H, W};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SwipeDir {
    Up,
    Down,
    Left,
    Right,
}

#[derive(Clone, Debug)]
pub struct TouchTracker {
    pub active: bool,
    pub start_x: f32,
    pub start_y: f32,
    pub x: f32,
    pub y: f32,
    pub pointer_id: i32,
}

impl Default for TouchTracker {
    fn default() -> Self {
        Self {
            active: false,
            start_x: 0.0,
            start_y: 0.0,
            x: 0.0,
            y: 0.0,
            pointer_id: -1,
        }
    }
}

impl TouchTracker {
    pub fn begin(&mut self, id: i32, x: f32, y: f32) {
        self.active = true;
        self.pointer_id = id;
        self.start_x = x;
        self.start_y = y;
        self.x = x;
        self.y = y;
    }

    pub fn move_to(&mut self, x: f32, y: f32) {
        self.x = x;
        self.y = y;
    }

    pub fn end(&mut self) -> Option<SwipeDir> {
        if !self.active {
            return None;
        }
        self.active = false;
        let dx = self.x - self.start_x;
        let dy = self.y - self.start_y;
        let dist = (dx * dx + dy * dy).sqrt();
        if dist < 40.0 {
            return None;
        }
        if dy.abs() > dx.abs() {
            if dy < 0.0 {
                Some(SwipeDir::Up)
            } else {
                Some(SwipeDir::Down)
            }
        } else if dx < 0.0 {
            Some(SwipeDir::Left)
        } else {
            Some(SwipeDir::Right)
        }
    }

    pub fn in_top_right_hotzone(&self) -> bool {
        self.start_x > W * 0.65 && self.start_y < 80.0
    }

    pub fn in_top_hotzone(&self) -> bool {
        self.start_y < 72.0
    }

    pub fn near_home_indicator(&self) -> bool {
        self.start_y > H - 120.0
    }
}
