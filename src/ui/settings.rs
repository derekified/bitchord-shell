use super::{Action, Key, Screen, Ui};
use crate::font::{Align, Style, Weight};
use crate::shell::{Sheet, Shell};
use crate::system::sync;
use crate::theme::{Color, Rect};

const TOGGLE_W: f32 = 63.0;
const TOGGLE_H: f32 = 28.0;

pub fn draw(ui: &mut Ui, s: &mut Shell) {
    let (sw, sh) = (ui.w(), ui.h());
    let col = sw.min(600.0);
    let x = (sw - col) * 0.5 + ui.t.margin;
    let w = col - ui.t.margin * 2.0;
    let nav_y = ui.t.status_h;
    let top = nav_y + ui.t.nav_h + 16.0;

    ui.g.offset_y = -s.scroll.y;
    let end = match s.screen {
        Screen::Settings => menu(ui, s, x, top, w),
        Screen::Wifi => wifi(ui, s, x, top, w),
        Screen::Bluetooth => bluetooth(ui, s, x, top, w),
        Screen::Sync => sync_page(ui, s, x, top, w),
        Screen::Player => top,
    };
    ui.g.offset_y = 0.0;
    s.scroll.set_content(end + 40.0, sh);

    let bg = ui.t.grouped;
    ui.g.rect(Rect::new(0.0, 0.0, sw, nav_y), 0.0, bg);
    ui.g.gradient(
        Rect::new(0.0, nav_y, sw, ui.t.nav_h + 12.0),
        0.0,
        bg,
        bg.alpha(0.0),
    );
    ui.hits.push(super::Hit {
        rect: Rect::new(0.0, 0.0, sw, nav_y + ui.t.nav_h),
        action: Action::Noop,
    });
    ui.g.invalidate_backdrop();
    let ink = ui.t.label;
    let clock = s.clock.clone();
    ui.status_bar(&clock, &s.status, &s.wifi, ink);
    ui.hits.pop();

    let b = ui.t.nav_button;
    let back = Rect::new(x, nav_y, b, b);
    ui.glass(back, b * 0.5, false);
    ui.icon_w(
        "chevron.left",
        back.cx() - 1.0,
        back.cy(),
        18.0,
        Weight::Medium,
        ink,
    );
    ui.hit(back, Action::Back);

    if s.screen == Screen::Wifi && s.wifi.radio_on {
        let label = if s.editing { "Done" } else { "Edit" };
        let st = ui.t.body.weight(Weight::Medium);
        let pw = ui.measure(label, st) + 32.0;
        let pill = Rect::new(x + w - pw, nav_y, pw, b);
        ui.glass(pill, b * 0.5, false);
        ui.line(pill, label, st, ink, Align::Center);
        ui.hit(pill, Action::Edit);
    }
    ui.home_indicator(ink);

    if s.sheet.is_some() {
        sheet(ui, s);
    }
}

fn card(ui: &mut Ui, r: Rect) {
    ui.g.rect(r, ui.t.card_radius, ui.t.card);
}

fn tile(ui: &mut Ui, r: Rect, deb: &str, icon: &str, tint: Color) {
    let radius = r.w * ui.t.icon_ratio;
    if ui.i.has_deb(deb) && ui.i.draw_deb(ui.g, deb, r, Color::white(1.0)) {
        return;
    }
    ui.g.gradient(r, radius, tint.mix(Color::white(1.0), 0.28), tint);
    ui.icon_w(
        icon,
        r.cx(),
        r.cy(),
        r.w * 0.6,
        Weight::Semibold,
        Color::white(1.0),
    );
}

fn toggle(ui: &mut Ui, x: f32, cy: f32, t: f32, enabled: bool) {
    let r = Rect::new(x, cy - TOGGLE_H * 0.5, TOGGLE_W, TOGGLE_H);
    let a = if enabled { 1.0 } else { 0.5 };
    ui.g.rect(r, TOGGLE_H * 0.5, ui.t.fill.mix(ui.t.green, t).alpha(a));
    let kw = 38.0;
    let kx = r.x + 2.0 + (TOGGLE_W - kw - 4.0) * t;
    let k = Rect::new(kx, r.y + 2.0, kw, TOGGLE_H - 4.0);
    ui.g.shadow(k, k.h * 0.5, 3.0, 1.0, Color::black(0.2));
    ui.g.rect(k, k.h * 0.5, Color::white(1.0));
}

fn row_bg(ui: &mut Ui, r: Rect, a: &Action) {
    if ui.is_pressed(a) {
        ui.g.rect(r.inset(4.0), 18.0, ui.t.fill_tertiary);
    }
}

fn sep(ui: &mut Ui, x: f32, y: f32, w: f32) {
    ui.g.hairline(x, y, w, ui.t.separator);
}

fn header(ui: &mut Ui, x: f32, y: f32, label: &str, spinning: bool) -> f32 {
    let st = ui.t.headline;
    let c = ui.t.secondary;
    let tw = ui.text(x + ui.t.row_pad, y, label, st, c);
    if spinning {
        ui.spinner(x + ui.t.row_pad + tw + 16.0, y + st.line * 0.5, 16.0, c);
    }
    y + st.line + 8.0
}

fn footer(ui: &mut Ui, x: f32, y: f32, w: f32, text: &str) -> f32 {
    let pad = ui.t.row_pad;
    let (st, c) = (ui.t.footnote, ui.t.secondary);
    y + 8.0 + ui.para(x + pad, y + 8.0, w - pad * 2.0, text, st, c, Align::Left)
}

struct Hero {
    lines: Vec<String>,
    link_line: usize,
    height: f32,
}

fn measure_hero(ui: &mut Ui, w: f32, desc: &str) -> Hero {
    let st = ui.t.subheadline;
    let text = format!("{desc} Learn\u{a0}more...");
    let lines = ui.wrap(&text, st, w - 40.0);
    let link_line = lines.len() - 1;
    let height = 26.0 + 60.0 + 12.0 + ui.t.title2.line + 6.0 + lines.len() as f32 * st.line + 20.0;
    Hero {
        lines,
        link_line,
        height,
    }
}

fn draw_hero(ui: &mut Ui, h: &Hero, x: f32, y: f32, w: f32, deb: &str, icon: &str, title: &str) {
    let blue = ui.t.blue;
    tile(
        ui,
        Rect::new(x + w * 0.5 - 30.0, y + 26.0, 60.0, 60.0),
        deb,
        icon,
        blue,
    );
    let (t2, ink) = (ui.t.title2, ui.t.label);
    ui.line(
        Rect::new(x, y + 98.0, w, t2.line),
        title,
        t2,
        ink,
        Align::Center,
    );
    let st = ui.t.subheadline;
    let mut ly = y + 98.0 + t2.line + 6.0;
    for (i, l) in h.lines.iter().enumerate() {
        let lw = ui.measure(l, st);
        let lx = x + (w - lw) * 0.5;
        if i == h.link_line {
            let (head, link) = l.split_at(l.find("Learn\u{a0}more...").unwrap_or(l.len()));
            let hw = ui.text(lx, ly, head, st, ink);
            let link_w = ui.text(lx + hw, ly, link, st, blue);
            ui.hit(
                Rect::new(lx + hw - 4.0, ly - 6.0, link_w + 8.0, st.line + 12.0),
                Action::LearnMore,
            );
        } else {
            ui.text(lx, ly, l, st, ink);
        }
        ly += st.line;
    }
}

fn toggle_row(ui: &mut Ui, s: &Shell, r: Rect, label: &str, inset: f32, enabled: bool, a: Action) {
    let (st, ink) = (ui.t.body, ui.t.label);
    ui.line(
        Rect::new(r.x + inset, r.y, r.w - inset - 90.0, r.h),
        label,
        st,
        ink,
        Align::Left,
    );
    toggle(
        ui,
        r.right() - ui.t.row_pad - TOGGLE_W,
        r.cy(),
        s.toggle_t,
        enabled,
    );
    if enabled {
        ui.hit(Rect::new(r.right() - 110.0, r.y, 110.0, r.h), a);
    }
}

fn menu(ui: &mut Ui, s: &Shell, x: f32, y: f32, w: f32) -> f32 {
    let (lt, ink) = (ui.t.large_title, ui.t.label);
    ui.text(x + 4.0, y - 8.0, "Settings", lt, ink);
    let y = y + lt.line + 8.0;
    let rh = ui.t.row_h;
    card(ui, Rect::new(x, y, w, rh * 2.0));
    let wifi_detail = if !s.wifi.radio_on {
        "Off".to_string()
    } else {
        s.wifi
            .connected
            .as_ref()
            .map_or("Not Connected".into(), |n| n.ssid.clone())
    };
    let bt_detail = if s.bt.powered { "On" } else { "Off" };
    let blue = ui.t.blue;
    nav_row(
        ui,
        Rect::new(x, y, w, rh),
        "settings.wifi",
        "wifi",
        blue,
        "Wi-Fi",
        &wifi_detail,
        Action::Go(Screen::Wifi),
    );
    sep(ui, x + 58.0, y + rh, w - 74.0);
    nav_row(
        ui,
        Rect::new(x, y + rh, w, rh),
        "settings.bluetooth",
        "bluetooth",
        blue,
        "Bluetooth",
        bt_detail,
        Action::Go(Screen::Bluetooth),
    );
    let y2 = y + rh * 2.0 + 24.0;
    card(ui, Rect::new(x, y2, w, rh));
    let red = ui.t.red;
    nav_row(
        ui,
        Rect::new(x, y2, w, rh),
        "settings.music",
        "music.note",
        red,
        "Music Sync",
        &format!("{} songs", s.player.tracks.len()),
        Action::Go(Screen::Sync),
    );
    y2 + rh
}

#[allow(clippy::too_many_arguments)]
fn nav_row(
    ui: &mut Ui,
    r: Rect,
    deb: &str,
    icon: &str,
    tint: Color,
    label: &str,
    detail: &str,
    a: Action,
) {
    row_bg(ui, r, &a);
    let pad = ui.t.row_pad;
    tile(
        ui,
        Rect::new(r.x + pad, r.cy() - 15.0, 30.0, 30.0),
        deb,
        icon,
        tint,
    );
    let (st, ink, sec, ter) = (ui.t.body, ui.t.label, ui.t.secondary, ui.t.tertiary);
    let lw = ui.measure(label, st);
    ui.line(
        Rect::new(r.x + 58.0, r.y, lw + 2.0, r.h),
        label,
        st,
        ink,
        Align::Left,
    );
    let dx = r.x + 58.0 + lw + 12.0;
    ui.line(
        Rect::new(dx, r.y, (r.right() - pad - 18.0 - dx).max(0.0), r.h),
        detail,
        st,
        sec,
        Align::Right,
    );
    ui.icon_w(
        "chevron.right",
        r.right() - pad - 4.0,
        r.cy(),
        12.0,
        Weight::Semibold,
        ter,
    );
    ui.hit(r, a);
}

fn wifi(ui: &mut Ui, s: &Shell, x: f32, y: f32, w: f32) -> f32 {
    let h = measure_hero(ui, w, "Connect to Wi-Fi, view available networks, and manage settings for joining networks and nearby hotspots.");
    let rh = ui.t.row_h;
    let connected = s.wifi.connected.clone().filter(|_| s.wifi.radio_on);
    let rows = if connected.is_some() { 2.0 } else { 1.0 };
    card(ui, Rect::new(x, y, w, h.height + rh * rows));
    draw_hero(ui, &h, x, y, w, "settings.wifi", "wifi", "Wi-Fi");
    let pad = ui.t.row_pad;
    let inset = 40.0;
    let ty = y + h.height;
    sep(ui, x + pad, ty, w - pad * 2.0);
    let available = s.wifi.error.is_none() || s.wifi.radio_on;
    toggle_row(
        ui,
        s,
        Rect::new(x, ty, w, rh),
        "Wi-Fi",
        inset,
        available,
        Action::WifiToggle,
    );
    if let Some(n) = &connected {
        let r = Rect::new(x, ty + rh, w, rh);
        sep(ui, x + inset, r.y, w - inset - pad);
        let blue = ui.t.blue;
        ui.icon_w("checkmark", x + 24.0, r.cy(), 15.0, Weight::Semibold, blue);
        net_row(ui, s, r, n);
    }
    let mut y = y + h.height + rh * rows;
    if let Some(e) = &s.wifi.error {
        y = footer(ui, x, y, w, e);
    }
    if !s.wifi.radio_on {
        return y;
    }
    y = header(
        ui,
        x,
        y + 28.0,
        if s.editing {
            "Known Networks"
        } else {
            "Networks"
        },
        s.scanning,
    );
    let nets: Vec<_> = s
        .wifi
        .networks
        .iter()
        .filter(|n| !n.active && (!s.editing || n.saved.is_some()))
        .cloned()
        .collect();
    let extra = if s.editing { 0 } else { 1 };
    let count = nets.len() + extra;
    if count == 0 {
        return footer(ui, x, y - 8.0, w, "No other known networks nearby.");
    }
    card(ui, Rect::new(x, y, w, rh * count as f32));
    for (i, n) in nets.iter().enumerate() {
        let r = Rect::new(x, y + i as f32 * rh, w, rh);
        if i > 0 {
            sep(ui, x + inset, r.y, w - inset - pad);
        }
        let a = Action::WifiJoin(n.ssid.clone());
        row_bg(ui, r, &a);
        ui.hit(r, a);
        if s.editing {
            let red = ui.t.red;
            ui.icon("minus.circle.fill", x + 24.0, r.cy(), 20.0, red);
        } else if s.busy.as_deref() == Some(n.ssid.as_str()) {
            let c = ui.t.secondary;
            ui.spinner(x + 24.0, r.cy(), 16.0, c);
        }
        net_row(ui, s, r, n);
    }
    if !s.editing {
        let r = Rect::new(x, y + nets.len() as f32 * rh, w, rh);
        if !nets.is_empty() {
            sep(ui, x + inset, r.y, w - inset - pad);
        }
        row_bg(ui, r, &Action::WifiOther);
        let (st, ink) = (ui.t.body, ui.t.label);
        ui.line(
            Rect::new(x + inset, r.y, w - inset - pad, rh),
            "Other...",
            st,
            ink,
            Align::Left,
        );
        ui.hit(r, Action::WifiOther);
    }
    y + rh * count as f32
}

fn net_row(ui: &mut Ui, s: &Shell, r: Rect, n: &crate::system::WifiNetwork) {
    let pad = ui.t.row_pad;
    let (st, ink, blue) = (ui.t.body, ui.t.label, ui.t.blue);
    let info_x = r.right() - pad - 11.0;
    let wifi_x = info_x - 32.0;
    let lock_x = wifi_x - 26.0;
    let end = if n.secured { lock_x } else { wifi_x } - 18.0;
    ui.line(
        Rect::new(r.x + 40.0, r.y, end - r.x - 40.0, r.h),
        &n.ssid,
        st,
        ink,
        Align::Left,
    );
    if n.secured {
        ui.icon("lock.fill", lock_x, r.cy(), 13.0, ink);
    }
    let strength = if n.signal >= 60 {
        1.0
    } else if n.signal >= 30 {
        0.7
    } else {
        0.45
    };
    ui.icon_w(
        "wifi",
        wifi_x,
        r.cy(),
        17.0,
        Weight::Medium,
        ink.alpha(strength),
    );
    if !s.editing {
        ui.icon("info.circle", info_x, r.cy(), 22.0, blue);
        ui.hit(
            Rect::new(info_x - 20.0, r.y, 40.0 + pad, r.h),
            Action::WifiInfo(n.ssid.clone()),
        );
    }
}

fn bt_icon(icon: &str) -> &'static str {
    match icon {
        "audio-headset" | "audio-headphones" => "headphones",
        "audio-card" => "hifispeaker.fill",
        "computer" => "laptopcomputer",
        "phone" => "iphone",
        _ => "bluetooth",
    }
}

fn bluetooth(ui: &mut Ui, s: &Shell, x: f32, y: f32, w: f32) -> f32 {
    let h = measure_hero(ui, w, "Connect to accessories you can use for activities such as streaming music, making phone calls and gaming.");
    let rh = ui.t.row_h;
    let pad = ui.t.row_pad;
    card(ui, Rect::new(x, y, w, h.height + rh));
    draw_hero(
        ui,
        &h,
        x,
        y,
        w,
        "settings.bluetooth",
        "bluetooth",
        "Bluetooth",
    );
    let ty = y + h.height;
    sep(ui, x + pad, ty, w - pad * 2.0);
    toggle_row(
        ui,
        s,
        Rect::new(x, ty, w, rh),
        "Bluetooth",
        pad,
        s.bt.error.is_none(),
        Action::BtToggle,
    );
    let mut y = ty + rh;
    if let Some(e) = &s.bt.error {
        return footer(ui, x, y, w, e);
    }
    if !s.bt.powered {
        return y;
    }
    y = footer(
        ui,
        x,
        y,
        w,
        &format!(
            "This device is discoverable as “{}” while Bluetooth Settings is open.",
            s.bt.alias
        ),
    );
    let (mine, others): (Vec<_>, Vec<_>) = s.bt.devices.iter().cloned().partition(|d| d.paired);
    for (label, list, spin) in [("My Devices", mine, false), ("Devices", others, true)] {
        if list.is_empty() && !spin {
            continue;
        }
        y = header(ui, x, y + 24.0, label, spin && s.bt.discovering);
        if list.is_empty() {
            y = footer(
                ui,
                x,
                y - 8.0,
                w,
                "Searching for nearby devices. Put your headphones or speaker in pairing mode.",
            );
            continue;
        }
        card(ui, Rect::new(x, y, w, rh * list.len() as f32));
        for (i, d) in list.iter().enumerate() {
            let r = Rect::new(x, y + i as f32 * rh, w, rh);
            if i > 0 {
                sep(ui, x + 50.0, r.y, w - 50.0 - pad);
            }
            let a = Action::BtDevice(d.mac.clone());
            row_bg(ui, r, &a);
            ui.hit(r, a);
            let (st, ink, sec, blue) = (ui.t.body, ui.t.label, ui.t.secondary, ui.t.blue);
            ui.icon(bt_icon(&d.icon), x + pad + 11.0, r.cy(), 19.0, ink);
            let mut right = r.right() - pad;
            if d.paired {
                ui.icon("info.circle", right - 11.0, r.cy(), 22.0, blue);
                ui.hit(
                    Rect::new(right - 30.0, r.y, 30.0 + pad, r.h),
                    Action::BtInfo(d.mac.clone()),
                );
                right -= 32.0;
            }
            if s.busy.as_deref() == Some(d.mac.as_str()) {
                ui.spinner(right - 8.0, r.cy(), 16.0, sec);
                right -= 24.0;
            } else if d.paired {
                let detail = if d.connected {
                    "Connected"
                } else {
                    "Not Connected"
                };
                let dw = ui.measure(detail, st);
                ui.line(
                    Rect::new(right - dw - 1.0, r.y, dw + 1.0, r.h),
                    detail,
                    st,
                    sec,
                    Align::Right,
                );
                right -= dw + 10.0;
            }
            ui.line(
                Rect::new(x + 50.0, r.y, right - x - 50.0, r.h),
                &d.name,
                st,
                ink,
                Align::Left,
            );
        }
        y += rh * list.len() as f32;
    }
    y
}

fn info_row(ui: &mut Ui, r: Rect, label: &str, value: &str) {
    let pad = ui.t.row_pad;
    let (st, ink, sec) = (ui.t.body, ui.t.label, ui.t.secondary);
    let lw = ui.measure(label, st);
    ui.line(
        Rect::new(r.x + pad, r.y, lw + 2.0, r.h),
        label,
        st,
        ink,
        Align::Left,
    );
    let vx = r.x + pad + lw + 12.0;
    ui.line(
        Rect::new(vx, r.y, r.right() - pad - vx, r.h),
        value,
        st,
        sec,
        Align::Right,
    );
}

fn sync_page(ui: &mut Ui, s: &Shell, x: f32, y: f32, w: f32) -> f32 {
    let rh = ui.t.row_h;
    let pad = ui.t.row_pad;
    let (inbox, library) = sync::inbox_paths();
    let host = s.wifi.ip.split('/').next().unwrap_or("").to_string();
    let share = if host.is_empty() {
        "Connect to Wi-Fi".to_string()
    } else {
        format!("smb://{host}/bitchord-inbox")
    };
    let (lt, ink) = (ui.t.large_title, ui.t.label);
    ui.text(x + 4.0, y - 8.0, "Music Sync", lt, ink);
    let mut y = y + lt.line + 8.0;
    let rows = [
        ("Shared folder", share),
        ("Inbox", inbox.display().to_string()),
        ("Library", library.display().to_string()),
        ("Songs", s.player.tracks.len().to_string()),
    ];
    card(ui, Rect::new(x, y, w, rh * rows.len() as f32));
    for (i, (k, v)) in rows.iter().enumerate() {
        let r = Rect::new(x, y + i as f32 * rh, w, rh);
        if i > 0 {
            sep(ui, x + pad, r.y, w - pad * 2.0);
        }
        info_row(ui, r, k, v);
    }
    y += rh * rows.len() as f32;
    y = footer(ui, x, y, w, "On your Mac, open Finder, choose Go › Connect to Server, and drop songs into the shared folder. They move into your library automatically. Add a .lrc file with the same name for synced lyrics.");
    y += 24.0;
    let r = Rect::new(x, y, w, rh);
    card(ui, r);
    row_bg(ui, r, &Action::Rescan);
    let (st, blue) = (ui.t.body, ui.t.blue);
    ui.line(
        Rect::new(x + pad, y, w - pad * 2.0, rh),
        if s.player.loading {
            "Scanning…"
        } else {
            "Rescan Library"
        },
        st,
        blue,
        Align::Left,
    );
    ui.hit(r, Action::Rescan);
    y + rh
}

fn sheet(ui: &mut Ui, s: &mut Shell) {
    let Some(sheet) = s.sheet.clone() else { return };
    let (sw, sh) = (ui.w(), ui.h());
    ui.hits.clear();
    ui.g.rect(
        Rect::new(0.0, 0.0, sw, sh),
        0.0,
        Color::black(0.25 * s.sheet_t),
    );
    ui.hit(Rect::new(0.0, 0.0, sw, sh), Action::CloseSheet);
    let top = ui.t.status_h + 8.0 + (1.0 - s.sheet_t) * 80.0;
    let r = Rect::new(0.0, top, sw, sh - top + 40.0);
    ui.g.rect(r, 38.0, ui.t.grouped);
    ui.hit(r, Action::Noop);
    let col = sw.min(600.0);
    let x = (sw - col) * 0.5 + ui.t.margin;
    let w = col - ui.t.margin * 2.0;
    let b = ui.t.nav_button;
    let close = Rect::new(x, top + 14.0, b, b);
    ui.g.invalidate_backdrop();
    ui.glass(close, b * 0.5, false);
    let ink = ui.t.label;
    ui.icon_w("xmark", close.cx(), close.cy(), 15.0, Weight::Medium, ink);
    ui.hit(close, Action::CloseSheet);
    let title = match &sheet {
        Sheet::WifiInfo(n) => n.clone(),
        Sheet::BtInfo(m) => {
            s.bt.devices
                .iter()
                .find(|d| &d.mac == m)
                .map_or("Device".into(), |d| d.name.clone())
        }
        Sheet::LearnMore => "Learn More".into(),
        Sheet::Join { hidden: true, .. } => "Other Network".into(),
        Sheet::Join { .. } => "Enter Password".into(),
        _ => return,
    };
    let hs = ui.t.headline;
    ui.line(
        Rect::new(x + b + 8.0, close.y, w - 2.0 * (b + 8.0), b),
        &title,
        hs,
        ink,
        Align::Center,
    );
    let y = top + 14.0 + b + 20.0;
    let rh = ui.t.row_h;
    let pad = ui.t.row_pad;
    match sheet {
        Sheet::WifiInfo(ssid) => {
            let Some(n) = s.wifi.networks.iter().find(|n| n.ssid == ssid).cloned() else {
                return;
            };
            let mut rows = vec![
                (
                    "Security",
                    if n.secured {
                        "Secured".to_string()
                    } else {
                        "None".into()
                    },
                ),
                ("Signal", format!("{}%", n.signal)),
            ];
            if n.active && !s.wifi.ip.is_empty() {
                rows.push(("IP Address", s.wifi.ip.clone()));
            }
            card(ui, Rect::new(x, y, w, rh * rows.len() as f32));
            for (i, (k, v)) in rows.iter().enumerate() {
                let rr = Rect::new(x, y + i as f32 * rh, w, rh);
                if i > 0 {
                    sep(ui, x + pad, rr.y, w - pad * 2.0);
                }
                info_row(ui, rr, k, v);
            }
            let by = y + rh * rows.len() as f32 + 24.0;
            if let Some(name) = n.saved {
                action_row(
                    ui,
                    Rect::new(x, by, w, rh),
                    "Forget This Network",
                    ui.t.red,
                    Action::WifiForget(name),
                );
            } else if !n.active {
                action_row(
                    ui,
                    Rect::new(x, by, w, rh),
                    "Join This Network",
                    ui.t.blue,
                    Action::WifiJoin(n.ssid),
                );
            }
        }
        Sheet::BtInfo(mac) => {
            let Some(d) = s.bt.devices.iter().find(|d| d.mac == mac).cloned() else {
                return;
            };
            card(ui, Rect::new(x, y, w, rh * 2.0));
            info_row(
                ui,
                Rect::new(x, y, w, rh),
                "Status",
                if d.connected {
                    "Connected"
                } else {
                    "Not Connected"
                },
            );
            sep(ui, x + pad, y + rh, w - pad * 2.0);
            info_row(ui, Rect::new(x, y + rh, w, rh), "Address", &d.mac);
            let by = y + rh * 2.0 + 24.0;
            action_row(
                ui,
                Rect::new(x, by, w, rh),
                if d.connected { "Disconnect" } else { "Connect" },
                ui.t.blue,
                Action::BtDevice(mac.clone()),
            );
            action_row(
                ui,
                Rect::new(x, by + rh + 16.0, w, rh),
                "Forget This Device",
                ui.t.red,
                Action::BtForget(mac),
            );
        }
        Sheet::LearnMore => {
            let text = if s.screen == Screen::Bluetooth {
                "Bluetooth lets this player connect to wireless headphones and speakers. Turn it on, put your accessory in pairing mode, and tap it under Devices. Paired devices reconnect with a single tap."
            } else {
                "Wi-Fi connects this player to your network so you can sync music from your Mac and fetch lyrics. Tap a network to join it. Use Edit to remove networks you have saved."
            };
            let st = ui.t.body;
            let lines = ui.wrap(text, st, w - pad * 2.0).len() as f32;
            card(ui, Rect::new(x, y, w, lines * st.line + pad * 2.0));
            ui.para(x + pad, y + pad, w - pad * 2.0, text, st, ink, Align::Left);
        }
        Sheet::Join { ssid, hidden } => {
            let ok = Rect::new(x + w - b, close.y, b, b);
            ui.g.circle(ok.cx(), ok.cy(), b, ui.t.blue);
            ui.icon_w(
                "checkmark",
                ok.cx(),
                ok.cy(),
                17.0,
                Weight::Semibold,
                Color::white(1.0),
            );
            ui.hit(ok, Action::Submit);
            let fields: &[(usize, &str)] = if hidden {
                &[(0, "Name"), (1, "Password")]
            } else {
                &[(1, "Password")]
            };
            card(ui, Rect::new(x, y, w, rh * fields.len() as f32));
            for (i, (idx, label)) in fields.iter().enumerate() {
                let rr = Rect::new(x, y + i as f32 * rh, w, rh);
                if i > 0 {
                    sep(ui, x + pad, rr.y, w - pad * 2.0);
                }
                let st = ui.t.body;
                ui.line(
                    Rect::new(x + pad, rr.y, 100.0, rh),
                    label,
                    st,
                    ink,
                    Align::Left,
                );
                let raw = &s.form.fields[*idx];
                let shown = if *idx == 1 {
                    "•".repeat(raw.chars().count())
                } else {
                    raw.clone()
                };
                let fx = x + pad + 110.0;
                let fw = w - pad * 2.0 - 110.0;
                let tw = ui.measure(&shown, st);
                let shift = (tw - fw + 4.0).max(0.0);
                ui.g.push_clip(Rect::new(fx, rr.y, fw, rh));
                ui.text(fx - shift, rr.cy() - st.line * 0.5, &shown, st, ink);
                if s.form.focus == *idx {
                    ui.g.rect(
                        Rect::new(fx - shift + tw + 1.0, rr.cy() - 11.0, 2.0, 22.0),
                        1.0,
                        ui.t.blue,
                    );
                }
                ui.g.pop_clip();
                ui.hit(rr, Action::Field(*idx));
            }
            let msg = if hidden {
                "Enter the name and password of the network you want to join.".to_string()
            } else {
                format!("Enter the password for “{ssid}”.")
            };
            footer(ui, x, y + rh * fields.len() as f32, w, &msg);
            keyboard(ui, s);
        }
        _ => {}
    }
}

fn action_row(ui: &mut Ui, r: Rect, label: &str, c: Color, a: Action) {
    card(ui, r);
    row_bg(ui, r, &a);
    let st = ui.t.body;
    ui.line(
        Rect::new(r.x + ui.t.row_pad, r.y, r.w - 32.0, r.h),
        label,
        st,
        c,
        Align::Left,
    );
    ui.hit(r, a);
}

fn keyboard(ui: &mut Ui, s: &Shell) {
    let (sw, sh) = (ui.w(), ui.h());
    let kh = 44.0;
    let gap = 10.0;
    let total = 4.0 * (kh + gap) + 30.0;
    let top = sh - total;
    ui.g.rect(Rect::new(0.0, top, sw, total), 0.0, ui.t.gray4);
    ui.hit(Rect::new(0.0, top, sw, total), Action::Noop);
    let width = sw.min(600.0);
    let left = (sw - width) * 0.5 + 3.0;
    let kw = (width - 6.0) / 10.0;
    let rows: [&str; 3] = if s.form.symbols {
        ["1234567890", "-/:;()$&@\"", ".,?!'#_"]
    } else {
        ["qwertyuiop", "asdfghjkl", "zxcvbnm"]
    };
    let ink = ui.t.label;
    let st = Style::new(22.0, Weight::Regular);
    let key = |ui: &mut Ui, r: Rect, k: Key, special: bool| {
        let a = Action::Key(k);
        let fill = if ui.is_pressed(&a) {
            Color::hex(0xc8c8cc)
        } else if special {
            Color::hex(0xabb0ba)
        } else {
            Color::white(1.0)
        };
        let kr = Rect::new(r.x + 3.0, r.y, r.w - 6.0, r.h);
        ui.g.rect(kr.offset(0.0, 1.0), 8.0, Color::black(0.25));
        ui.g.rect(kr, 8.0, fill);
        ui.hit(Rect::new(r.x, r.y - gap * 0.5, r.w, r.h + gap), a);
        kr
    };
    for (ri, row) in rows.iter().enumerate() {
        let y = top + 10.0 + ri as f32 * (kh + gap);
        let n = row.chars().count() as f32;
        let x0 = left + (10.0 - n) * kw * 0.5;
        for (ci, c) in row.chars().enumerate() {
            let r = key(
                ui,
                Rect::new(x0 + ci as f32 * kw, y, kw, kh),
                Key::Char(c),
                false,
            );
            let label = if s.form.shift {
                c.to_ascii_uppercase()
            } else {
                c
            };
            ui.line(r, &label.to_string(), st, ink, Align::Center);
        }
        if ri == 2 {
            if !s.form.symbols {
                let r = key(
                    ui,
                    Rect::new(left, y, kw * 1.4, kh),
                    Key::Shift,
                    !s.form.shift,
                );
                ui.icon("shift", r.cx(), r.cy(), 18.0, ink);
            }
            let r = key(
                ui,
                Rect::new(left + kw * 8.6, y, kw * 1.4, kh),
                Key::Back,
                true,
            );
            ui.icon("delete.left", r.cx(), r.cy(), 20.0, ink);
        }
    }
    let y = top + 10.0 + 3.0 * (kh + gap);
    let small = ui.t.body;
    let r = key(ui, Rect::new(left, y, kw * 2.0, kh), Key::Mode, true);
    ui.line(
        r,
        if s.form.symbols { "ABC" } else { "123" },
        small,
        ink,
        Align::Center,
    );
    let r = key(
        ui,
        Rect::new(left + kw * 2.0, y, kw * 5.5, kh),
        Key::Space,
        false,
    );
    ui.line(r, "space", small, ink, Align::Center);
    let r = key(
        ui,
        Rect::new(left + kw * 7.5, y, kw * 2.5, kh),
        Key::Enter,
        true,
    );
    ui.g.rect(r, 8.0, ui.t.blue);
    ui.line(
        r,
        if s.form.focus == 0 { "next" } else { "join" },
        small,
        Color::white(1.0),
        Align::Center,
    );
}
