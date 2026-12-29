mod app;
mod design;
mod icons;
mod gesture;
mod ios27;
mod layout;
mod log;
mod render;
mod shell;
mod system;
mod text;

use app::App;
use layout::{H, W};
use sdl2::event::Event;
use sdl2::keyboard::Keycode;
use sdl2::event::WindowEvent;
use sdl2::video::{GLContext, GLProfile};
use std::path::PathBuf;
use std::rc::Rc;
use std::time::Instant;

fn main() {
    if let Err(e) = run() {
        eprintln!("bitchord-shell error: {e}");
        std::process::exit(1);
    }
}

fn run() -> Result<(), String> {
    if std::env::args().any(|a| a == "--version" || a == "-V") {
        eprintln!("bitchord-shell {}", env!("CARGO_PKG_VERSION"));
        return Ok(());
    }
    if std::env::args().any(|a| a == "--sync-indexer") {
        return run_sync_indexer();
    }
    if std::env::args().any(|a| a == "--self-test") {
        return run_self_test();
    }
    if let Some(path) = parse_screenshot_path() {
        return run_screenshot(path);
    }
    log::info(format!("bitchord-shell {}", env!("CARGO_PKG_VERSION")));
    log::log_display_env();
    let mut scale = parse_scale();
    configure_sdl_kiosk_hints();
    let sdl = sdl2::init().map_err(|e| e.to_string())?;
    log::info(format!(
        "SDL_VIDEODRIVER={}",
        std::env::var("SDL_VIDEODRIVER").unwrap_or_else(|_| "default".into())
    ));
    let video = sdl.video().map_err(|e| e.to_string())?;

    let gl_attr = video.gl_attr();
    gl_attr.set_context_profile(GLProfile::GLES);
    gl_attr.set_context_version(3, 0);
    gl_attr.set_alpha_size(8);
    let _ = sdl2::hint::set("SDL_VIDEO_TRANSPARENT_WINDOW", "1");

    let mut base = video.window("BitChord Shell", (W * scale) as u32, (H * scale) as u32);
    let mut window = if want_fullscreen_window() {
        base.opengl().fullscreen_desktop().build()
    } else {
        base.opengl().position_centered().resizable().build()
    }
    .map_err(|e| e.to_string())?;
    window.raise();
    window.show();

    let (dw, dh) = window.drawable_size();
    let (lw, lh) = window.size();
    if !std::env::args().any(|a| a.starts_with("--scale=")) {
        let auto = (dw as f32 / lw.max(1) as f32).max(dh as f32 / lh.max(1) as f32);
        if auto > 1.05 {
            scale = auto;
        }
    }
    log::info(format!(
        "window logical={lw}x{lh} drawable={dw}x{dh} scale={scale}"
    ));

    let _ctx: GLContext = window.gl_create_context().map_err(|e| e.to_string())?;
    let gl = Rc::new(unsafe {
        glow::Context::from_loader_function(|s| video.gl_get_proc_address(s) as *const _)
    });

    let shader_root = shader_dir();
    log::info(format!("shaders: {}", shader_root.display()));
    log::info(format!("assets: {}", design::assets_dir().display()));
    log::info(format!("icons: {}", icons::icon_dir().display()));
    let mut renderer = render::Renderer::new(gl.clone(), shader_root)?;
    renderer.set_framebuffer_size(dw, dh);
    let mut app = App::new();

    let mut event_pump = sdl.event_pump().map_err(|e| e.to_string())?;
    let mut last = Instant::now();
    let mut running = true;

    while running {
        let now = Instant::now();
        let dt = (now - last).as_secs_f32().min(0.05);
        last = now;

        let (dw, dh) = window.drawable_size();
        renderer.set_framebuffer_size(dw, dh);

        for event in event_pump.poll_iter() {
            match event {
                Event::Window { win_event: WindowEvent::Resized(_, _), .. }
                | Event::Window { win_event: WindowEvent::Exposed, .. } =>
                {
                    let (dw, dh) = window.drawable_size();
                    renderer.set_framebuffer_size(dw, dh);
                    log::info(format!("framebuffer resize → {dw}x{dh}"));
                }
                Event::Quit { .. } => running = false,
                Event::KeyDown {
                    keycode: Some(Keycode::Escape),
                    ..
                } => running = false,
                Event::KeyDown {
                    keycode: Some(Keycode::S),
                    ..
                } => {
                    app.mode = app::ShellMode::SettingsMenu;
                }
                Event::MouseButtonDown { x, y, .. } => {
                    let (sx, sy) = to_design(x as f32, y as f32, dw, dh);
                    app.touch.begin(0, sx, sy);
                    app.handle_tap(sx, sy);
                }
                Event::MouseButtonUp { .. } => {
                    let swipe = app.touch.end();
                    app.handle_touch_end(swipe);
                }
                Event::MouseMotion { x, y, .. } => {
                    if app.touch.active {
                        let (sx, sy) = to_design(x as f32, y as f32, dw, dh);
                        app.handle_touch_move(sx, sy);
                    }
                }
                Event::FingerDown { touch_id, x, y, .. } => {
                    let sx = x * W;
                    let sy = y * H;
                    app.touch.begin(touch_id as i32, sx, sy);
                    app.handle_tap(sx, sy);
                }
                Event::FingerUp { .. } => {
                    let swipe = app.touch.end();
                    app.handle_touch_end(swipe);
                }
                Event::FingerMotion { touch_id, x, y, .. }
                    if app.touch.active && app.touch.pointer_id == touch_id as i32 =>
                {
                    app.handle_touch_move(x * W, y * H);
                }
                Event::TextInput { .. } | Event::TextEditing { .. } => {}
                _ => {}
            }
        }

        let anim = app.step(dt);
        app.render(&renderer);
        window.gl_swap_window();

        if !anim {
            std::thread::sleep(std::time::Duration::from_millis(16));
        }
    }

    Ok(())
}

fn parse_screenshot_path() -> Option<PathBuf> {
    std::env::args().find_map(|a| a.strip_prefix("--screenshot=").map(PathBuf::from))
}

fn run_screenshot(path: PathBuf) -> Result<(), String> {
    std::env::set_var("BITCHORD_SHELL_PREVIEW", "1");
    std::env::set_var("SDL_VIDEO_HIGHDPI_DISABLED", "1");
    let sdl = sdl2::init().map_err(|e| e.to_string())?;
    let video = sdl.video().map_err(|e| e.to_string())?;
    let gl_attr = video.gl_attr();
    gl_attr.set_context_profile(GLProfile::GLES);
    gl_attr.set_context_version(3, 0);
    let shot_w = (W * 2.0) as u32;
    let shot_h = (H * 2.0) as u32;
    let window = video
        .window("BitChord Shell", shot_w, shot_h)
        .hidden()
        .opengl()
        .build()
        .map_err(|e| e.to_string())?;
    let _ctx = window.gl_create_context().map_err(|e| e.to_string())?;
    let gl = Rc::new(unsafe {
        glow::Context::from_loader_function(|s| video.gl_get_proc_address(s) as *const _)
    });
    let mut renderer = render::Renderer::new(gl, shader_dir())?;
    renderer.set_framebuffer_size(shot_w, shot_h);
    let mut app = App::new();
    app.render(&renderer);
    window.gl_swap_window();
    let rgba = renderer.read_framebuffer_rgba()?;
    let (rw, rh) = renderer.fb_size();
    let img =
        image::RgbaImage::from_raw(rw, rh, rgba).ok_or("framebuffer size mismatch")?;
    img.save(&path).map_err(|e| e.to_string())?;
    eprintln!("wrote {}", path.display());
    Ok(())
}

fn run_self_test() -> Result<(), String> {
    log::info("self-test: display + GLES init");
    log::log_display_env();
    configure_sdl_kiosk_hints();
    let shader_root = shader_dir();
    log::info(format!("shaders: {}", shader_root.display()));
    if !shader_root.is_dir() {
        return Err(format!("shader dir missing: {}", shader_root.display()));
    }
    for name in [
        "fullscreen.vert",
        "rounded.frag",
        "solid.frag",
        "textured.frag",
    ] {
        let p = shader_root.join(name);
        if !p.is_file() {
            return Err(format!("missing shader: {}", p.display()));
        }
    }
    let sdl = sdl2::init().map_err(|e| e.to_string())?;
    let video = sdl.video().map_err(|e| e.to_string())?;
    let gl_attr = video.gl_attr();
    gl_attr.set_context_profile(GLProfile::GLES);
    gl_attr.set_context_version(3, 0);
    let mut base = video.window("BitChord Self Test", 64, 64);
    let window = base.opengl().hidden().build().map_err(|e| e.to_string())?;
    let _ctx = window.gl_create_context().map_err(|e| e.to_string())?;
    let gl = Rc::new(unsafe {
        glow::Context::from_loader_function(|s| video.gl_get_proc_address(s) as *const _)
    });
    let _renderer = render::Renderer::new(gl, shader_root)?;
    log::info("self-test OK (GLES + shaders)");
    Ok(())
}

fn configure_sdl_kiosk_hints() {
    let _ = sdl2::hint::set("SDL_IME_SHOW_UI", "0");
    let _ = sdl2::hint::set("SDL_IME_INTERNAL_EDITING", "0");
    let _ = sdl2::hint::set("SDL_VIDEO_MINIMIZE_ON_FOCUS_LOSS", "0");
    let _ = sdl2::hint::set("SDL_TOUCH_MOUSEID", "");
    let _ = sdl2::hint::set("SDL_VIDEO_WAYLAND_WM_CLASS", "bitchord-shell");
}

fn want_fullscreen_window() -> bool {
    if std::env::var("BITCHORD_SHELL_PREVIEW")
        .map(|v| v == "1")
        .unwrap_or(false)
    {
        return false;
    }
    match std::env::var("BITCHORD_SHELL_FULLSCREEN") {
        Ok(v) if v == "0" || v.eq_ignore_ascii_case("false") => false,
        _ => true,
    }
}

fn parse_scale() -> f32 {
    std::env::args()
        .find_map(|a| a.strip_prefix("--scale=").map(|s| s.parse().unwrap_or(1.0)))
        .unwrap_or(1.0_f32)
        .clamp(0.5_f32, 3.0_f32)
}

fn to_design(x: f32, y: f32, dw: u32, dh: u32) -> (f32, f32) {
    (
        x * W / dw.max(1) as f32,
        y * H / dh.max(1) as f32,
    )
}

fn shader_dir() -> PathBuf {
    if let Ok(p) = std::env::var("BITCHORD_SHADER_DIR") {
        let path = PathBuf::from(&p);
        if path.is_dir() {
            return path;
        }
    }
    const SYSTEM: &str = "/usr/share/bitchord-shell/shaders";
    if PathBuf::from(SYSTEM).is_dir() {
        return PathBuf::from(SYSTEM);
    }
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            let next_to_bin = dir.join("bitchord-shell-shaders");
            if next_to_bin.is_dir() {
                return next_to_bin;
            }
            if let Some(repo) = dir.parent() {
                let repo_shaders = repo.join("shaders");
                if repo_shaders.is_dir() {
                    return repo_shaders;
                }
            }
        }
    }
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("shaders")
}

fn run_sync_indexer() -> Result<(), String> {
    use crate::system::sync::{inbox_paths, promote_inbox_once};
    use std::thread;
    use std::time::Duration;
    let interval = std::env::var("BITCHORD_SYNC_INTERVAL_SECS")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(3u64);
    let (inbox, library) = inbox_paths();
    eprintln!(
        "bitchord-shell --sync-indexer: {} → {}",
        inbox.display(),
        library.display()
    );
    loop {
        if let Err(e) = promote_inbox_once() {
            eprintln!("sync error: {e}");
        }
        thread::sleep(Duration::from_secs(interval));
    }
}
