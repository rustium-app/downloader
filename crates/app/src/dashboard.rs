//! The dashboard: live speed, overall progress and totals, as cards on the
//! content layer. The numbers come from `stats` and `breakdown`; `dash_cards`
//! builds the cards and this file lays them out.

use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use gpui_kit::component::{ActiveTheme as _, StyledExt as _, h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use rustium_engine::{DownloadSnapshot, DownloadState};

use crate::app::RustiumApp;
use crate::dash_parts::{ink, tile};
use crate::stats::{Overall, Stats};
use crate::{breakdown, dash_cards as cards, dash_figures, format, orb, palette, premium};

const GAP: Pixels = px(10.);
/// The sidebar's width; the cards reflow with what is left of the window.
const SIDEBAR: f32 = 236.;

/// What the history card covers.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Range {
    Hours,
    Days,
}

pub struct Dashboard {
    /// The dashboard is the chosen view.
    pub open: bool,
    pub stats: Stats,
    pub range: Range,
    /// Redraws the orb while it moves.
    motion: Option<Task<()>>,
}

pub fn unix_now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs())
}

impl Dashboard {
    pub fn new() -> Self {
        // The data folder `main` chose (test runs and portable copies keep their own).
        let file = crate::data_dir().join("stats.txt");
        Self {
            open: false,
            stats: Stats::new(Instant::now(), unix_now(), breakdown::local_offset(), Some(file)),
            range: Range::Hours,
            motion: None,
        }
    }

    /// Takes in the download list each time the app polls it.
    pub fn sample(&mut self, downloads: &[DownloadSnapshot], down_bps: u64, up_bps: u64) {
        self.stats.sample(Instant::now(), unix_now(), downloads, down_bps, up_bps);
    }
}

fn receiving(app: &RustiumApp) -> bool {
    app.downloads.iter().any(|d| d.state == DownloadState::Downloading && d.speed_bps > 0)
}

/// How full the orb is: the running batch, or all the way once everything
/// in the list is finished.
fn orb_level(app: &RustiumApp, o: &Overall) -> f32 {
    let all_done = !app.downloads.is_empty() && app.downloads.iter().all(|d| d.state == DownloadState::Completed);
    if all_done { 1.0 } else { o.fraction() }
}

/// Redraws at a calm 30 frames a second while the orb has reason to move.
fn keep_moving(app: &mut RustiumApp, cx: &mut Context<RustiumApp>) {
    if app.dash.motion.is_some() {
        return;
    }
    app.dash.motion = Some(cx.spawn(async move |this, cx| {
        loop {
            cx.background_executor().timer(Duration::from_millis(33)).await;
            let going = this.update(cx, |this, cx| {
                let level = orb_level(this, &this.dash.stats.overall(&this.downloads));
                let going = this.on_dashboard() && (receiving(this) || orb::settling(level));
                if going {
                    cx.notify();
                } else {
                    this.dash.motion = None;
                }
                going
            });
            if !matches!(going, Ok(true)) {
                break;
            }
        }
    }));
}

/// Opens the speed test page.
fn speed_test_button(cx: &mut Context<RustiumApp>) -> Stateful<Div> {
    let t = cx.theme();
    let hover = t.muted.opacity(0.5);
    h_flex()
        .id("dashboard-speed-test")
        .gap_1p5()
        .px_3()
        .py_1p5()
        .rounded(px(9.))
        .border_1()
        .border_color(t.border)
        .cursor_pointer()
        .hover(move |s| s.bg(hover))
        .child(crate::icons::sized(crate::icons::Glyph::Speed, 15., cx))
        .child(div().text_size(px(12.5)).font_medium().child(t!("dash-speed-test")))
        .tooltip(crate::shortcuts::tooltip(crate::shortcuts::Id::SpeedTest))
        .on_click(cx.listener(|this, _, _, cx| this.open_speed_test(cx)))
}

pub fn render(app: &mut RustiumApp, window: &mut Window, cx: &mut Context<RustiumApp>) -> AnyElement {
    let overall = app.dash.stats.overall(&app.downloads);
    let level = orb_level(app, &overall);
    let moving = receiving(app);
    if moving || orb::settling(level) {
        keep_moving(app, cx);
    }
    let ink = ink(cx);
    let unix = unix_now();
    let width = f32::from(window.viewport_size().width) - SIDEBAR;
    let narrow = width < 700.0;

    // Cards side by side, each taking its share of the width.
    let row = |cards: Vec<(Div, f32)>| {
        h_flex()
            .items_stretch()
            .gap(GAP)
            // Each card sits in a bare frame, so its padding doesn't count
            // towards the width it is given.
            .children(cards.into_iter().map(|(card, share)| {
                div().flex().min_w_0().flex_grow(share).flex_shrink(1.).flex_basis(px(0.)).child(card.flex_1().min_w_0())
            }))
    };
    let per_row = if narrow { 3 } else if width < 1700.0 { 6 } else { 12 };
    let mut tiles: Vec<Div> = dash_figures::tiles(app, &overall, unix, ink).into_iter().map(|t| tile(t, cx)).collect();
    let mut rows = Vec::new();
    while !tiles.is_empty() {
        let rest = tiles.split_off(per_row.min(tiles.len()));
        rows.push(row(std::mem::replace(&mut tiles, rest).into_iter().map(|t| (t, 1.)).collect()));
    }
    let history = cards::history(app, unix, ink, cx);
    let (results, remaining) = (cards::results(app, cx), cards::remaining(app, &overall, cx));
    let (kinds, busy) = (cards::kinds(app, unix, ink, cx), cards::busy_hours(app, unix, ink, cx));
    let landscape = cards::landscape(app, ink, cx);
    let (sources, networks) = (cards::sources(app, ink, cx), cards::networks(app, cx));
    let speeds = crate::speed_history::dashboard_card(app, ink, cx);
    rows.extend(if narrow {
        vec![
            history,
            row(vec![(results, 1.), (remaining, 1.)]),
            kinds,
            busy,
            landscape,
            row(vec![(sources, 1.), (networks, 1.)]),
        ]
    } else {
        // Halves within halves, so the edges line up from row to row.
        vec![
            row(vec![(history, 1.), (row(vec![(results, 1.), (remaining, 1.)]), 1.)]),
            row(vec![(kinds, 1.), (busy, 1.)]),
            row(vec![(landscape, 1.), (row(vec![(sources, 1.), (networks, 1.)]), 1.)]),
        ]
    });
    rows.extend(speeds);
    let progress = cards::progress(&overall, level, moving, ink, cx);
    let speed = cards::speed(app, ink, cx);
    let summary = match overall.active {
        0 => t!("dash-summary-idle"),
        n => t!("dash-summary-active", count = n, speed = format::speed(app.total_speed())),
    };

    v_flex()
        .flex_1()
        .min_h_0()
        // The page is black, so the neon has something to glow against.
        .when(ink.dark, |this| this.bg(palette::page()).when(premium::glass(), |this| this.rounded_tl(px(11.))))
        .font_features(premium::tabular())
        .child(
            h_flex()
                .px_6()
                .pt_4()
                .pb_2p5()
                .justify_between()
                .child(
                    v_flex()
                        .child(div().text_lg().font_semibold().child(t!("dash-page-title")))
                        .child(div().text_xs().text_color(cx.theme().muted_foreground).child(summary)),
                )
                .child(speed_test_button(cx)),
        )
        .child(
            div().id("dashboard").flex_1().min_h_0().overflow_y_scroll().child(
                v_flex()
                    .px(px(20.))
                    .pt_0p5()
                    .pb_5()
                    .gap(GAP)
                    .child(
                        h_flex()
                            .items_stretch()
                            .gap(GAP)
                            .child(progress.w(px(188.)).flex_shrink_0())
                            .child(speed.flex_1()),
                    )
                    .children(rows),
            ),
        )
        .into_any_element()
}
