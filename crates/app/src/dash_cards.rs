//! The dashboard's cards, each built from the app's latest numbers.

use std::time::Instant;

use gpui_kit::component::{ActiveTheme as _, StyledExt as _, h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use rustium_engine::DownloadState;

use crate::app::RustiumApp;
use crate::breakdown::{self, SERIES, Series};
use crate::charts::{self, Bars, LOOK_BACK, StepLine};
use crate::dash_parts::{card, card_shadows, figure, note, remark, share_row, stack, title};
use crate::dashboard::Range;
use crate::heat::{self, Heat};
use crate::icons::Glyph;
use crate::plot::Ink;
use crate::stats::{HISTORY, Overall};
use crate::{format, orb, palette, ridge, theme};

const TOP: Pixels = px(276.);
const MIDDLE: Pixels = px(224.);
const FOOT: Pixels = px(264.);

/// A chart fills whatever the card's heading leaves.
fn chart(el: impl IntoElement) -> Div {
    div().flex_1().min_h_0().child(el)
}

pub fn progress(o: &Overall, level: f32, moving: bool, ink: Ink, cx: &App) -> Div {
    let (state, detail) = if o.active > 0 {
        let left = match o.eta_secs() {
            Some(eta) => format!("{} left", format::duration(eta)),
            None if o.total == 0 => "Working out the size".to_string(),
            None => "Waiting for data".to_string(),
        };
        (format::progress(o.done, Some(o.total)), left)
    } else if level >= 1.0 {
        ("Everything is finished".to_string(), "Nothing left to download".to_string())
    } else {
        ("Nothing running".to_string(), "Start a download to fill it".to_string())
    };
    // The glass tints its card: violet from below, pink from above.
    let wash = |color: Hsla, y: f32| BoxShadow {
        color: color.opacity(if ink.dark { 0.13 } else { 0.07 }),
        offset: point(px(0.), px(y)),
        blur_radius: px(26.),
        spread_radius: px(0.),
        inset: true,
    };
    let mut shadows = card_shadows(ink.dark);
    shadows.extend([wash(palette::download_ramp()[4], -12.), wash(palette::spark_pink(), 8.)]);
    card(cx)
        .h(TOP)
        .items_center()
        .shadow(shadows)
        .child(div().w_full().child(title("Overall progress")))
        .child(
            chart(div().size(px(128.)).child(orb::orb(level, moving, ink)))
                .w_full()
                .flex()
                .items_center()
                .justify_center(),
        )
        // Rounded down, so 100% only shows when it is true.
        .child(figure(&format!("{}%", (level * 100.0).floor() as u32), 26., None, cx))
        .child(div().pt(px(2.)).text_size(px(12.)).line_height(px(17.)).child(state))
        .child(note(detail, cx))
}

pub fn speed(app: &RustiumApp, ink: Ink, cx: &App) -> Div {
    let stats = &app.dash.stats;
    let (down, up) = (app.total_speed(), app.total_upload());
    // A few extra seconds, so the curve runs off the left edge.
    let history = stats.speeds(LOOK_BACK + 12);
    let points = charts::speed_points(&history, stats.clock(Instant::now()), [down as f32, up as f32]);
    let (cool, warm) = (palette::download_ramp(), palette::upload_ramp());
    let side = |name: &'static str, bps: u64, from: Hsla, to: Hsla| {
        let glow = Some((ink.tone(from), ink.tone(to)));
        v_flex().items_end().child(note(name, cx)).child(figure(&format::speed(bps), 19., glow, cx))
    };
    card(cx)
        .h(TOP)
        .child(
            h_flex()
                .justify_between()
                .items_start()
                .child(v_flex().child(title("Speed")).child(note("Last 3 minutes", cx)))
                .child(
                    h_flex()
                        .gap_5()
                        .child(side("Download", down, cool[0], cool[2]))
                        .child(side("Upload", up, warm[0], warm[3])),
                ),
        )
        .child(chart(charts::mirrored_speed(points, ink)))
}

pub fn history(app: &RustiumApp, unix: u64, ink: Ink, cx: &mut Context<RustiumApp>) -> Div {
    let stats = &app.dash.stats;
    let range = app.dash.range;
    let (span, points): (_, Vec<(String, u64)>) = match range {
        Range::Hours => {
            let hours = stats.last_hours(unix, 24);
            ("24 hours", hours.into_iter().map(|(h, t)| (format!("{h:02}:00"), t.down)).collect())
        }
        Range::Days => {
            let days = stats.last_days(unix, 7);
            ("7 days", days.into_iter().map(|(d, t)| (breakdown::weekday(d).to_string(), t.down)).collect())
        }
    };
    let sum: u64 = points.iter().map(|p| p.1).sum();
    let (labels, values) = points.into_iter().map(|(l, v)| (l, v as f64)).unzip();
    let surface = cx.theme().muted;
    let choices = [("24 hours", Range::Hours), ("7 days", Range::Days)].map(|(name, choice)| {
        let on = range == choice;
        div()
            .id(name)
            .px_2()
            .py_0p5()
            .rounded(px(6.))
            .text_size(px(11.))
            .cursor_pointer()
            .text_color(if on { ink.text } else { ink.muted })
            .when(on, |d| d.bg(surface).font_medium())
            .when(!on, |d| d.hover(move |s| s.bg(surface.opacity(0.5))))
            .child(name)
            // Settings branch: the range's key.
            .tooltip(crate::shortcuts::labelled(
                format!("Last {name}"),
                if choice == Range::Hours { crate::shortcuts::Id::Range24h } else { crate::shortcuts::Id::Range7d },
            ))
            .on_click(cx.listener(move |app, _, _, cx| {
                app.dash.range = choice;
                cx.notify();
            }))
    });
    card(cx)
        .h(MIDDLE)
        .child(
            h_flex()
                .justify_between()
                .items_start()
                .child(
                    v_flex()
                        .min_w_0()
                        .child(title("Downloaded over time"))
                        .child(note(format!("{} in {span}", format::bytes(sum)), cx)),
                )
                .child(h_flex().flex_shrink_0().gap_0p5().children(choices)),
        )
        .child(chart(charts::step_line(StepLine { values, labels, ink })))
}

pub fn results(app: &RustiumApp, cx: &App) -> Div {
    let (good, bad) = breakdown::outcomes(&app.downloads, app.dash.stats.stalled(Instant::now()));
    let all = (good + bad).max(1) as f64;
    let (icon, text) = match (good, bad) {
        (0, 0) => (Glyph::Info, "Nothing finished yet".to_string()),
        (_, 0) => (Glyph::Done, "Nothing is stuck".to_string()),
        (_, 1) => (Glyph::Warning, "1 needs a look".to_string()),
        (_, n) => (Glyph::Warning, format!("{n} need a look")),
    };
    let (cool, warm) = (palette::download_ramp(), palette::upload_ramp());
    comparison(
        "Results",
        stack(good.to_string(), "Finished", good as f64 / all, [cool[0], cool[1], cool[2]], cx),
        stack(bad.to_string(), "Failed or stuck", bad as f64 / all, [warm[1], warm[2], warm[3]], cx),
        remark(icon, text, cx),
        cx,
    )
}

pub fn remaining(app: &RustiumApp, o: &Overall, cx: &App) -> Div {
    let (done, left) = breakdown::done_and_left(&app.downloads);
    let all = (done + left).max(1) as f64;
    let paused = app.downloads.iter().filter(|d| d.state == DownloadState::Paused).count();
    let text = match (left, o.eta_secs(), paused) {
        (0, _, _) => "Nothing left to download".to_string(),
        (_, Some(eta), _) => format!("{} to go", format::duration(eta)),
        (_, _, 0) => "Waiting for data".to_string(),
        (_, _, n) => format!("{n} paused"),
    };
    let cool = palette::download_ramp();
    comparison(
        "Downloaded and left",
        stack(format::bytes(done), "Downloaded", done as f64 / all, [cool[0], cool[1], cool[2]], cx),
        stack(format::bytes(left), "Left to go", left as f64 / all, [cool[2], cool[3], cool[4]], cx),
        remark(Glyph::Saved, text, cx),
        cx,
    )
}

/// Two columns of fine lines side by side with a remark below.
fn comparison(name: &'static str, good: Div, bad: Div, remark: Div, cx: &App) -> Div {
    card(cx)
        .h(MIDDLE)
        .child(title(name))
        .child(h_flex().flex_1().min_h_0().pt_1p5().gap_3().items_stretch().child(good).child(bad))
        .child(remark)
}

pub fn kinds(app: &RustiumApp, unix: u64, ink: Ink, cx: &App) -> Div {
    let stats = &app.dash.stats;
    let today = stats.local_day(unix);
    let days: [_; 7] = breakdown::kinds_by_day(&app.downloads, today, |t| stats.local_day(t));
    // "Other" only takes up room when there is some.
    let other = days.iter().any(|d| d[SERIES.len() - 1] > 0);
    let shown = if other { SERIES.len() } else { SERIES.len() - 1 };
    let (names, colors): (Vec<&str>, Vec<Hsla>) = SERIES[..shown]
        .iter()
        .map(|s| match s {
            // The same colours as in the sidebar.
            Series::Kind(k) => (theme::kind_label(*k), theme::kind_colors(*k, cx).0),
            Series::Torrent => ("Torrents", ink.tone(palette::lavender())),
        })
        .unzip();
    let groups = days
        .iter()
        .enumerate()
        .map(|(i, counts)| (breakdown::weekday(today - 6 + i as i64).to_string(), counts[..shown].to_vec()))
        .collect();
    let legend = names.into_iter().zip(&colors).map(|(name, color)| {
        h_flex().gap_1().child(div().size(px(5.)).rounded_full().bg(*color)).child(note(name, cx))
    });
    card(cx)
        .h(MIDDLE)
        .gap_1()
        .child(title("Added each day"))
        .child(h_flex().flex_wrap().gap_x_2p5().children(legend))
        .child(chart(charts::bars(Bars { groups, colors, ink })))
}

pub fn busy_hours(app: &RustiumApp, unix: u64, ink: Ink, cx: &App) -> Div {
    let stats = &app.dash.stats;
    let today = stats.local_day(unix);
    let days = (today - 6..=today).map(|d| (breakdown::weekday(d).to_string(), stats.hours_of(d))).collect();
    let hour = stats.last_hours(unix, 1)[0].0 as usize;
    card(cx)
        .h(MIDDLE)
        .child(title("When you download"))
        .child(note("Brighter hours moved more data", cx))
        .child(chart(heat::heat(Heat { days, hour, ink })))
}

pub fn landscape(app: &RustiumApp, ink: Ink, cx: &App) -> Div {
    let stats = &app.dash.stats;
    let data = ridge::ridges(&stats.speeds(HISTORY), stats.clock(Instant::now()));
    let hint = if data.ridges.is_empty() {
        "Ridges build up while something downloads"
    } else {
        "Higher means more time at that speed"
    };
    card(cx)
        .h(FOOT)
        .child(title("Speed over the last 10 minutes"))
        .child(note(hint, cx))
        .child(chart(ridge::landscape(data, ink)))
}

pub fn sources(app: &RustiumApp, ink: Ink, cx: &App) -> Div {
    let sites = breakdown::top_sites(&app.downloads, 6);
    let most = sites.first().map_or(1, |s| s.1).max(1) as f32;
    let lavender = ink.tone(palette::lavender());
    card(cx)
        .h(FOOT)
        .gap_2()
        .overflow_hidden()
        .child(title("Where it came from"))
        .when(sites.is_empty(), |this| this.child(note("Sites show up here", cx)))
        .children(sites.into_iter().map(|(name, bytes)| {
            share_row(name, format::bytes(bytes), bytes as f32 / most, lavender, cx)
        }))
}

pub fn networks(app: &RustiumApp, cx: &App) -> Div {
    let carried = breakdown::network_bytes(&app.downloads);
    let total = carried.values().sum::<u64>().max(1) as f32;
    let networks: Vec<Div> = app
        .networks
        .iter()
        .enumerate()
        .map(|(ix, n)| {
            let bytes = carried.get(&n.id).copied().unwrap_or(0);
            share_row(n.name.clone(), format::bytes(bytes), bytes as f32 / total, theme::network_color(ix, cx), cx)
        })
        .collect();
    let biggest = breakdown::biggest(&app.downloads, 4);
    let most = biggest.first().map_or(1, |b| b.1).max(1) as f32;
    card(cx)
        .h(FOOT)
        .gap_2()
        .overflow_hidden()
        .child(title("By network"))
        .when(networks.is_empty(), |this| this.child(note("No network found", cx)))
        .children(networks)
        .when(!biggest.is_empty(), |this| this.child(title("Biggest downloads").pt_1()))
        .children(biggest.into_iter().map(|(name, size, kind)| {
            share_row(name, format::bytes(size), size as f32 / most, theme::kind_colors(kind, cx).0, cx)
        }))
}
