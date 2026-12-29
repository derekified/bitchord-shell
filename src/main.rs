mod anim;
mod font;
mod gfx;
mod glass;
mod iconset;
mod log;
mod player;
mod shell;
mod symbols;
mod system;
mod theme;
mod ui;

use sdl2::event::{Event, WindowEvent};
use sdl2::video::{GLProfile, Window};
use shell::{Renderer, Shell};
use std::path::PathBuf;
use std::time::{Duration, Instant};

const TOUCH_MOUSE: u32 = u32::MAX;

fn main() {
    if let Err(e) = run() {
        eprintln!("bitchord-shell error: {e}");
        std::process::exit(1);
    }
}

fn arg(name: &str) -> Option<String> {
    std::env::args().find_map(|a| a.strip_prefix(name).map(str::to_string))
}

fn run() -> Result<(), String> {
    let has = |f: &str| std::env::args().any(|a| a == f);
    if has("--version") || has("-V") {
        println!("bitchord-shell {}", env!("CARGO_PKG_VERSION"));
        return Ok(());
    }
    if has("--sync-indexer") {
        return run_sync_indexer();
    }
    if has("--self-test") {
        return run_self_test();
    }
    if let Some(path) = arg("--screenshot=") {
        return run_screenshot(PathBuf::from(path));
    }

    log::info(format!("bitchord-shell {}", env!("CARGO_PKG_VERSION")));
    log::log_display_env();
    for (k, v) in [
        ("SDL_IME_SHOW_UI", "0"),
        ("SDL_VIDEO_MINIMIZE_ON_FOCUS_LOSS", "0"),
        ("SDL_TOUCH_MOUSE_EVENTS", "0"),
        ("SDL_MOUSE_TOUCH_EVENTS", "0"),
        ("SDL_VIDEO_WAYLAND_WMCLASS", "bitchord-shell"),
        ("SDL_APP_ID", "bitchord-shell"),
    ] {
        sdl2::hint::set(k, v);
    }
    let sdl = sdl2::init()?;
    let video = sdl.video()?;
    gl_attributes(&video);
    let scale = arg("--scale=")
        .and_then(|s| s.parse::<f32>().ok())
        .unwrap_or(1.0)
        .clamp(0.5, 3.0);
    let mut b = video.window(
        "BitChord Shell",
        (390.0 * scale) as u32,
        (844.0 * scale) as u32,
    );
    b.opengl().allow_highdpi();
    let fullscreen = want_fullscreen();
    if fullscreen {
        b.fullscreen_desktop();
    } else {
        b.position_centered().resizable();
    }
    let mut window = b.build().map_err(|e| e.to_string())?;
    window.raise();
    let _ctx = window.gl_create_context()?;
    let _ = video.gl_set_swap_interval(sdl2::video::SwapInterval::VSync);
    let mut r = renderer(&video, &window)?;
    let audio = sdl
        .audio()
        .map_err(|e| log::warn(format!("audio: {e}")))
        .ok();
    let mut app = Shell::new(&r, audio);
    let mut pump = sdl.event_pump()?;
    let mut last = Instant::now();
    let mut animating = true;

    'main: loop {
        let timeout = if animating {
            0
        } else if app.needs_frame() {
            33
        } else {
            100
        };
        let mut next = if timeout == 0 {
            pump.poll_event()
        } else {
            pump.wait_event_timeout(timeout)
        };
        while let Some(ev) = next {
            let (lw, lh) = window.size();
            let (w, h) = (r.g.width, r.g.height);
            let mouse = |x: i32, y: i32| {
                (
                    x as f32 / lw.max(1) as f32 * w,
                    y as f32 / lh.max(1) as f32 * h,
                )
            };
            match ev {
                Event::Quit { .. } => break 'main,
                Event::Window {
                    win_event:
                        WindowEvent::Exposed | WindowEvent::SizeChanged(..) | WindowEvent::Resized(..),
                    ..
                } => {
                    let (dw, dh) = window.drawable_size();
                    r.g.resize(dw, dh);
                    app.dirty = true;
                }
                Event::KeyDown {
                    keycode: Some(k), ..
                } => {
                    if !app.keyboard(k) && !fullscreen {
                        break 'main;
                    }
                }
                Event::TextInput { text, .. } => app.text_input(&text),
                Event::MouseButtonDown { which, x, y, .. } if which != TOUCH_MOUSE => {
                    let (x, y) = mouse(x, y);
                    app.pointer_down(x, y);
                }
                Event::MouseMotion { which, x, y, .. } if which != TOUCH_MOUSE => {
                    let (x, y) = mouse(x, y);
                    app.pointer_move(x, y);
                }
                Event::MouseButtonUp { which, x, y, .. } if which != TOUCH_MOUSE => {
                    let (x, y) = mouse(x, y);
                    app.pointer_up(x, y, h);
                }
                Event::MouseWheel { y, .. } => app.wheel(-y as f32 * 40.0),
                Event::FingerDown { x, y, .. } => app.pointer_down(x * w, y * h),
                Event::FingerMotion { x, y, .. } => app.pointer_move(x * w, y * h),
                Event::FingerUp { x, y, .. } => app.pointer_up(x * w, y * h, h),
                _ => {}
            }
            next = pump.poll_event();
        }
        let now = Instant::now();
        let dt = (now - last)
            .as_secs_f32()
            .min(if animating { 0.05 } else { 1.0 / 60.0 });
        last = now;
        let was = animating;
        animating = app.update(dt);
        if animating || was || app.needs_frame() {
            app.render(&mut r);
            r.g.present();
            window.gl_swap_window();
        }
        if animating {
            let spent = now.elapsed();
            if spent < Duration::from_millis(16) {
                std::thread::sleep(Duration::from_millis(16) - spent);
            }
        }
    }
    app.player.save();
    Ok(())
}

fn gl_attributes(video: &sdl2::VideoSubsystem) {
    let a = video.gl_attr();
    a.set_context_profile(GLProfile::GLES);
    a.set_context_version(3, 0);
    a.set_alpha_size(0);
}

fn renderer(video: &sdl2::VideoSubsystem, window: &Window) -> Result<Renderer, String> {
    let gl = unsafe {
        glow::Context::from_loader_function(|s| video.gl_get_proc_address(s) as *const _)
    };
    let mut g = gfx::Gfx::new(gl)?;
    let (dw, dh) = window.drawable_size();
    log::info(format!("framebuffer {dw}x{dh}"));
    g.resize(dw, dh);
    Renderer::new(g)
}

fn run_screenshot(path: PathBuf) -> Result<(), String> {
    let sdl = sdl2::init()?;
    let video = sdl.video()?;
    gl_attributes(&video);
    let window = video
        .window("BitChord Shell", 64, 64)
        .hidden()
        .opengl()
        .build()
        .map_err(|e| e.to_string())?;
    let _ctx = window.gl_create_context()?;
    let mut r = renderer(&video, &window)?;
    let scale = arg("--scale=")
        .and_then(|s| s.parse::<f32>().ok())
        .unwrap_or(3.0)
        .clamp(1.0, 4.0);
    r.g.resize((390.0 * scale) as u32, (844.0 * scale) as u32);
    let mut app = Shell::new(&r, None);
    let started = Instant::now();
    while started.elapsed() < Duration::from_millis(1500)
        || (app.player.loading && started.elapsed() < Duration::from_secs(10))
    {
        app.update(0.05);
        std::thread::sleep(Duration::from_millis(50));
    }
    if let Some(t) = arg("--at=").and_then(|s| s.parse::<f64>().ok()) {
        app.player.audio.set_playing(true);
        app.player.seek(t);
    }
    for _ in 0..90 {
        app.update(0.05);
        app.render(&mut r);
    }
    r.g.read_pixels().save(&path).map_err(|e| e.to_string())?;
    eprintln!("wrote {}", path.display());
    Ok(())
}

fn run_self_test() -> Result<(), String> {
    log::info("self-test: display + GLES init");
    log::log_display_env();
    let sdl = sdl2::init()?;
    let video = sdl.video()?;
    gl_attributes(&video);
    let window = video
        .window("BitChord Self Test", 64, 64)
        .opengl()
        .hidden()
        .build()
        .map_err(|e| e.to_string())?;
    let _ctx = window.gl_create_context()?;
    let mut r = renderer(&video, &window)?;
    let mut app = Shell::new(&r, None);
    app.render(&mut r);
    log::info("self-test OK (GLES + fonts + UI)");
    Ok(())
}

fn want_fullscreen() -> bool {
    if std::env::var("BITCHORD_SHELL_PREVIEW").is_ok_and(|v| v == "1") {
        return false;
    }
    !matches!(
        std::env::var("BITCHORD_SHELL_FULLSCREEN").as_deref(),
        Ok("0" | "false")
    )
}

fn run_sync_indexer() -> Result<(), String> {
    let interval = std::env::var("BITCHORD_SYNC_INTERVAL_SECS")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(3u64);
    let (inbox, library) = system::sync::inbox_paths();
    eprintln!(
        "bitchord-shell --sync-indexer: {} → {}",
        inbox.display(),
        library.display()
    );
    loop {
        if let Err(e) = system::sync::promote_inbox_once() {
            eprintln!("sync error: {e}");
        }
        std::thread::sleep(Duration::from_secs(interval));
    }
}
