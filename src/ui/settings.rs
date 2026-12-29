use super::{Action, Drag, Key, Screen, Ui};
use crate::anim::motion;
use crate::font::{Align, Style, Weight};
use crate::glass::Surface;
use crate::shell::{Sheet, Shell};
use crate::system::sync;
use crate::theme::{Color, Rect};

const UNIT: f32 = 28.0 / 60.0;
const TOGGLE_W: f32 = 137.0 * UNIT;
const TOGGLE_H: f32 = 60.0 * UNIT;
const KNOB_W: f32 = 81.0 * UNIT;
const KNOB_H: f32 = 51.0 * UNIT;
const KNOB_PAD: f32 = (TOGGLE_H - KNOB_H) * 0.5;
pub const TOGGLE_TRAVEL: f32 = TOGGLE_W - KNOB_W - KNOB_PAD * 2.0;
const SECTION: f32 = 24.0;

fn title_of(s: Screen) -> &'static str {
    match s {
        Screen::Settings => "Settings",
        Screen::Wifi => "Wi-Fi",
        Screen::Bluetooth => "Bluetooth",
        Screen::Sync => "Music Sync",
        Screen::Glass => "Liquid Glass",
        Screen::Player => "",
    }
}

pub fn draw(ui: &mut Ui, s: &mut Shell) {
    let (sw, sh) = (ui.w(), ui.h());
    let bg = ui.t.grouped;
    ui.g.rect(Rect::new(0.0, 0.0, sw, sh), 0.0, bg);
    let col = sw.min(ui.t.readable);
    let x = (sw - col) * 0.5 + ui.t.margin;
    let w = col - ui.t.margin * 2.0;
    let nav_y = ui.t.safe_top;
    let large = matches!(s.screen, Screen::Settings | Screen::Sync | Screen::Glass);
    let top = nav_y + if large { ui.t.nav_large } else { ui.t.nav_h } + ui.t.margin;

    ui.g.offset_y = -s.scroll.y;
    if large {
        let (lt, ink) = (ui.t.large_title, ui.t.label);
        let ink = ink.alpha((1.0 - s.scroll.y / 40.0).clamp(0.0, 1.0));
        let block = ui.t.nav_large - ui.t.nav_h - 10.0;
        ui.line(
            Rect::new(x, nav_y + ui.t.nav_h, w, block),
            title_of(s.screen),
            lt,
            ink,
            Align::Left,
        );
    }
    let end = match s.screen {
        Screen::Settings => menu(ui, s, x, top, w),
        Screen::Wifi => wifi(ui, s, x, top, w),
        Screen::Bluetooth => bluetooth(ui, s, x, top, w),
        Screen::Sync => sync_page(ui, s, x, top, w),
        Screen::Glass => glass_page(ui, s, x, top, w),
        Screen::Player => top,
    };
    ui.g.offset_y = 0.0;
    s.scroll
        .set_content(end + ui.t.safe_bottom + ui.t.margin, sh);

    let bar = nav_y + ui.t.nav_h;
    let edge = (s.scroll.y / 24.0).clamp(0.0, 1.0);
    if edge > 0.0 {
        ui.g.scroll_edge(
            Rect::new(0.0, 0.0, sw, bar + 24.0),
            bar - 10.0,
            ui.t.edge_blur,
            bg.alpha(0.8),
            edge * ui.t.edge_opacity,
        );
    }
    ui.hit(Rect::new(0.0, 0.0, sw, bar), Action::Noop);
    let ink = ui.t.label;
    let clock = s.clock.clone();
    ui.status_bar(&clock, &s.status, &s.wifi, ink);
    ui.hits.pop();

    let b = ui.t.nav_button;
    let back = Rect::new(x, nav_y, b, b);
    let threshold = if large { 40.0 } else { 150.0 };
    let inline = ui.toggle_anim(("inline", s.screen as u8), s.scroll.y > threshold);
    if inline > 0.0 {
        let hs = ui.t.headline;
        ui.line(
            Rect::new(x + b + 40.0, nav_y, w - 2.0 * (b + 40.0), b),
            title_of(s.screen),
            hs,
            ink.alpha(inline),
            Align::Center,
        );
    }
    ui.symbol_button(back, "chevron.backward", Action::Back, None);

    if s.screen == Screen::Wifi {
        let k = ui.anim(
            "edit",
            if s.wifi.radio_on { 1.0 } else { 0.0 },
            motion().scale_in,
        );
        if k > 0.01 {
            let label = if s.editing { "Done" } else { "Edit" };
            let st = ui.t.toolbar;
            let pw = (ui.measure(label, st) + 2.0 * 10.0 + 8.0).max(b);
            let pill = Rect::new(x + w - pw, nav_y, pw, b);
            let scale = 0.85 + 0.15 * k;
            let shown = Rect::centered(pill.cx(), pill.cy(), pill.w * scale, pill.h * scale);
            ui.g.opacity = k.clamp(0.0, 1.0);
            let tint = s.editing.then_some(ui.t.blue);
            let r = ui.glass_button(shown, &Action::Edit, false, tint);
            ui.line(
                r,
                label,
                st,
                if tint.is_some() {
                    Color::white(1.0)
                } else {
                    ink
                },
                Align::Center,
            );
            ui.g.opacity = 1.0;
        }
    }
    ui.home_indicator(ink);

    if s.sheet.is_some() {
        sheet(ui, s);
    }
}

fn card(ui: &mut Ui, r: Rect) {
    ui.g.rect(r, ui.t.card_radius, ui.t.card);
    ui.card = Some(r);
}

fn tile(ui: &mut Ui, r: Rect, deb: &str, icon: &str, tint: Color) {
    if ui.i.has_deb(deb) && ui.i.draw_deb(ui.g, deb, r, Color::white(1.0)) {
        return;
    }
    ui.g.squircle(
        r,
        r.w * ui.t.icon_extent,
        tint.mix(Color::white(1.0), 0.28),
        tint,
    );
    ui.icon_w(
        icon,
        r.cx(),
        r.cy(),
        r.w * ui.t.icon_glyph,
        Weight::Semibold,
        Color::white(1.0),
    );
}

fn knob(ui: &mut Ui, k: Rect, press: f32, lens: f32) {
    let p = press.clamp(-0.12, 1.15);
    let pc = press.clamp(0.0, 1.0);
    let scale = 1.0 + (lens - 1.0) * p;
    let r = Rect::centered(k.cx(), k.cy(), k.w * scale, k.h * scale);
    if pc > 0.02 {
        let mut f = ui.face(r, Surface::Lens, false);
        f.shadow.2 *= pc;
        ui.g.glass(r, r.h * 0.5, &f);
    }
    if pc < 0.98 {
        ui.g.shadow(r, r.h * 0.5, 3.0, 1.0, Color::black(0.3 * (1.0 - pc)));
        ui.g.rect(r, r.h * 0.5, Color::white(1.0 - pc));
    }
}

fn toggle(ui: &mut Ui, x: f32, cy: f32, t: f32, press: f32, enabled: bool) -> Rect {
    let r = Rect::new(x, cy - TOGGLE_H * 0.5, TOGGLE_W, TOGGLE_H);
    let a = if enabled { 1.0 } else { 0.5 };
    let track = ui.t.fill_tertiary.mix(ui.t.green, t.clamp(0.0, 1.0));
    ui.g.rect(r, TOGGLE_H * 0.5, track.alpha(a));
    let kx = r.x + KNOB_PAD + TOGGLE_TRAVEL * t.clamp(-0.1, 1.1);
    let k = Rect::new(kx, r.y + KNOB_PAD, KNOB_W, KNOB_H);
    knob(ui, k, if enabled { press } else { 0.0 }, 1.55);
    r
}

fn row_bg(ui: &mut Ui, r: Rect, a: &Action) {
    let k = ui.highlight(a);
    if k <= 0.0 {
        return;
    }
    let c = ui.t.fill_tertiary.alpha(k);
    match ui.card {
        Some(card) => {
            ui.g.push_clip(r);
            ui.g.rect(card, ui.t.card_radius, c);
            ui.g.pop_clip();
        }
        None => ui.g.rect(r, 0.0, c),
    }
}

fn sep(ui: &mut Ui, x: f32, y: f32, w: f32) {
    ui.g.hairline(x, y, w, ui.t.separator);
}

fn header(ui: &mut Ui, x: f32, y: f32, label: &str, spinning: bool) -> f32 {
    let st = ui.t.headline;
    let c = ui.t.secondary;
    let ty = y + ui.t.header_h - ui.t.header_pad - st.line;
    let tw = ui.text(x + ui.t.row_pad, ty, label, st, c);
    if spinning {
        let d = ui.t.spinner_small;
        ui.spinner(
            x + ui.t.row_pad + tw + ui.t.spinner_gap + d * 0.5,
            ty + st.line * 0.5,
            d,
            c,
        );
    }
    y + ui.t.header_h
}

fn footer(ui: &mut Ui, x: f32, y: f32, w: f32, text: &str) -> f32 {
    let pad = ui.t.row_pad;
    let (st, c) = (ui.t.footnote, ui.t.secondary);
    let gap = (ui.t.footer_h - st.line) * 0.5;
    let h = ui.para(x + pad, y + gap, w - pad * 2.0, text, st, c, Align::Left);
    y + (h + gap * 2.0).max(ui.t.footer_h)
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
    let height = 24.0 + 60.0 + 12.0 + ui.t.title2.line + 8.0 + lines.len() as f32 * st.line + 20.0;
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
        Rect::new(x + w * 0.5 - 30.0, y + 24.0, 60.0, 60.0),
        deb,
        icon,
        blue,
    );
    let (t2, ink) = (ui.t.title2, ui.t.label);
    ui.line(
        Rect::new(x, y + 96.0, w, t2.line),
        title,
        t2,
        ink,
        Align::Center,
    );
    let st = ui.t.subheadline;
    let mut ly = y + 96.0 + t2.line + 8.0;
    for (i, l) in h.lines.iter().enumerate() {
        let lw = ui.measure(l, st);
        let lx = x + (w - lw) * 0.5;
        if i == h.link_line {
            let (head, link) = l.split_at(l.find("Learn\u{a0}more...").unwrap_or(l.len()));
            let hw = ui.text(lx, ly, head, st, ink);
            let fade = 1.0 - 0.5 * ui.highlight(&Action::LearnMore);
            let link_w = ui.text(lx + hw, ly, link, st, blue.alpha(fade));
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
    let t = toggle(
        ui,
        r.right() - ui.t.row_pad - TOGGLE_W,
        r.cy(),
        s.toggle_t,
        s.toggle_press.x,
        enabled,
    );
    if enabled {
        let hit = Rect::new(t.x - 8.0, r.y, TOGGLE_W + 8.0 + ui.t.row_pad, r.h);
        ui.hit(hit, a);
        ui.drag(hit, Drag::Toggle);
    }
}

fn menu(ui: &mut Ui, s: &Shell, x: f32, y: f32, w: f32) -> f32 {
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
    let inset = nav_inset(ui);
    sep(ui, x + inset, y + rh, w - inset - ui.t.row_pad);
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
    let y2 = y + rh * 2.0 + SECTION;
    card(ui, Rect::new(x, y2, w, rh * 2.0));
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
    sep(ui, x + inset, y2 + rh, w - inset - ui.t.row_pad);
    let preset = ui.t.glass_preset(s.transparency);
    nav_row(
        ui,
        Rect::new(x, y2 + rh, w, rh),
        "settings.glass",
        "circle.lefthalf.filled",
        ui.t.gray,
        "Liquid Glass",
        preset,
        Action::Go(Screen::Glass),
    );
    y2 + rh * 2.0
}

fn nav_inset(ui: &Ui) -> f32 {
    ui.t.row_pad + 30.0 + ui.t.sep_inset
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
    let inset = nav_inset(ui);
    ui.line(
        Rect::new(r.x + inset, r.y, lw + 2.0, r.h),
        label,
        st,
        ink,
        Align::Left,
    );
    let dx = r.x + inset + lw + 8.0;
    ui.line(
        Rect::new(dx, r.y, (r.right() - pad - 18.0 - dx).max(0.0), r.h),
        detail,
        st,
        sec,
        Align::Right,
    );
    ui.icon_w(
        "chevron.forward",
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
    let k = ui.appear(("wifi-list", s.editing), motion().normal);
    ui.g.opacity = k;
    let end = wifi_list(ui, s, x, y, w);
    ui.g.opacity = 1.0;
    end
}

fn wifi_list(ui: &mut Ui, s: &Shell, x: f32, y: f32, w: f32) -> f32 {
    let rh = ui.t.row_h;
    let pad = ui.t.row_pad;
    let inset = 40.0;
    let y = header(
        ui,
        x,
        y + SECTION - ui.t.header_pad,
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
        return footer(ui, x, y, w, "No other known networks nearby.");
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
            let d = ui.t.spinner;
            ui.spinner(x + 24.0, r.cy(), d, c);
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
    let y = ty + rh;
    if let Some(e) = &s.bt.error {
        return footer(ui, x, y, w, e);
    }
    if !s.bt.powered {
        return y;
    }
    ui.g.opacity = ui.appear("bt-list", motion().normal);
    let end = bt_list(ui, s, x, y, w);
    ui.g.opacity = 1.0;
    end
}

fn bt_list(ui: &mut Ui, s: &Shell, x: f32, y: f32, w: f32) -> f32 {
    let rh = ui.t.row_h;
    let pad = ui.t.row_pad;
    let inset = pad + 28.0 + ui.t.sep_inset;
    let mut y = footer(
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
        y = header(
            ui,
            x,
            y + SECTION - ui.t.header_pad,
            label,
            spin && s.bt.discovering,
        );
        if list.is_empty() {
            y = footer(
                ui,
                x,
                y,
                w,
                "Searching for nearby devices. Put your headphones or speaker in pairing mode.",
            );
            continue;
        }
        card(ui, Rect::new(x, y, w, rh * list.len() as f32));
        for (i, d) in list.iter().enumerate() {
            let r = Rect::new(x, y + i as f32 * rh, w, rh);
            if i > 0 {
                sep(ui, x + inset, r.y, w - inset - pad);
            }
            let a = Action::BtDevice(d.mac.clone());
            row_bg(ui, r, &a);
            ui.hit(r, a);
            let (st, ink, sec, blue) = (ui.t.body, ui.t.label, ui.t.secondary, ui.t.blue);
            ui.icon(bt_icon(&d.icon), x + pad + 14.0, r.cy(), 20.0, ink);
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
                let d = ui.t.spinner;
                ui.spinner(right - d * 0.5, r.cy(), d, sec);
                right -= d + 8.0;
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
                right -= dw + 8.0;
            }
            ui.line(
                Rect::new(x + inset, r.y, right - x - inset, r.h),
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
    let vx = r.x + pad + lw + 8.0;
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
    let mut y = y;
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
    y += SECTION;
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

fn glass_page(ui: &mut Ui, s: &mut Shell, x: f32, y: f32, w: f32) -> f32 {
    let preview = Rect::new(x, y, w, 180.0);
    let radius = ui.t.card_radius;
    ui.g.gradient(preview, radius, ui.t.blue, ui.t.red);
    let (st, ink) = (ui.t.title2, Color::white(0.9));
    for i in 0..5 {
        let line = if i % 2 == 0 {
            "Liquid Glass Liquid Glass"
        } else {
            "Glass Liquid Glass Liquid"
        };
        ui.line(
            Rect::new(x + 16.0, y + 14.0 + i as f32 * 32.0, w - 32.0, 28.0),
            line,
            st,
            ink,
            Align::Left,
        );
    }
    let pane = Rect::centered(preview.cx(), preview.cy() - 22.0, w * 0.62, 64.0);
    ui.glass(pane, 32.0, Surface::Panel, false);
    let label = ui.t.glass_preset(s.transparency);
    let (hs, dark_ink) = (ui.t.headline, ui.t.label);
    ui.line(pane, label, hs, dark_ink, Align::Center);
    let chip = Rect::centered(preview.cx(), preview.bottom() - 36.0, 120.0, 36.0);
    let levels = ui.g.levels(chip);
    s.adapt_tone(levels);
    let tone = ui.anim(
        "tone",
        if s.glass_dark { 1.0 } else { 0.0 },
        motion().normal,
    );
    let mut f = crate::glass::face(
        ui.t,
        s.transparency,
        Surface::Clear,
        chip,
        true,
        Some(levels),
    );
    f.dim *= tone * tone * (3.0 - 2.0 * tone);
    ui.g.glass(chip, 18.0, &f);
    let cs = ui.t.subheadline.weight(Weight::Semibold);
    ui.line(
        chip,
        "Clear",
        cs,
        ui.t.label.mix(Color::white(1.0), tone),
        Align::Center,
    );

    let y = preview.bottom() + SECTION;
    let rh = ui.t.row_h;
    let pad = ui.t.row_pad;
    let block = Rect::new(x, y, w, rh + 20.0);
    card(ui, block);
    let track = Rect::new(x + pad + 14.0, y + 22.0, w - pad * 2.0 - 28.0, 4.0);
    ui.g.rect(track, 2.0, ui.t.fill_tertiary);
    let v = s.transparency;
    ui.g.rect(
        Rect::new(track.x, track.y, track.w * v, 4.0),
        2.0,
        ui.t.blue,
    );
    for i in 0..5 {
        let tx = track.x + track.w * i as f32 / 4.0;
        let c = if (i as f32 / 4.0) <= v {
            Color::white(1.0)
        } else {
            ui.t.secondary
        };
        ui.g.rect(Rect::centered(tx, track.cy(), 2.0, 4.0), 1.0, c);
    }
    let k = Rect::centered(track.x + track.w * v, track.cy(), 28.0, 28.0);
    knob(ui, k, s.glass_press.x, 1.4);
    ui.drag(
        Rect::new(track.x, track.cy() - 22.0, track.w, 44.0),
        Drag::Transparency,
    );
    let (cap, sec) = (ui.t.caption, ui.t.secondary);
    let ly = y + 46.0;
    ui.line(
        Rect::new(x + pad, ly, 120.0, cap.line),
        "Tinted",
        cap,
        sec,
        Align::Left,
    );
    ui.line(
        Rect::new(x + w - pad - 120.0, ly, 120.0, cap.line),
        "Ultra Clear",
        cap,
        sec,
        Align::Right,
    );
    let y = footer(
        ui,
        x,
        block.bottom(),
        w,
        "Choose how transparent Liquid Glass controls and sheets appear.",
    );

    let y = header(ui, x, y + SECTION - ui.t.header_pad, "Presets", false);
    let presets = ui.t.glass_presets.clone();
    card(ui, Rect::new(x, y, w, rh * presets.len() as f32));
    for (i, (name, value)) in presets.iter().enumerate() {
        let r = Rect::new(x, y + i as f32 * rh, w, rh);
        if i > 0 {
            sep(ui, x + ui.t.sep_inset, r.y, w - ui.t.sep_inset - pad);
        }
        let a = Action::GlassPreset(i);
        row_bg(ui, r, &a);
        let (body, ink, blue) = (ui.t.body, ui.t.label, ui.t.blue);
        ui.line(
            Rect::new(x + pad, r.y, w - pad * 2.0 - 30.0, rh),
            name,
            body,
            ink,
            Align::Left,
        );
        let on = ui.toggle_anim(("preset", i), (s.transparency - value).abs() < 0.01);
        if on > 0.0 {
            ui.icon_w(
                "checkmark",
                r.right() - pad - 8.0,
                r.cy(),
                15.0,
                Weight::Semibold,
                blue.alpha(on),
            );
        }
        ui.hit(r, a);
    }
    y + rh * presets.len() as f32
}

fn sheet(ui: &mut Ui, s: &mut Shell) {
    let Some(sheet) = s.sheet.clone() else { return };
    let (sw, sh) = (ui.w(), ui.h());
    ui.hits.clear();
    ui.drags.clear();
    let t = s.sheet_t.clamp(0.0, 1.0);
    let fade = t * (1.0 - (s.sheet_drag / sh).clamp(0.0, 1.0));
    ui.g.rect(Rect::new(0.0, 0.0, sw, sh), 0.0, ui.t.overlay.alpha(fade));
    ui.hit(Rect::new(0.0, 0.0, sw, sh), Action::CloseSheet);
    let rest = ui.t.sheet_top;
    let top = rest + s.sheet_offset(sh - rest);
    let radius = ui.t.sheet_large_radius;
    let r = Rect::new(0.0, top, sw, sh - rest + radius);
    ui.g.shadow(r, radius, 48.0, 8.0, Color::black(0.25 * fade));
    ui.g.rect(r, radius, ui.t.grouped);
    ui.hit(r, Action::Noop);
    let (gw, gh, gt) = ui.t.grabber_size;
    ui.g.rect(
        Rect::new(sw * 0.5 - gw * 0.5, top + gt, gw, gh),
        gh * 0.5,
        ui.t.grabber,
    );
    let col = sw.min(ui.t.readable);
    let x = (sw - col) * 0.5 + ui.t.margin;
    let w = col - ui.t.margin * 2.0;
    let b = ui.t.nav_button;
    let close = Rect::new(x, top + ui.t.sheet_pad, b, b);
    ui.symbol_button(close, "xmark", Action::CloseSheet, None);
    let ink = ui.t.label;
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
    let y = close.y + ui.t.nav_h + ui.t.sheet_pad;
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
            let by = y + rh * rows.len() as f32 + SECTION;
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
            let by = y + rh * 2.0 + SECTION;
            action_row(
                ui,
                Rect::new(x, by, w, rh),
                if d.connected { "Disconnect" } else { "Connect" },
                ui.t.blue,
                Action::BtDevice(mac.clone()),
            );
            action_row(
                ui,
                Rect::new(x, by + rh + SECTION, w, rh),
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
            let ready = !hidden || !s.form.fields[0].trim().is_empty();
            let blue = ui.t.blue;
            ui.g.opacity = if ready { 1.0 } else { 0.3 };
            ui.symbol_button(ok, "checkmark", Action::Submit, Some(blue));
            ui.g.opacity = 1.0;
            let fields: &[(usize, &str)] = if hidden {
                &[(0, "Name"), (1, "Password")]
            } else {
                &[(1, "Password")]
            };
            let mut fy = y;
            for (idx, label) in fields {
                let (ls, sec) = (ui.t.subheadline, ui.t.secondary);
                ui.text(x + 4.0, fy, label, ls, sec);
                fy += ls.line + 8.0;
                let rr = Rect::new(x, fy, w, 44.0);
                let focused = s.form.focus == *idx;
                let k = ui.anim(
                    ("field", *idx),
                    if focused { 1.0 } else { 0.0 },
                    motion().micro,
                );
                let fr = ui.t.field_radius;
                ui.g.rect(rr, fr, ui.t.card);
                ui.g.stroke(rr, fr, 0.5 + 1.5 * k, ui.t.separator.mix(blue, k));
                ui.hit(rr, Action::Field(*idx));
                let st = ui.t.body;
                let raw = &s.form.fields[*idx];
                let shown = if *idx == 1 && !s.form.reveal {
                    "•".repeat(raw.chars().count())
                } else {
                    raw.clone()
                };
                let mut right = rr.right() - 12.0;
                if *idx == 1 {
                    let e = Rect::centered(right - 10.0, rr.cy(), 20.0, 20.0);
                    let icon = if s.form.reveal { "eye.slash" } else { "eye" };
                    ui.icon(icon, e.cx(), e.cy(), 18.0, sec);
                    ui.hit(Rect::centered(e.cx(), e.cy(), 36.0, 44.0), Action::Reveal);
                    right -= 32.0;
                }
                if focused && !raw.is_empty() {
                    let c = Rect::centered(right - 9.0, rr.cy(), 18.0, 18.0);
                    let ter = ui.t.tertiary;
                    ui.icon("xmark.circle.fill", c.cx(), c.cy(), 17.0, ter);
                    ui.hit(
                        Rect::centered(c.cx(), c.cy(), 32.0, 44.0),
                        Action::ClearField(*idx),
                    );
                    right -= 28.0;
                }
                let fx = x + 12.0;
                let fw = right - fx;
                let tw = ui.measure(&shown, st);
                let shift = (tw - fw + 4.0).max(0.0);
                ui.g.push_clip(Rect::new(fx, rr.y, fw, rr.h));
                if shown.is_empty() {
                    let ter = ui.t.tertiary;
                    let hint = if *idx == 0 {
                        "Network name"
                    } else {
                        "Password"
                    };
                    ui.text(fx, rr.cy() - st.line * 0.5, hint, st, ter);
                } else {
                    ui.text(fx - shift, rr.cy() - st.line * 0.5, &shown, st, ink);
                }
                if focused && (ui.time * 1.9) as i32 % 2 == 0 {
                    ui.g.rect(
                        Rect::new(fx - shift + tw + 1.0, rr.cy() - 11.0, 2.0, 22.0),
                        1.0,
                        blue,
                    );
                }
                ui.g.pop_clip();
                fy += 44.0 + 16.0;
            }
            let msg = if hidden {
                "Enter the name and password of the network you want to join.".to_string()
            } else {
                format!("Enter the password for “{ssid}”.")
            };
            let (cap, sec) = (ui.t.caption, ui.t.secondary);
            ui.para(x + 4.0, fy - 8.0, w - 8.0, &msg, cap, sec, Align::Left);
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
        Rect::new(r.x + ui.t.row_pad, r.y, r.w - ui.t.row_pad * 2.0, r.h),
        label,
        st,
        c,
        Align::Left,
    );
    ui.hit(r, a);
}

fn keyboard(ui: &mut Ui, s: &Shell) {
    let (sw, sh) = (ui.w(), ui.h());
    let kh = 42.0;
    let gap = 6.0;
    let total = 12.0 + 4.0 * kh + 3.0 * gap + 4.0 + ui.t.safe_bottom;
    let top = sh - total * s.keyboard_t;
    let area = Rect::new(0.0, top, sw, total);
    ui.g.scroll_edge(area, total, 20.0, ui.t.chrome, 1.0);
    ui.g.rect(area, 0.0, ui.t.fill_tertiary);
    ui.hit(area, Action::Noop);
    let width = sw.min(ui.t.readable);
    let left = (sw - width) * 0.5;
    let kw = width / 10.0;
    let rows: [&str; 3] = if s.form.symbols {
        ["1234567890", "-/:;()$&@\"", ".,?!'#_"]
    } else {
        ["qwertyuiop", "asdfghjkl", "zxcvbnm"]
    };
    let ink = ui.t.label;
    let st = Style::new(23.0, Weight::Regular);
    let special_fill = Color::hex(0xacb1c0);
    let key = |ui: &mut Ui, r: Rect, k: Key, fill: Color| {
        let a = Action::Key(k);
        let kr = Rect::new(r.x + 3.0, r.y, r.w - 6.0, r.h);
        ui.g.rect(kr.offset(0.0, 1.0), 5.0, Color::black(0.35));
        let h = ui.highlight(&a);
        let pressed = if fill == Color::white(1.0) {
            special_fill
        } else {
            Color::white(1.0)
        };
        ui.g.rect(kr, 5.0, fill.mix(pressed, h));
        ui.hit(Rect::new(r.x, r.y - gap * 0.5, r.w, r.h + gap), a);
        kr
    };
    let mut popup = None;
    for (ri, row) in rows.iter().enumerate() {
        let y = top + 12.0 + ri as f32 * (kh + gap);
        let n = row.chars().count() as f32;
        let x0 = left + (10.0 - n) * kw * 0.5;
        for (ci, c) in row.chars().enumerate() {
            let r = key(
                ui,
                Rect::new(x0 + ci as f32 * kw, y, kw, kh),
                Key::Char(c),
                Color::white(1.0),
            );
            let label = if s.form.shift {
                c.to_ascii_uppercase()
            } else {
                c
            };
            ui.line(r, &label.to_string(), st, ink, Align::Center);
            if ui.is_pressed(&Action::Key(Key::Char(c))) {
                popup = Some((r, label));
            }
        }
        if ri == 2 {
            if !s.form.symbols {
                let fill = if s.form.shift {
                    Color::white(1.0)
                } else {
                    special_fill
                };
                let r = key(ui, Rect::new(left, y, kw * 1.4, kh), Key::Shift, fill);
                let icon = if s.form.shift { "shift.fill" } else { "shift" };
                ui.icon(icon, r.cx(), r.cy(), 18.0, ink);
            }
            let r = key(
                ui,
                Rect::new(left + kw * 8.6, y, kw * 1.4, kh),
                Key::Back,
                special_fill,
            );
            let icon = if ui.is_pressed(&Action::Key(Key::Back)) {
                "delete.left.fill"
            } else {
                "delete.left"
            };
            ui.icon(icon, r.cx(), r.cy(), 20.0, ink);
        }
    }
    let y = top + 12.0 + 3.0 * (kh + gap);
    let small = Style::new(16.0, Weight::Regular);
    let r = key(
        ui,
        Rect::new(left, y, kw * 2.0, kh),
        Key::Mode,
        special_fill,
    );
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
        Color::white(1.0),
    );
    ui.line(r, "space", small, ink, Align::Center);
    let blue = ui.t.blue;
    let r = key(
        ui,
        Rect::new(left + kw * 7.5, y, kw * 2.5, kh),
        Key::Enter,
        blue,
    );
    ui.line(
        r,
        if s.form.focus == 0 { "next" } else { "join" },
        small,
        Color::white(1.0),
        Align::Center,
    );
    if let Some((r, c)) = popup {
        let p = Rect::new(
            (r.cx() - 26.0).clamp(2.0, sw - 54.0),
            r.y - 58.0,
            52.0,
            56.0,
        );
        ui.g.shadow(p, 10.0, 8.0, 2.0, Color::black(0.2));
        ui.g.rect(p, 10.0, Color::white(1.0));
        ui.line(
            p,
            &c.to_string(),
            Style::new(32.0, Weight::Regular),
            ink,
            Align::Center,
        );
    }
}
