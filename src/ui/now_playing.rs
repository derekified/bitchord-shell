use super::{Action, Drag, Panel, Screen, Ui};
use crate::anim::motion;
use crate::font::{Align, Style, Weight};
use crate::gfx::TexId;
use crate::glass::Surface;
use crate::player::library::Track;
use crate::player::{Repeat, Sleep};
use crate::shell::{Sheet, Shell};
use crate::theme::{Color, Rect};
use std::time::Instant;

const GUTTER: f32 = 30.0;
const MAX_W: f32 = 560.0;
const THUMB: f32 = 54.0;
pub const QUEUE_ROW: f32 = 56.0;

const TITLE: Style = Style {
    size: 20.0,
    line: 25.0,
    tracking: -0.2,
    weight: Weight::Bold,
};
const ARTIST: Style = Style {
    size: 20.0,
    line: 25.0,
    tracking: -0.2,
    weight: Weight::Medium,
};
const TITLE_M: Style = Style {
    size: 16.0,
    line: 21.0,
    tracking: 0.05,
    weight: Weight::Semibold,
};
const BODY_M: Style = Style {
    size: 14.0,
    line: 19.0,
    tracking: 0.3,
    weight: Weight::Regular,
};
const LABEL_M: Style = Style {
    size: 12.0,
    line: 16.0,
    tracking: 0.25,
    weight: Weight::Semibold,
};
const LABEL_S: Style = Style {
    size: 11.0,
    line: 14.0,
    tracking: 0.3,
    weight: Weight::Semibold,
};
const LYRIC: Style = Style {
    size: 32.0,
    line: 39.0,
    tracking: -0.3,
    weight: Weight::Bold,
};

fn w(a: f32) -> Color {
    Color::white(a)
}

pub fn clock(t: f64) -> String {
    let s = t.max(0.0).round() as u64;
    format!("{}:{:02}", s / 60, s % 60)
}

fn thumb(ui: &mut Ui, s: &mut Shell, idx: usize) -> Option<TexId> {
    let t = &s.player.tracks[idx];
    if let Some(v) = s.thumbs.get(&t.path) {
        return *v;
    }
    let tex = t
        .art
        .as_ref()
        .and_then(|b| image::load_from_memory(b).ok())
        .map(|img| {
            let px = (48.0 * ui.g.scale).ceil() as u32;
            ui.g.upload(&img.thumbnail(px, px).to_rgba8())
        });
    let path = t.path.clone();
    s.thumbs.insert(path, tex);
    tex
}

fn cover(ui: &mut Ui, tex: Option<TexId>, r: Rect, radius: f32) {
    match tex {
        Some(t) => ui.g.image(t, r, radius, 1.0),
        None => {
            ui.g.rect(r, radius, w(0.1));
            ui.icon("music.note", r.cx(), r.cy(), r.w * 0.4, w(0.5));
        }
    }
}

pub fn draw(ui: &mut Ui, s: &mut Shell) {
    let (sw, sh) = (ui.w(), ui.h());
    let track = s.player.current().cloned();
    let art = track
        .as_ref()
        .and_then(|t| s.art.get(&t.path))
        .and_then(|a| a.as_ref())
        .map(|a| (a.cover, a.blur));
    ui.g.rect(Rect::new(0.0, 0.0, sw, sh), 0.0, Color::hex(0x121212));
    let fade = s.track_fade.value;
    if let Some((_, blur)) = art {
        ui.g.image(blur, Rect::new(0.0, 0.0, sw, sh), 0.0, 1.0);
        ui.g.gradient(
            Rect::new(0.0, 0.0, sw, sh),
            0.0,
            Color::black(0.34),
            Color::black(0.64),
        );
    }

    let col_w = sw.min(MAX_W);
    let x0 = (sw - col_w) * 0.5 + GUTTER;
    let cw = col_w - GUTTER * 2.0;
    let top = ui.t.status_h;

    let deck_h = 300.0f32.min(sh * 0.42);
    let deck_y = sh - 24.0 - deck_h;
    let credits_y = deck_y - 92.0;

    let t = s.panel_t;
    if let Some((c, _)) = art {
        if t < 1.0 {
            let full = Rect::new(0.0, 0.0, sw, (credits_y + 60.0).max(sw * 0.9));
            ui.g.image_fade(
                c,
                full.offset(s.swipe.x * 0.5, 0.0),
                0.38,
                (1.0 - t) * (0.4 + 0.6 * fade),
            );
            ui.g.gradient(
                Rect::new(0.0, 0.0, sw, top + 70.0),
                0.0,
                Color::black(0.35 * (1.0 - t)),
                Color::black(0.0),
            );
        }
    } else if t < 1.0 {
        let side = (credits_y - top - 70.0).min(cw).max(80.0) * s.art_scale;
        let r = Rect::centered(
            sw * 0.5,
            top + 50.0 + (credits_y - top - 60.0) * 0.5,
            side,
            side,
        );
        ui.g.opacity = 1.0 - t;
        cover(ui, None, r, 12.0);
        ui.g.opacity = 1.0;
    }

    ui.g.rect(Rect::centered(sw * 0.5, top + 8.0, 36.0, 5.0), 2.5, w(0.45));
    ui.hit(
        Rect::new(sw * 0.5 - 60.0, top, 120.0, 40.0),
        Action::Library,
    );
    if t < 1.0 && track.is_some() {
        ui.g.opacity = 1.0 - t;
        let from = format!("Playing from {}", s.player.source);
        ui.line(
            Rect::new(x0, top + 16.0, cw, 16.0),
            &from,
            LABEL_M,
            w(0.8),
            Align::Center,
        );
        ui.g.opacity = 1.0;
    }

    let header_y = top + 24.0;
    let open_credits = Rect::new(x0, credits_y, cw, 56.0);
    let closed_credits = Rect::new(x0 + THUMB + 12.0, header_y, cw - THUMB - 12.0, THUMB);
    let credits = open_credits.lerp(closed_credits, t);
    if t > 0.0 {
        let thumb_r = Rect::new(x0, header_y, THUMB, THUMB);
        ui.g.opacity = t;
        cover(ui, art.map(|a| a.0), thumb_r, 8.0);
        ui.g.opacity = 1.0;
        ui.hit(thumb_r, Action::Panel(Panel::Art));
    }
    ui.g.opacity = 0.3 + 0.7 * fade;
    draw_credits(ui, s, track.as_ref(), credits.offset(s.swipe.x, 0.0), t);
    ui.g.opacity = 1.0;

    if t > 0.0 {
        let area = Rect::new(
            x0,
            header_y + THUMB + 16.0,
            cw,
            deck_y - (header_y + THUMB + 16.0) - 8.0,
        );
        let swap = ui.appear(("panel", s.shown_panel as u8), motion().fast);
        ui.g.opacity = t * swap;
        let area = area.offset(0.0, 24.0 * (1.0 - t) + 8.0 * (1.0 - swap));
        match s.shown_panel {
            Panel::Lyrics => draw_lyrics(ui, s, area),
            Panel::Queue => draw_queue(ui, s, area),
            Panel::Art => {}
        }
        ui.g.opacity = 1.0;
    }
    if t < 1.0 {
        ui.g.opacity = 1.0 - t;
        draw_lyric_strip(ui, s, Rect::new(x0, credits_y + 62.0, cw, 28.0));
        ui.g.opacity = 1.0;
    }

    draw_deck(ui, s, track.as_ref(), Rect::new(x0, deck_y, cw, deck_h));

    let clock = s.clock.clone();
    ui.status_bar(&clock, &s.status, &s.wifi, w(1.0));
    ui.home_indicator(w(0.8));

    if s.sheet.is_some() {
        draw_sheet(ui, s);
    }
}

fn disc(ui: &mut Ui, cx: f32, cy: f32, icon: &str, active: bool, a: Action) {
    let on = ui.toggle_anim(("disc", icon.split('.').next()), active);
    let p = ui.press_of(&a);
    let k = 1.0 - 0.12 * p;
    ui.g.circle(cx, cy, 34.0 * k, w(0.18 + 0.16 * on.max(p.clamp(0.0, 1.0))));
    ui.icon_w(icon, cx, cy, 16.0 * k, Weight::Semibold, w(1.0));
    ui.hit(Rect::centered(cx, cy, 42.0, 44.0), a);
}

fn draw_credits(ui: &mut Ui, s: &Shell, track: Option<&Track>, r: Rect, t: f32) {
    let (title, artist) = match track {
        Some(tr) => (tr.title.as_str(), tr.artist.as_str()),
        None if s.player.loading => ("Loading library…", ""),
        None => ("No music yet", "Add songs to your library"),
    };
    let more_x = r.right() - 17.0;
    let star_x = more_x - 42.0;
    let text_w = if track.is_some() {
        star_x - 27.0 - r.x
    } else {
        more_x - 27.0 - r.x
    };
    let size = 20.0 - 2.0 * t;
    let ts = Style {
        size,
        line: size * 1.25,
        ..TITLE
    };
    let ars = Style {
        size,
        line: size * 1.25,
        ..ARTIST
    };
    let y = r.cy() - ts.line;
    ui.line(
        Rect::new(r.x, y, text_w, ts.line),
        title,
        ts,
        w(1.0),
        Align::Left,
    );
    ui.line(
        Rect::new(r.x, y + ts.line, text_w, ars.line),
        artist,
        ars,
        w(0.55),
        Align::Left,
    );
    ui.hit(
        Rect::new(r.x, r.y, text_w, r.h),
        if track.is_some() {
            Action::OpenArtist
        } else {
            Action::Go(Screen::Sync)
        },
    );
    if track.is_some() {
        let liked = s.player.is_liked();
        disc(
            ui,
            star_x,
            r.cy(),
            if liked { "star.fill" } else { "star" },
            liked,
            Action::Like,
        );
    }
    disc(ui, more_x, r.cy(), "ellipsis", false, Action::Menu);
}

fn draw_lyric_strip(ui: &mut Ui, s: &Shell, r: Rect) {
    let p = &s.player;
    if p.current().is_none() {
        if !p.loading {
            ui.line(
                r,
                "Tap here to set up music sync",
                TITLE_M,
                w(0.7),
                Align::Left,
            );
            ui.hit(r, Action::Go(Screen::Sync));
        }
        return;
    }
    let text = if let Some(e) = &p.error {
        e.clone()
    } else if p.lyrics_loading {
        "Getting the lyrics".into()
    } else if p.lyrics.lines.is_empty() {
        "No lyrics for this track".into()
    } else if !p.lyrics.synced {
        p.lyrics.lines[0].text.clone()
    } else {
        match p.lyric_index() {
            Some(i) => p.lyrics.lines[i].text.clone(),
            None => "The song is starting".into(),
        }
    };
    let st = Style {
        size: 16.0,
        line: 21.0,
        tracking: 0.0,
        weight: Weight::Semibold,
    };
    let shown = ui.f.ellipsize(ui.g, &text, st, r.w - 18.0);
    let tw = ui.measure(&shown, st);
    let base = ui.g.opacity;
    let k = ui.appear(("strip", &text), motion().normal);
    ui.g.opacity = base * k;
    let r = r.offset(0.0, 6.0 * (1.0 - k));
    ui.line(
        Rect::new(r.x, r.y, r.w - 18.0, r.h),
        &shown,
        st,
        w(0.85),
        Align::Left,
    );
    ui.icon_w(
        "chevron.right",
        r.x + tw + 11.0,
        r.cy(),
        10.0,
        Weight::Semibold,
        w(0.6),
    );
    ui.g.opacity = base;
    ui.hit(r, Action::Panel(Panel::Lyrics));
}

fn slider(ui: &mut Ui, r: Rect, value: f32, thick: f32, active: f32, inactive: f32) {
    let bar = Rect::new(r.x, r.cy() - thick * 0.5, r.w, thick);
    ui.g.rect(bar, thick * 0.5, w(inactive));
    let fw = bar.w * value.clamp(0.0, 1.0);
    if fw > 0.5 {
        ui.g.push_clip(Rect::new(bar.x - 1.0, bar.y - 1.0, fw + 1.0, bar.h + 2.0));
        ui.g.rect(bar, thick * 0.5, w(active));
        ui.g.pop_clip();
    }
}

fn draw_deck(ui: &mut Ui, s: &Shell, track: Option<&Track>, r: Rect) {
    let p = &s.player;
    let dur = track.map_or(0.0, |t| t.duration);
    let pos = match s.scrub {
        Some(v) => v as f64 * dur,
        None => p.position(),
    };
    let frac = if dur > 0.0 { (pos / dur) as f32 } else { 0.0 };
    let scrub = Rect::new(r.x, r.y, r.w, 24.0);
    let thick = 7.0 + 5.0 * ui.toggle_anim("scrub", s.scrub.is_some());
    slider(ui, scrub, frac, thick, 0.92, 0.26);
    if track.is_some() {
        ui.drag(Rect::new(r.x, r.y - 6.0, r.w, 36.0), Drag::Scrub);
    }
    let ty = r.y + 22.0;
    ui.line(
        Rect::new(r.x, ty, 80.0, 16.0),
        &clock(pos),
        LABEL_M,
        w(0.55),
        Align::Left,
    );
    ui.line(
        Rect::new(r.right() - 80.0, ty, 80.0, 16.0),
        &format!("-{}", clock(dur - pos)),
        LABEL_M,
        w(0.55),
        Align::Right,
    );
    if let Some(q) = track.and_then(|t| t.quality()) {
        let tw = ui.measure(q, LABEL_S);
        let bw = tw + 30.0;
        let b = Rect::centered(r.cx(), ty + 8.0, bw, 18.0);
        ui.g.rect(b, 5.0, w(0.12));
        ui.icon("waveform", b.x + 11.0, b.cy(), 11.0, w(0.75));
        ui.line(
            Rect::new(b.x + 21.0, b.y, tw + 2.0, b.h),
            q,
            LABEL_S,
            w(0.75),
            Align::Left,
        );
        ui.hit(b, Action::SongInfo);
    }

    let bottom = r.bottom();
    let caption_y = bottom - 14.0;
    let actions_y = caption_y - 48.0;
    let vol_y = actions_y - 34.0;
    let transport_cy = (ty + 16.0 + vol_y) * 0.5;
    let k = ((vol_y - ty - 16.0) / 110.0).clamp(0.6, 1.0);

    let enabled = if track.is_some() { 1.0 } else { 0.35 };
    let play_icon = if p.audio.playing {
        "pause.fill"
    } else {
        "play.fill"
    };
    let spread = r.w * 0.34;
    for (cx, icon, size, a) in [
        (r.cx() - spread, "backward.fill", 44.0, Action::Previous),
        (r.cx(), play_icon, 50.0, Action::PlayPause),
        (r.cx() + spread, "forward.fill", 44.0, Action::Next),
    ] {
        let pr = ui.press_of(&a);
        let mut sz = size * k * (1.0 - 0.12 * pr);
        if pr > 0.01 {
            ui.g.circle(
                cx,
                transport_cy,
                72.0 * k * (0.8 + 0.2 * pr),
                w(0.12 * pr.clamp(0.0, 1.0)),
            );
        }
        if a == Action::PlayPause {
            let pop = ui.appear(("play", icon), motion().scale_in);
            sz *= 0.85 + 0.15 * pop;
        }
        ui.icon(icon, cx, transport_cy, sz, w(enabled));
        ui.hit(Rect::centered(cx, transport_cy, 84.0, 80.0 * k), a);
    }

    let vol = p.audio.volume;
    let vcy = vol_y + 12.0;
    ui.icon(
        if vol <= 0.001 {
            "speaker.slash.fill"
        } else {
            "speaker.fill"
        },
        r.x + 9.0,
        vcy,
        14.0,
        w(0.6),
    );
    ui.icon("speaker.wave.3.fill", r.right() - 10.0, vcy, 18.0, w(0.6));
    let vr = Rect::new(r.x + 30.0, vol_y, r.w - 60.0, 24.0);
    let thick = 6.0 + 4.0 * ui.toggle_anim("volume", s.dragging_volume);
    slider(ui, vr, vol, thick, 0.92, 0.26);
    ui.drag(Rect::new(vr.x, vol_y - 4.0, vr.w, 32.0), Drag::Volume);

    let inset = ((r.w - 132.0) / 4.0).max(0.0);
    let acy = actions_y + 22.0;
    let lx = r.x + inset + 22.0;
    let qx = r.right() - inset - 22.0;
    bottom_glyph(
        ui,
        lx,
        acy,
        "quote.bubble",
        s.panel == Panel::Lyrics,
        Action::Panel(Panel::Lyrics),
    );
    let (out_icon, out_name) = output_label(s);
    bottom_glyph(
        ui,
        r.cx(),
        acy,
        out_icon,
        s.sheet == Some(Sheet::Output),
        Action::Output,
    );
    bottom_glyph(
        ui,
        qx,
        acy,
        "list.bullet",
        s.panel == Panel::Queue,
        Action::Panel(Panel::Queue),
    );
    let badge = match p.repeat {
        Repeat::One => Some("repeat.1"),
        _ if p.shuffle => Some("shuffle"),
        Repeat::All => Some("repeat"),
        _ if p.autoplay => Some("infinity"),
        _ => None,
    };
    if let Some(b) = badge {
        let (bx, by) = (qx + 13.0, acy - 13.0);
        ui.g.circle(bx, by, 17.0, w(0.9));
        ui.icon_w(b, bx, by, 11.0, Weight::Bold, Color::black(0.85));
    }
    ui.line(
        Rect::new(r.x, caption_y, r.w, 14.0),
        &out_name,
        Style::new(11.0, Weight::Medium),
        w(0.55),
        Align::Center,
    );
}

fn bottom_glyph(ui: &mut Ui, cx: f32, cy: f32, icon: &str, on: bool, a: Action) {
    let k = ui.toggle_anim(("glyph", cx as i32), on);
    let pr = ui.highlight(&a);
    if k > 0.0 {
        let side = 35.0 * (0.85 + 0.15 * k);
        ui.g.rect(Rect::centered(cx, cy, side, side), 7.0, w(0.62 * k));
    }
    let ink = w(0.75 - 0.25 * pr).mix(Color::black(0.7), k);
    ui.icon_w(icon, cx, cy, 23.0 - 2.0 * k, Weight::Medium, ink);
    ui.hit(Rect::centered(cx, cy, 48.0, 44.0), a);
}

fn output_label(s: &Shell) -> (&'static str, String) {
    if let Some(d) =
        s.bt.devices
            .iter()
            .find(|d| d.connected && d.icon.starts_with("audio"))
    {
        let icon = if d.icon.contains("card") {
            "hifispeaker.fill"
        } else {
            "headphones"
        };
        return (icon, d.name.clone());
    }
    match s.player.audio.device() {
        Some(d) => ("hifispeaker.fill", d.to_string()),
        None => ("airplay.audio", "This phone".into()),
    }
}

fn draw_lyrics(ui: &mut Ui, s: &mut Shell, r: Rect) {
    let p = &s.player;
    if p.lyrics.lines.is_empty() {
        let msg = if p.lyrics_loading {
            "Getting the lyrics"
        } else {
            "No lyrics for this track"
        };
        ui.line(r, msg, TITLE_M, w(0.6), Align::Center);
        return;
    }
    let current = p.lyric_index();
    let synced = p.lyrics.synced;
    let st = if synced {
        LYRIC
    } else {
        Style {
            size: 26.0,
            line: 33.0,
            ..LYRIC
        }
    };
    let blocks: Vec<Vec<String>> = p
        .lyrics
        .lines
        .iter()
        .map(|l| ui.wrap(&l.text, st, r.w))
        .collect();
    let gap = 22.0;
    let mut ys = Vec::with_capacity(blocks.len());
    let mut y = 0.0;
    for b in &blocks {
        ys.push(y);
        y += b.len() as f32 * st.line + gap;
    }
    s.panel_scroll.set_content(y + r.h * 0.5, r.h);
    if s.lyrics_follow && synced {
        let target = current
            .map_or(0.0, |i| (ys[i] - r.h * 0.18).max(0.0))
            .min(s.panel_scroll.max);
        if s.lyrics_target.is_none() {
            s.snap_lyrics(target);
        }
        s.lyrics_target = Some(target);
        s.panel_scroll.y = s.lyrics_y;
    } else {
        s.lyrics_y = s.panel_scroll.y;
    }
    let off = s.lyrics_y;
    ui.clip(r);
    for (i, b) in blocks.iter().enumerate() {
        let by = r.y + ys[i] - off;
        let bh = b.len() as f32 * st.line;
        if by + bh < r.y || by > r.bottom() {
            continue;
        }
        let alpha = if !synced {
            0.9
        } else if Some(i) == current {
            1.0
        } else if !s.lyrics_follow {
            0.6
        } else {
            0.4
        };
        let alpha = ui.anim(("lyric", i), alpha, motion().normal);
        for (n, l) in b.iter().enumerate() {
            ui.text(r.x, by + n as f32 * st.line, l, st, w(alpha));
        }
        if synced {
            ui.hit(
                Rect::new(r.x, by - 8.0, r.w, bh + 16.0),
                Action::Seek(s.player.lyrics.lines[i].time),
            );
        }
    }
    ui.unclip();
}

fn mode_pill(ui: &mut Ui, r: Rect, icon: &str, on: bool, a: Action) {
    let k = ui.toggle_anim(("mode", r.x as i32), on);
    let pr = ui.press_of(&a);
    let b = Rect::centered(
        r.cx(),
        r.cy(),
        r.w * (1.0 - 0.05 * pr),
        r.h * (1.0 - 0.05 * pr),
    );
    ui.g.rect(b, b.h * 0.5, w(0.14 + 0.62 * k));
    ui.icon_w(
        icon,
        r.cx(),
        r.cy(),
        18.0,
        Weight::Semibold,
        w(0.9).mix(Color::black(0.85), k),
    );
    ui.hit(r, a);
}

fn draw_queue(ui: &mut Ui, s: &mut Shell, r: Rect) {
    let pw = (r.w - 16.0) / 3.0;
    let p = &s.player;
    let rep = if p.repeat == Repeat::One {
        "repeat.1"
    } else {
        "repeat"
    };
    mode_pill(
        ui,
        Rect::new(r.x, r.y + 4.0, pw, 36.0),
        "shuffle",
        p.shuffle,
        Action::Shuffle,
    );
    mode_pill(
        ui,
        Rect::new(r.x + pw + 8.0, r.y + 4.0, pw, 36.0),
        rep,
        p.repeat != Repeat::Off,
        Action::Repeat,
    );
    mode_pill(
        ui,
        Rect::new(r.x + 2.0 * (pw + 8.0), r.y + 4.0, pw, 36.0),
        "infinity",
        p.autoplay,
        Action::Autoplay,
    );

    let hy = r.y + 56.0;
    let start = p.index + 1;
    let count = p.queue.len().saturating_sub(start);
    ui.line(
        Rect::new(r.x, hy, r.w - 60.0, 20.0),
        "Continue Playing",
        TITLE_M,
        w(1.0),
        Align::Left,
    );
    ui.line(
        Rect::new(r.x, hy + 20.0, r.w - 60.0, 19.0),
        &format!("From {}", p.source),
        BODY_M,
        w(0.62),
        Align::Left,
    );
    if count > 0 {
        let c = Rect::new(r.right() - 60.0, hy, 60.0, 39.0);
        ui.line(
            c,
            "Clear",
            BODY_M.weight(Weight::Semibold),
            w(0.85),
            Align::Right,
        );
        ui.hit(c, Action::ClearQueue);
    }
    let list = Rect::new(r.x, hy + 48.0, r.w, (r.bottom() - hy - 48.0).max(0.0));
    if count == 0 {
        let msg = if s.player.autoplay {
            "Similar music will keep playing"
        } else {
            "Queue Is Empty"
        };
        ui.line(
            Rect::new(list.x, list.y, list.w, 60.0),
            msg,
            BODY_M,
            w(0.6),
            Align::Left,
        );
        return;
    }
    s.panel_scroll.set_content(count as f32 * QUEUE_ROW, list.h);
    let off = s.panel_scroll.y;
    ui.clip(list);
    let first = (off / QUEUE_ROW) as usize;
    let last = (((off + list.h) / QUEUE_ROW) as usize + 1).min(count);
    for n in first..last {
        let qi = start + n;
        let ti = s.player.queue[qi];
        let row = Rect::new(
            list.x,
            list.y + n as f32 * QUEUE_ROW - off,
            list.w,
            QUEUE_ROW,
        );
        if s.reorder.is_some_and(|(i, _)| i == qi) {
            ui.g.rect(row, 8.0, w(0.12));
        }
        let tex = thumb(ui, s, ti);
        let tr = &s.player.tracks[ti];
        let (title, artist) = (tr.title.clone(), tr.artist.clone());
        cover(ui, tex, Rect::new(row.x, row.y + 6.0, 44.0, 44.0), 6.0);
        let tw = row.w - 56.0 - 64.0;
        ui.line(
            Rect::new(row.x + 56.0, row.y + 8.0, tw, 21.0),
            &title,
            TITLE_M,
            w(0.92),
            Align::Left,
        );
        ui.line(
            Rect::new(row.x + 56.0, row.y + 29.0, tw, 19.0),
            &artist,
            BODY_M,
            w(0.55),
            Align::Left,
        );
        ui.hit(row, Action::Jump(qi));
        let rm = Rect::new(row.right() - 60.0, row.y, 28.0, row.h);
        ui.icon("xmark", rm.cx(), rm.cy(), 11.0, w(0.4));
        ui.hit(rm, Action::RemoveQueued(qi));
        let handle = Rect::new(row.right() - 30.0, row.y, 30.0, row.h);
        ui.icon("line.3.horizontal", handle.cx(), handle.cy(), 18.0, w(0.4));
        let vis = handle.intersect(list);
        if vis.h > 0.0 {
            ui.drag(vis, Drag::Reorder(qi));
        }
    }
    ui.unclip();
}

fn menu_row(ui: &mut Ui, r: Rect, icon: &str, label: &str, detail: &str, a: Action) {
    let h = ui.highlight(&a);
    if h > 0.0 && a != Action::Noop {
        ui.g.rect(r.inset(2.0), 12.0, w(0.1 * h));
    }
    ui.icon(icon, r.x + 30.0, r.cy(), 18.0, w(0.9));
    let dw = if detail.is_empty() {
        0.0
    } else {
        ui.measure(detail, BODY_M).min(r.w * 0.4) + 8.0
    };
    ui.line(
        Rect::new(r.x + 54.0, r.y, r.w - 74.0 - dw, r.h),
        label,
        TITLE_M.weight(Weight::Medium),
        w(1.0),
        Align::Left,
    );
    if !detail.is_empty() {
        ui.line(
            Rect::new(r.right() - 20.0 - dw, r.y, dw, r.h),
            detail,
            BODY_M,
            w(0.55),
            Align::Right,
        );
    }
    ui.hit(r, a);
}

fn sleep_label(s: Sleep) -> String {
    match s {
        Sleep::Off => String::new(),
        Sleep::EndOfTrack => "After this song".into(),
        Sleep::At(t) => format!(
            "{} min",
            t.saturating_duration_since(Instant::now())
                .as_secs()
                .div_ceil(60)
        ),
    }
}

fn draw_sheet(ui: &mut Ui, s: &mut Shell) {
    let Some(sheet) = s.sheet.clone() else { return };
    let (sw, sh) = (ui.w(), ui.h());
    ui.hits.clear();
    ui.drags.clear();
    ui.g.rect(
        Rect::new(0.0, 0.0, sw, sh),
        0.0,
        ui.t.overlay_dark
            .alpha(s.sheet_t.clamp(0.0, 1.0) * (1.0 - (s.sheet_drag / sh).clamp(0.0, 1.0))),
    );
    ui.hit(Rect::new(0.0, 0.0, sw, sh), Action::CloseSheet);

    let track = s.player.current().cloned();
    let mut rows: Vec<(&str, String, String, Action)> = Vec::new();
    let title;
    match &sheet {
        Sheet::Menu => {
            title = track
                .as_ref()
                .map_or("BitChord".to_string(), |t| t.title.clone());
            if let Some(t) = &track {
                let liked = s.player.is_liked();
                rows.push((
                    if liked { "star.fill" } else { "star" },
                    if liked {
                        "Remove from Liked Music"
                    } else {
                        "Like"
                    }
                    .into(),
                    String::new(),
                    Action::Like,
                ));
                if !t.album.is_empty() {
                    rows.push((
                        "square.stack",
                        "Open album".into(),
                        t.album.clone(),
                        Action::OpenAlbum,
                    ));
                }
                rows.push((
                    "person.crop.circle",
                    "Open artist".into(),
                    t.artist.clone(),
                    Action::OpenArtist,
                ));
                rows.push((
                    "moon.fill",
                    "Sleep timer".into(),
                    sleep_label(s.player.sleep),
                    Action::SleepMenu,
                ));
                rows.push((
                    "clock",
                    "Lyrics offset".into(),
                    format!("{:+.1}s", s.player.lyrics_offset),
                    Action::LyricsOffset,
                ));
                rows.push((
                    "info.circle",
                    "Song Info".into(),
                    String::new(),
                    Action::SongInfo,
                ));
            }
            rows.push((
                "music.note.list",
                "Library".into(),
                format!("{} songs", s.player.tracks.len()),
                Action::Library,
            ));
            rows.push((
                "gearshape",
                "Settings".into(),
                String::new(),
                Action::Go(Screen::Settings),
            ));
        }
        Sheet::Sleep => {
            title = "Sleep timer".into();
            for m in [15, 30, 45, 60] {
                rows.push((
                    "moon.fill",
                    format!("{m} minutes"),
                    String::new(),
                    Action::Sleep(m),
                ));
            }
            rows.push((
                "music.note",
                "After this song".into(),
                String::new(),
                Action::SleepEnd,
            ));
            if s.player.sleep != Sleep::Off {
                rows.push((
                    "xmark",
                    "Turn off timer".into(),
                    String::new(),
                    Action::SleepOff,
                ));
            }
        }
        Sheet::Info => {
            title = "Song Info".into();
            if let Some(t) = &track {
                let ch = if t.channels == 1 {
                    "Mono".to_string()
                } else if t.channels == 2 {
                    "Stereo".into()
                } else {
                    format!("{} ch", t.channels)
                };
                let mut fmt = format!(
                    "{} · {:.1} kHz",
                    t.codec.to_uppercase(),
                    t.sample_rate as f32 / 1000.0
                );
                if t.bits > 0 {
                    fmt.push_str(&format!(" · {}-bit", t.bits));
                }
                rows.push(("music.note", "Title".into(), t.title.clone(), Action::Noop));
                rows.push((
                    "person.crop.circle",
                    "Artist".into(),
                    t.artist.clone(),
                    Action::OpenArtist,
                ));
                if !t.album.is_empty() {
                    rows.push((
                        "square.stack",
                        "Album".into(),
                        t.album.clone(),
                        Action::OpenAlbum,
                    ));
                }
                rows.push(("clock", "Duration".into(), clock(t.duration), Action::Noop));
                rows.push(("waveform", "Audio Pipeline".into(), fmt, Action::Noop));
                rows.push(("hifispeaker.fill", "Channels".into(), ch, Action::Noop));
                let file = t
                    .path
                    .file_name()
                    .map(|f| f.to_string_lossy().into_owned())
                    .unwrap_or_default();
                rows.push(("folder", "File".into(), file, Action::Noop));
            }
        }
        Sheet::Output => {
            title = "Audio output".into();
            let cur = s.player.audio.device().map(str::to_string);
            rows.push((
                "iphone",
                "This phone".into(),
                if cur.is_none() {
                    "Playing here".into()
                } else {
                    String::new()
                },
                Action::OutputDevice(None),
            ));
            for d in s.player.audio.devices() {
                let on = cur.as_deref() == Some(d.as_str());
                rows.push((
                    "hifispeaker.fill",
                    d.clone(),
                    if on {
                        "Playing here".into()
                    } else {
                        String::new()
                    },
                    Action::OutputDevice(Some(d)),
                ));
            }
            for d in
                s.bt.devices
                    .iter()
                    .filter(|d| d.paired || d.icon.starts_with("audio"))
            {
                let busy = s.busy.as_deref() == Some(d.mac.as_str());
                let detail = if busy {
                    "Connecting…"
                } else if d.connected {
                    "Connected"
                } else {
                    ""
                };
                rows.push((
                    "headphones",
                    d.name.clone(),
                    detail.into(),
                    Action::BtDevice(d.mac.clone()),
                ));
            }
            rows.push((
                "bluetooth",
                "Bluetooth settings".into(),
                String::new(),
                Action::Go(Screen::Bluetooth),
            ));
        }
        Sheet::Offset => title = "Lyrics offset".into(),
        Sheet::Library(_) => title = s.library_view().1,
        _ => return,
    }

    let row_h = 50.0;
    let inset = ui.t.sheet_inset;
    let width = (sw - inset * 2.0).min(MAX_W);
    let content_h = match &sheet {
        Sheet::Offset => 150.0,
        Sheet::Library(_) => sh * 0.72,
        _ => rows.len() as f32 * row_h + 16.0,
    };
    let height = (content_h + 64.0).min(sh - ui.t.sheet_top);
    let height = ui.anim("sheet-h", height, motion().normal);
    let y = sh - height - inset + s.sheet_offset(height + inset);
    let r = Rect::new((sw - width) * 0.5, y, width, height);
    let mut f = ui.face(r, Surface::Panel, true);
    f.bottom_radius = Some(ui.t.sheet_bottom);
    f.frost *= s.sheet_t.clamp(0.2, 1.0);
    ui.g.glass(r, ui.t.sheet_radius, &f);
    ui.hit(r, Action::Noop);
    let (gw, gh, gt) = ui.t.grabber_size;
    ui.g.rect(
        Rect::new(r.cx() - gw * 0.5, r.y + gt, gw, gh),
        gh * 0.5,
        ui.t.grabber_dark,
    );
    ui.g.opacity = ui.appear(("sheet", std::mem::discriminant(&sheet)), motion().fast);
    ui.line(
        Rect::new(r.x + 22.0, r.y + 22.0, r.w - 44.0, 26.0),
        &title,
        TITLE,
        w(1.0),
        Align::Left,
    );
    let body = Rect::new(r.x, r.y + 58.0, r.w, r.h - 70.0);

    match sheet {
        Sheet::Offset => {
            let v = format!("{:+.1}s", s.player.lyrics_offset);
            ui.line(
                Rect::new(body.x, body.y, body.w, 40.0),
                &v,
                Style::new(30.0, Weight::Bold),
                w(1.0),
                Align::Center,
            );
            ui.line(
                Rect::new(body.x, body.y + 42.0, body.w, 20.0),
                "Positive values show lyrics later",
                BODY_M,
                w(0.6),
                Align::Center,
            );
            let by = body.y + 80.0;
            let bw = (body.w - 60.0) / 3.0;
            for (i, (label, ms)) in [("−0.1s", -100), ("Reset", 0), ("+0.1s", 100)]
                .into_iter()
                .enumerate()
            {
                let b = Rect::new(body.x + 20.0 + i as f32 * (bw + 10.0), by, bw, 40.0);
                let h = ui.highlight(&Action::OffsetBy(ms));
                ui.g.rect(b, 20.0, w(0.14 + 0.12 * h));
                ui.line(b, label, TITLE_M, w(1.0), Align::Center);
                ui.hit(b, Action::OffsetBy(ms));
            }
        }
        Sheet::Library(_) => {
            let (list, _) = s.library_view();
            if list.is_empty() {
                ui.line(
                    Rect::new(body.x, body.y, body.w, 60.0),
                    "No songs in your library",
                    BODY_M,
                    w(0.6),
                    Align::Center,
                );
                ui.g.opacity = 1.0;
                return;
            }
            s.sheet_scroll
                .set_content(list.len() as f32 * QUEUE_ROW, body.h);
            let off = s.sheet_scroll.y;
            ui.clip(body);
            let first = (off / QUEUE_ROW) as usize;
            let last = (((off + body.h) / QUEUE_ROW) as usize + 1).min(list.len());
            let cur = s.player.queue.get(s.player.index).copied();
            for (n, &ti) in list.iter().enumerate().take(last).skip(first) {
                let row = Rect::new(
                    body.x + 20.0,
                    body.y + n as f32 * QUEUE_ROW - off,
                    body.w - 40.0,
                    QUEUE_ROW,
                );
                let tex = thumb(ui, s, ti);
                let tr = &s.player.tracks[ti];
                let (t, a) = (tr.title.clone(), tr.artist.clone());
                cover(ui, tex, Rect::new(row.x, row.y + 6.0, 44.0, 44.0), 6.0);
                let tw = row.w - 56.0 - 40.0;
                ui.line(
                    Rect::new(row.x + 56.0, row.y + 8.0, tw, 21.0),
                    &t,
                    TITLE_M,
                    w(if cur == Some(ti) { 1.0 } else { 0.9 }),
                    Align::Left,
                );
                ui.line(
                    Rect::new(row.x + 56.0, row.y + 29.0, tw, 19.0),
                    &a,
                    BODY_M,
                    w(0.55),
                    Align::Left,
                );
                ui.hit(row, Action::PlayLibrary(ti));
                let add = Rect::new(row.right() - 36.0, row.y, 36.0, row.h);
                ui.icon("text.badge.plus", add.cx(), add.cy(), 18.0, w(0.6));
                ui.hit(add, Action::PlayNext(ti));
            }
            ui.unclip();
        }
        _ => {
            s.sheet_scroll
                .set_content(rows.len() as f32 * row_h, body.h);
            let off = s.sheet_scroll.y;
            ui.clip(body);
            for (i, (icon, label, detail, a)) in rows.into_iter().enumerate() {
                let row = Rect::new(body.x, body.y + i as f32 * row_h - off, body.w, row_h);
                menu_row(ui, row, icon, &label, &detail, a);
            }
            ui.unclip();
        }
    }
    ui.g.opacity = 1.0;
}
