use crate::gesture::{SwipeDir, TouchTracker};
use crate::layout::{GRID_COLS, GRID_ROWS, H, ICON_SIZE, PAGES, W};
use crate::render::renderer::GlassAppearance;
use crate::render::Renderer;
use crate::shell::{
    draw_control_center, draw_dock, draw_home, draw_lock, draw_status_bar, draw_stub_app, icon_at,
};
use crate::spring::Spring;
use chrono::Local;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ShellMode {
    Lock,
    Home,
    StubApp,
}

pub struct App {
    pub mode: ShellMode,
    pub locked: bool,
    pub page: usize,
    pub page_spring: Spring,
    pub cc_spring: Spring,
    pub glass_alpha: f32,
    pub glass_slider: f32,
    pub slider_drag: bool,
    pub touch: TouchTracker,
    pub stub_progress: Spring,
    pub stub_icon: usize,
    pub appearance: GlassAppearance,
    pub needs_blur: bool,
}

impl App {
    pub fn new() -> Self {
        Self {
            mode: ShellMode::Lock,
            locked: true,
            page: 0,
            page_spring: Spring::new(0.0, 220.0, 26.0),
            cc_spring: Spring::new(0.0, 260.0, 28.0),
            glass_alpha: 0.62,
            glass_slider: 0.62,
            slider_drag: false,
            touch: TouchTracker::default(),
            stub_progress: Spring::new(0.0, 300.0, 30.0),
            stub_icon: 0,
            appearance: GlassAppearance::Default,
            needs_blur: true,
        }
    }

    pub fn step(&mut self, dt: f32) -> bool {
        let mut anim = false;
        anim |= self.page_spring.step(dt);
        anim |= self.cc_spring.step(dt);
        anim |= self.stub_progress.step(dt);
        self.glass_alpha = self.glass_slider;
        anim
    }

    pub fn handle_tap(&mut self, x: f32, y: f32) {
        if self.cc_spring.value > 0.05 {
            let sheet_h = H * 0.55;
            let y0 = -sheet_h + self.cc_spring.value * sheet_h;
            let track_y = y0 + 130.0;
            if y >= track_y - 20.0 && y <= track_y + 30.0 && x >= 36.0 && x <= W - 36.0 {
                self.slider_drag = true;
                self.glass_slider = ((x - 36.0) / (W - 72.0)).clamp(0.15, 1.0);
            }
            return;
        }
        if self.mode == ShellMode::Home {
            if let Some((idx, rect)) = hit_icon(self.page, x, y) {
                self.mode = ShellMode::StubApp;
                self.stub_icon = idx % 8;
                self.stub_progress.set_target(1.0);
            }
        }
    }

    pub fn handle_touch_end(&mut self, swipe: Option<SwipeDir>) {
        if self.slider_drag {
            self.slider_drag = false;
            return;
        }

        if let Some(dir) = swipe {
            match dir {
                SwipeDir::Up => {
                    if self.mode == ShellMode::StubApp && self.stub_progress.value > 0.9 {
                        self.close_stub();
                    } else if self.mode == ShellMode::Lock || self.locked {
                        self.locked = false;
                        self.mode = ShellMode::Home;
                    } else if self.touch.near_home_indicator() {
                        self.close_stub();
                    }
                }
                SwipeDir::Down => {
                    if self.touch.in_top_right_hotzone() || self.touch.start_x > W * 0.55 {
                        self.cc_spring.set_target(1.0);
                    }
                }
                SwipeDir::Left => {
                    if self.mode == ShellMode::Home && self.page + 1 < PAGES {
                        self.page += 1;
                        self.page_spring.snap(0.0);
                    }
                }
                SwipeDir::Right => {
                    if self.cc_spring.value > 0.2 {
                        self.cc_spring.set_target(0.0);
                    } else if self.mode == ShellMode::Home && self.page > 0 {
                        self.page -= 1;
                        self.page_spring.snap(0.0);
                    }
                }
            }
        }
    }

    pub fn handle_touch_move(&mut self, x: f32, y: f32) {
        self.touch.move_to(x, y);
        if self.slider_drag {
            self.glass_slider = ((x - 36.0) / (W - 72.0)).clamp(0.15, 1.0);
            return;
        }
        let dx = self.touch.x - self.touch.start_x;
        if self.mode == ShellMode::Home && dx.abs() > 20.0 {
            let t = (-dx / W).clamp(-0.35, 0.35);
            self.page_spring.snap(t);
        }
        if self.cc_spring.target > 0.5 {
            let dy = self.touch.y - self.touch.start_y;
            let open = (1.0 + dy / 400.0).clamp(0.0, 1.0);
            self.cc_spring.snap(open);
        }
    }

    fn close_stub(&mut self) {
        self.stub_progress.set_target(0.0);
        if self.stub_progress.value < 0.05 {
            self.mode = ShellMode::Home;
        } else {
            self.mode = ShellMode::Home;
            self.stub_progress.snap(0.0);
        }
    }

    pub fn render(&mut self, r: &Renderer) {
        if self.needs_blur {
            r.update_blur_chain();
            self.needs_blur = false;
        }
        r.begin_frame();
        r.draw_wallpaper();

        let time = Local::now().format("%H:%M").to_string();
        let date = Local::now().format("%a %b %d").to_string();

        match self.mode {
            ShellMode::Lock => {
                draw_lock(r, &time, &date, 0.0);
                draw_status_bar(r, &time, true);
            }
            ShellMode::Home | ShellMode::StubApp => {
                let page_off = self.page_spring.value;
                draw_home(r, page_off, self.page, self.appearance);
                draw_dock(r);
                draw_status_bar(r, &time, false);
                if self.mode == ShellMode::StubApp {
                    draw_stub_app(r, self.stub_progress.value, self.stub_icon);
                }
            }
        }

        draw_control_center(r, self.cc_spring.value, self.glass_alpha, self.glass_slider);

        let indicator_y = H - 18.0;
        r.draw_glass_panel(W * 0.5 - 67.0, indicator_y, 134.0, 5.0, 3.0, 0.25, GlassAppearance::Clear);
    }
}

fn hit_icon(page: usize, x: f32, y: f32) -> Option<(usize, [f32; 4])> {
    let per_page = GRID_COLS * GRID_ROWS;
    for i in 0..per_page {
        if let Some((idx, rect)) = icon_at(page, i) {
            if x >= rect[0] && x <= rect[0] + ICON_SIZE && y >= rect[1] && y <= rect[1] + ICON_SIZE {
                return Some((idx, rect));
            }
        }
    }
    None
}