//! Details panel for the selected download: a chunk map of which parts of the
//! file are done and which are arriving now, a few key numbers, the live
//! traffic flow and, for torrents, the files inside and the trackers.

use std::time::Duration;

use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::StyledExt as _;
use gpui_kit::component::{ActiveTheme as _, Sizable as _, h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use rustium_engine::{ChunkCell, DownloadDetails, DownloadSnapshot, DownloadState, FileKind, Source};

use crate::app::RustiumApp;
use crate::icons::{self, Glyph};
use crate::{flow, flow_view, format, palette, premium, stream_picker, theme};

const PANEL_HEIGHT: f32 = 262.;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum DetailsTab {
    Overview,
    Flow,
    Files,
    Trackers,
}

pub fn render(app: &RustiumApp, window: &mut Window, cx: &mut Context<RustiumApp>) -> AnyElement {
    let Some(d) = app.selected.and_then(|id| app.downloads.iter().find(|d| d.id == id)) else {
        return div().into_any_element();
    };
    let details = app.details.clone().unwrap_or_default();
    let torrent = d.source == Source::Torrent;
    // Web downloads have no files or trackers to list.
    let tab = match app.details_tab {
        DetailsTab::Files | DetailsTab::Trackers if !torrent => DetailsTab::Overview,
        tab => tab,
    };
    let (border, surface, dark) = (cx.theme().border, cx.theme().sidebar, cx.theme().is_dark());
    let key = d.id.0;
    let body = match tab {
        DetailsTab::Overview => overview(app, d, &details, window, cx),
        DetailsTab::Flow => flow_view::render(d, &details, &app.networks, window, cx),
        DetailsTab::Files => files(&details, cx),
        DetailsTab::Trackers => trackers(&details, cx),
    };
    v_flex()
        .id("details")
        .relative()
        .flex_shrink_0()
        .h(px(PANEL_HEIGHT))
        .border_t_1()
        .border_color(border)
        // A sheet raised over the list: lit along its top edge, casting a
        // soft shadow upwards.
        .bg(if premium::glass() { surface.opacity(0.6) } else { surface })
        .shadow(vec![
            BoxShadow { color: black().opacity(if dark { 0.28 } else { 0.06 }), offset: point(px(0.), px(-6.)), blur_radius: px(18.), spread_radius: px(0.), inset: false },
            BoxShadow { color: white().opacity(if dark { 0.04 } else { 0.7 }), offset: point(px(0.), px(1.)), blur_radius: px(0.), spread_radius: px(0.), inset: true },
        ])
        .font_features(premium::tabular())
        .px_6()
        .pt_4()
        .pb_3()
        .gap_3()
        .child(header(d, torrent, tab, cx))
        .child(body)
        // It rises into place when a download is chosen.
        .with_animation(
            ("details-in", key),
            Animation::new(Duration::from_millis(240)).with_easing(ease_out_quint()),
            |el, t| el.opacity(0.4 + 0.6 * t).top(px(14. * (1. - t))),
        )
        .into_any_element()
}

fn header(d: &DownloadSnapshot, torrent: bool, tab: DetailsTab, cx: &mut Context<RustiumApp>) -> impl IntoElement {
    let (id, kind) = (d.id, d.kind);
    let photo = kind == FileKind::Image;
    let dark = cx.theme().is_dark();
    let muted = cx.theme().muted_foreground;
    h_flex()
        .gap_3()
        .justify_between()
        .child(
            h_flex()
                .gap_2p5()
                .min_w_0()
                .flex_1()
                .child(
                    div()
                        .size(px(26.))
                        .flex_shrink_0()
                        .rounded(px(7.))
                        .bg(if dark { palette::card() } else { white() })
                        .border_1()
                        .border_color(if dark { white().opacity(0.08) } else { black().opacity(0.08) })
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(icons::sized(theme::kind_icon(d.kind), 16., cx)),
                )
                .child(div().min_w_0().truncate().font_medium().child(d.file_name.clone()))
                .child(div().flex_shrink_0().text_xs().text_color(muted).child(state_text(d))),
        )
        .child(
            h_flex()
                .gap_2()
                .flex_shrink_0()
                // A video or song streams on its own; a photo opens stream mode
                // with it ticked, so more photos can join the slideshow.
                .when(stream_picker::can_stream(d), |this| {
                    this.child(
                        Button::new("details-stream")
                            .small()
                            .ghost()
                            .child(icons::with_label(Glyph::Tv, if photo { t!("details-stream-photos") } else { t!("details-stream") }, cx))
                            .tooltip_with_action(t!("details-stream-tip"), &crate::shortcuts::StreamSelected, Some(crate::app::CONTEXT))
                            .on_click(cx.listener(move |this, _, window, cx| {
                                if photo {
                                    stream_picker::begin(this, Some(id), cx);
                                } else {
                                    stream_picker::stream_now(this, id, window, cx);
                                }
                            })),
                    )
                })
                .child(
                    h_flex()
                        .gap_1()
                        .child(tab_pill("Overview", DetailsTab::Overview, tab, cx))
                        .child(tab_pill("Flow", DetailsTab::Flow, tab, cx))
                        .when(torrent, |this| {
                            this.child(tab_pill("Files", DetailsTab::Files, tab, cx))
                                .child(tab_pill("Trackers", DetailsTab::Trackers, tab, cx))
                        }),
                )
                .child(
                    icons::icon_button("close-details", Glyph::Close, cx)
                        .tooltip_with_action(t!("details-close-tip"), &crate::shortcuts::Back, Some(crate::app::CONTEXT))
                        .on_click(cx.listener(|this, _, _, cx| this.close_details(cx))),
                ),
        )
}

/// `id` names the element; the tab's name comes from the catalog.
fn tab_pill(id: &'static str, tab: DetailsTab, current: DetailsTab, cx: &mut Context<RustiumApp>) -> impl IntoElement {
    let t = cx.theme();
    let selected = tab == current;
    let label = match tab {
        DetailsTab::Overview => t!("details-tab-overview"),
        DetailsTab::Flow => t!("details-tab-flow"),
        DetailsTab::Files => t!("details-tab-files"),
        DetailsTab::Trackers => t!("details-tab-trackers"),
    };
    let (on_bg, hover_bg, fg, muted) = (t.secondary_active, t.secondary_hover, t.foreground, t.muted_foreground);
    div()
        .id(id)
        .px_3()
        .py_1()
        .rounded_full()
        .text_xs()
        .cursor_pointer()
        .text_color(if selected { fg } else { muted })
        .when(selected, |this| this.bg(on_bg).font_medium())
        .when(!selected, |this| this.hover(|s| s.bg(hover_bg)))
        .on_click(cx.listener(move |this, _, _, cx| this.set_details_tab(tab, cx)))
        // Settings branch: each tab's name and key.
        .tooltip(crate::shortcuts::labelled(label.clone(), match tab {
            DetailsTab::Overview => crate::shortcuts::Id::TabOverview,
            DetailsTab::Flow => crate::shortcuts::Id::TabFlow,
            DetailsTab::Files => crate::shortcuts::Id::TabFiles,
            DetailsTab::Trackers => crate::shortcuts::Id::TabTrackers,
        }))
        .child(label)
}

fn state_text(d: &DownloadSnapshot) -> String {
    match &d.state {
        DownloadState::Queued => t!("details-state-queued"),
        DownloadState::Connecting => t!("details-state-connecting"),
        DownloadState::Downloading => t!("details-state-downloading"),
        DownloadState::Paused => t!("details-state-paused"),
        DownloadState::Completed => t!("details-state-finished"),
        DownloadState::Failed(_) => t!("details-state-failed"),
    }
}

fn overview(
    app: &RustiumApp,
    d: &DownloadSnapshot,
    details: &DownloadDetails,
    window: &mut Window,
    cx: &mut Context<RustiumApp>,
) -> AnyElement {
    let running = matches!(d.state, DownloadState::Downloading | DownloadState::Connecting);
    let streaming = d.state == DownloadState::Downloading && d.speed_bps > 0;
    let t = cx.theme();
    let dark = t.is_dark();
    let muted = t.muted_foreground;
    // Neon parts: finished ones take the download ramp by their place,
    // arriving ones are white-hot, the rest wait in the edge colour.
    let track = if dark { rgb(0x26262A).into() } else { black().opacity(0.1) };
    let live = if dark { white() } else { palette::download_ramp()[3] };
    let colors = MapColors { dark, live, missing: palette::missing(), track };
    // A download that stopped with an error is missing what it has not got.
    let failed = matches!(d.state, DownloadState::Failed(_));
    let any_missing = details.map.iter().any(|c| c.stalled || (failed && c.done == 0.0));
    let caption = map_caption(d, details);
    // A finished download shows its speed over time where the chunk map was.
    let trace = (d.state == DownloadState::Completed).then(|| app.speed_log.get(d.id)).flatten();
    v_flex()
        .gap_2p5()
        .when(streaming, |this| this.child(flow::band(d.speed_bps, dark, window, cx)))
        .map(|this| match trace {
            Some(trace) => this.child(crate::speed_history::details_graph(trace, crate::dash_parts::ink(cx), cx)),
            None => this.child(chunk_map(&details.map, running, d.total.is_none(), failed, colors, muted)).child(
                h_flex()
                    .justify_between()
                    .text_xs()
                    .text_color(muted)
                    .child(
                        h_flex()
                            .gap_4()
                            .child(legend(t!("details-legend-done"), ramp_swatch()))
                            .child(legend(t!("details-legend-arriving"), colors.live.into()))
                            .when(any_missing, |this| this.child(legend(t!("details-legend-missing"), colors.missing.into())))
                            .child(legend(t!("details-legend-not-yet"), track.into())),
                    )
                    .child(caption),
            ),
        })
        .child(stats(app, d, details, cx))
        .into_any_element()
}

fn map_caption(d: &DownloadSnapshot, details: &DownloadDetails) -> String {
    match (details.pieces, details.piece_size) {
        (Some(n), Some(size)) => t!("details-map-pieces", count = n, size = format::bytes(size)),
        _ if d.connections > 1 => t!("details-map-split", count = d.connections),
        _ if d.resumable => t!("details-map-resumable"),
        _ => String::new(),
    }
}

fn legend(label: String, swatch: Background) -> impl IntoElement {
    h_flex()
        .gap_1p5()
        .child(div().size(px(6.)).rounded(px(1.5)).bg(swatch))
        .child(label)
}

/// The finished parts' key: a little of the ramp.
fn ramp_swatch() -> Background {
    linear_gradient(90., linear_color_stop(premium::ramp_at(0.), 0.), linear_color_stop(premium::ramp_at(1.), 1.))
}

#[derive(Clone, Copy)]
struct MapColors {
    dark: bool,
    live: Hsla,
    missing: Hsla,
    track: Hsla,
}

/// The chunk map: one cell per slice of the file, filled as it arrives.
/// Slices that are arriving right now breathe gently. Slices a stuck
/// connection holds, and those a failed download never got, show as missing.
fn chunk_map(map: &[ChunkCell], running: bool, size_unknown: bool, failed: bool, colors: MapColors, muted: Hsla) -> AnyElement {
    let MapColors { dark, live, missing, track } = colors;
    let count = map.len().max(2) as f32 - 1.;
    // Deeper on white, so the colours hold up.
    let done_at = |i: usize| {
        let c = premium::ramp_at(i as f32 / count);
        if dark { c } else { c.blend(black().opacity(0.18)) }
    };
    if map.is_empty() {
        let note = if running && size_unknown {
            t!("details-map-no-size")
        } else if running {
            t!("details-map-waiting")
        } else {
            t!("details-map-idle")
        };
        return div()
            .h(px(18.))
            .flex()
            .items_center()
            .text_xs()
            .text_color(muted)
            .child(note)
            .into_any_element();
    }
    // Fine cells, not blocks: a slim strip of small marks.
    h_flex()
        .w_full()
        .h(px(7.))
        .gap(px(1.))
        .children(map.iter().enumerate().map(|(i, cell)| {
            let base = div().flex_1().h_full().rounded(px(1.5));
            if cell.stalled {
                base.bg(missing).into_any_element()
            } else if cell.active {
                base.bg(live)
                    // Arriving data glows faintly in its place's colour, like a lit filament.
                    .shadow(vec![BoxShadow {
                        color: done_at(i).opacity(0.55),
                        offset: point(px(0.), px(0.)),
                        blur_radius: px(4.),
                        spread_radius: px(0.),
                        inset: false,
                    }])
                    .with_animation(
                        ("chunk", i),
                        Animation::new(Duration::from_millis(1100))
                            .repeat()
                            .with_easing(pulsating_between(0.55, 1.0)),
                        |el, a| el.opacity(a),
                    )
                    .into_any_element()
            } else if cell.done >= 0.999 {
                base.bg(done_at(i)).into_any_element()
            } else if cell.done > 0.0 {
                base.bg(done_at(i).opacity(0.3 + 0.55 * cell.done)).into_any_element()
            } else if failed {
                base.bg(missing.opacity(0.85)).into_any_element()
            } else {
                base.bg(track).into_any_element()
            }
        }))
        .into_any_element()
}

fn stats(app: &RustiumApp, d: &DownloadSnapshot, x: &DownloadDetails, cx: &App) -> impl IntoElement {
    let running = matches!(d.state, DownloadState::Downloading | DownloadState::Connecting);
    let idle = || "-".to_string();
    // A speed, with this download's own limit beside it when it has one.
    let speed = |bps: u64, limit: u64| match (running, limit) {
        (false, _) => idle(),
        (true, 0) => format::speed(bps),
        (true, limit) => t!("details-speed-limited", speed = format::speed(bps), limit = format::limit(limit)),
    };
    let left = d.eta_secs.filter(|_| running).map(format::duration).unwrap_or_else(idle);
    let rows: [[(String, String); 4]; 2] = if d.source == Source::Torrent {
        [
            [
                (t!("details-downloaded"), format::progress(d.downloaded, d.total)),
                (t!("details-download-speed"), speed(d.speed_bps, d.down_limit_bps)),
                (t!("details-upload-speed"), speed(d.upload_bps, d.up_limit_bps)),
                (t!("details-time-left"), left),
            ],
            [
                (t!("details-peers"), match (running, d.checking) {
                    (false, _) => idle(),
                    (true, true) => t!("details-checking"),
                    (true, false) => t!("details-peers-connected", count = x.peers),
                }),
                (t!("details-seeds"), if running { x.seeds.to_string() } else { idle() }),
                (t!("details-peers-found"), if running { x.known_peers.to_string() } else { idle() }),
                (t!("details-uploaded"), format::bytes(x.uploaded)),
            ],
        ]
    } else {
        let nets: Vec<String> = d
            .per_network
            .iter()
            .filter(|s| s.bytes > 0)
            .filter_map(|s| app.networks.iter().find(|n| n.id == s.network).map(|n| n.name.clone()))
            .collect();
        [
            [
                (t!("details-downloaded"), format::progress(d.downloaded, d.total)),
                (t!("details-speed"), speed(d.speed_bps, d.down_limit_bps)),
                (t!("details-time-left"), left),
                (t!("details-connections"), if running { d.connections.to_string() } else { idle() }),
            ],
            [
                (t!("details-networks"), if nets.is_empty() { idle() } else { nets.join(", ") }),
                (t!("details-server"), x.host.clone().unwrap_or_else(idle)),
                (t!("details-resume"), if d.resumable { t!("details-supported") } else { t!("details-not-supported") }),
                (t!("details-added"), ago(d.added_at)),
            ],
        ]
    };
    let muted = cx.theme().muted_foreground;
    v_flex().gap_2().children(rows.into_iter().map(move |row| {
        h_flex().gap_6().children(row.into_iter().map(move |(label, value)| {
            v_flex()
                .flex_1()
                .min_w_0()
                .gap_0p5()
                .child(div().text_xs().text_color(muted).child(label))
                .child(div().text_sm().font_medium().truncate().child(value))
        }))
    }))
}

/// "just now", "5 minutes ago", "3 hours ago", "2 days ago".
fn ago(unix: u64) -> String {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(unix);
    let secs = now.saturating_sub(unix);
    match secs {
        0..=59 => t!("details-added-now"),
        60..=3599 => t!("details-added-minutes", count = secs / 60),
        3600..=86_399 => t!("details-added-hours", count = secs / 3600),
        _ => t!("details-added-days", count = secs / 86_400),
    }
}

fn files(x: &DownloadDetails, cx: &App) -> AnyElement {
    let t = cx.theme();
    let (muted, track, fill) = (t.muted_foreground, t.muted, t.primary);
    if x.files.is_empty() {
        return note(t!("details-files-empty"), muted);
    }
    div()
        .id("details-files")
        .flex_1()
        .min_h_0()
        .overflow_y_scroll()
        .child(v_flex().gap_1p5().children(x.files.iter().map(|f| {
            let share = if f.size > 0 { (f.done as f32 / f.size as f32).min(1.0) } else { 1.0 };
            h_flex()
                .gap_3()
                .text_sm()
                .child(div().flex_1().min_w_0().truncate().child(f.name.clone()))
                .child(div().w(px(84.)).text_xs().text_color(muted).child(format::bytes(f.size)))
                .child(
                    div()
                        .w(px(120.))
                        .h(px(5.))
                        .rounded_full()
                        .bg(track)
                        .overflow_hidden()
                        .child(div().h_full().w(relative(share)).bg(fill)),
                )
                .child(
                    div()
                        .w(px(40.))
                        .text_xs()
                        .text_color(muted)
                        .text_right()
                        .child(format::percent(share * 100.0)),
                )
        })))
        .into_any_element()
}

fn trackers(x: &DownloadDetails, cx: &App) -> AnyElement {
    let muted = cx.theme().muted_foreground;
    if x.trackers.is_empty() {
        return note(t!("details-trackers-empty"), muted);
    }
    div()
        .id("details-trackers")
        .flex_1()
        .min_h_0()
        .overflow_y_scroll()
        .child(v_flex().gap_2().children(x.trackers.iter().map(|url| {
            let host = tracker_host(url);
            v_flex()
                .gap_0p5()
                .child(div().text_sm().font_medium().truncate().child(host))
                .child(div().text_xs().text_color(muted).truncate().child(url.clone()))
        })))
        .into_any_element()
}

/// "tracker.example.org" from "udp://tracker.example.org:1337/announce".
fn tracker_host(url: &str) -> String {
    let rest = url.split_once("://").map(|(_, r)| r).unwrap_or(url);
    let host = rest.split(['/', '?']).next().unwrap_or(rest);
    let host = host.rsplit_once(':').filter(|(_, port)| port.chars().all(|c| c.is_ascii_digit())).map(|(h, _)| h).unwrap_or(host);
    if host.is_empty() { url.to_string() } else { host.to_string() }
}

fn note(text: String, muted: Hsla) -> AnyElement {
    div().text_sm().text_color(muted).child(text).into_any_element()
}
