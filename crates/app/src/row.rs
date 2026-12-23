//! One download: a tinted file tile (or the file's own thumbnail once it is
//! finished), the name, a progress bar split into one coloured segment per
//! network, live numbers and quick actions.

use gpui_kit::component::button::Button;
use gpui_kit::component::menu::ContextMenuExt as _;
use gpui_kit::component::progress::Progress;
use gpui_kit::component::{ActiveTheme as _, Sizable as _, h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use gpui_kit::component::StyledExt as _;
use rustium_engine::{DownloadSnapshot, DownloadState, FileKind, Source};

use crate::app::RustiumApp;
use crate::icons::{self, Glyph};
use crate::{format, palette, premium, row_menu, stream_picker, theme, thumbs};

pub fn render(
    app: &RustiumApp,
    d: &DownloadSnapshot,
    _: &mut Window,
    cx: &mut Context<RustiumApp>,
) -> impl IntoElement {
    let id = d.id;
    let picking = app.stream_select;
    // Clicking a row opens its details (clicking again closes them); in stream
    // mode it picks the row instead, or takes it out.
    let on_click = cx.listener(move |this, _, _, cx| {
        if this.stream_select {
            stream_picker::pick(this, id, cx);
        } else {
            this.select(id, cx);
        }
    });
    let highlighted = if picking { app.stream_pick.contains(&id) } else { app.selected == Some(id) };
    // In stream mode each row starts with its place in the order, or an empty ring.
    let tick = picking.then(|| stream_picker::badge(stream_picker::number(&app.stream_pick, id), cx));
    // Finished photos, videos and the like show their own thumbnail.
    let thumb = thumbs::for_row(d, cx);
    let magnet = (d.source == Source::Torrent).then(|| icons::sized(Glyph::Magnet, 14., cx));
    let t = cx.theme();
    let done = d.state == DownloadState::Completed;
    let row_id = SharedString::from(format!("row-{}", d.id.0));
    let has_thumb = thumb.is_some();
    let tile = if let Some(thumb) = thumb {
        // GPUI clips children to a plain rectangle, so the picture rounds itself.
        img(thumb).size_full().rounded(px(10.)).object_fit(ObjectFit::Cover).into_any_element()
    } else if picking && d.kind == FileKind::Image {
        // In stream mode photos show themselves, so they are easy to pick.
        img(d.path.clone()).size_full().object_fit(ObjectFit::Cover).into_any_element()
    } else if d.state == DownloadState::Downloading {
        // While data arrives the tile fills up and an arrow glides through it,
        // in the accent colour so it reads as "downloading" for any file type.
        let filled = d.total.filter(|t| *t > 0).map(|t| d.downloaded as f32 / t as f32);
        premium::downloading_tile(filled, d.id.0, cx).into_any_element()
    } else if d.state == DownloadState::Connecting {
        // Reaching the server: the icon breathes softly.
        icons::sized(theme::kind_icon(d.kind), 20., cx)
            .with_animation(
                ("connecting", d.id.0),
                Animation::new(std::time::Duration::from_millis(1300)).repeat().with_easing(pulsating_between(0.35, 1.0)),
                |el, a| el.opacity(a),
            )
            .into_any_element()
    } else {
        icons::sized(theme::kind_icon(d.kind), 20., cx).into_any_element()
    };

    let dark = t.is_dark();
    let (accent, hover_bg) = (t.primary, t.list_hover);
    // Right-click: everything this download can do.
    let (menu_app, menu_d, default_conns) = (cx.entity().downgrade(), d.clone(), app.engine.default_connections());
    // Hovering lifts the row a little off the layer.
    let lift = vec![
        BoxShadow { color: black().opacity(if dark { 0.3 } else { 0.07 }), offset: point(px(0.), px(2.)), blur_radius: px(10.), spread_radius: px(0.), inset: false },
        BoxShadow { color: white().opacity(if dark { 0.05 } else { 0.8 }), offset: point(px(0.), px(1.)), blur_radius: px(0.), spread_radius: px(0.), inset: true },
    ];
    h_flex()
        .id(row_id)
        .px_3()
        .py_2p5()
        .gap_3()
        .rounded(t.radius_lg)
        .border_1()
        .border_color(transparent_black())
        .cursor_pointer()
        .font_features(premium::tabular())
        // Chosen rows carry a soft wash and edge of the accent colour.
        .when(highlighted, |this| this.bg(accent.opacity(if dark { 0.14 } else { 0.09 })).border_color(accent.opacity(0.35)))
        .hover(move |this| this.bg(hover_bg).shadow(lift.clone()))
        // Settings branch: one-download shortcuts act on the row under the pointer.
        .on_hover(move |hovered, _, _| crate::shortcuts::hover_row(id, *hovered))
        .on_click(on_click)
        .children(tick)
        .child(
            div()
                .relative()
                .size(px(40.))
                .flex_shrink_0()
                .rounded(px(10.))
                .overflow_hidden()
                // A near-black icon card, as on the brand board; a picture
                // fills it once the file has one.
                .bg(if dark { palette::card() } else { white() })
                .when(!has_thumb, |this| {
                    this.border_1()
                        .border_color(if dark { white().opacity(0.08) } else { black().opacity(0.08) })
                        .shadow(vec![BoxShadow {
                            color: white().opacity(if dark { 0.05 } else { 0.6 }),
                            offset: point(px(0.), px(1.)),
                            blur_radius: px(0.),
                            spread_radius: px(0.),
                            inset: true,
                        }])
                })
                .flex()
                .items_center()
                .justify_center()
                .child(tile)
                // A hairline over the picture keeps its edge crisp on any background.
                .when(has_thumb, |this| {
                    this.child(
                        div()
                            .absolute()
                            .inset_0()
                            .rounded(px(10.))
                            .border_1()
                            .border_color(if dark { white().opacity(0.1) } else { black().opacity(0.08) }),
                    )
                }),
        )
        .child(
            v_flex()
                .flex_1()
                .min_w_0()
                .gap_1p5()
                .child(
                    h_flex()
                        .gap_2()
                        // Torrents carry the magnet before their name.
                        .children(magnet)
                        .child(div().flex_1().min_w_0().truncate().font_medium().child(d.file_name.clone()))
                        .child(state_badge(&d.state, cx)),
                )
                .when(!done, |this| this.child(progress_bar(d, cx)))
                .child(meta_line(app, d, cx)),
        )
        .when(!picking, |this| this.child(actions(d, cx)))
        .context_menu(move |menu, window, cx| {
            row_menu::build(menu, &menu_app, &menu_d, default_conns, window, cx)
        })
}

fn state_badge(state: &DownloadState, cx: &App) -> AnyElement {
    let t = cx.theme();
    let (label, fg, bg) = match state {
        DownloadState::Paused => (t!("row-paused"), t.yellow, t.yellow_light),
        DownloadState::Queued => (t!("row-queued"), t.muted_foreground, t.muted),
        DownloadState::Failed(_) => (t!("row-failed"), t.red, t.red_light),
        _ => return div().into_any_element(),
    };
    div()
        .px_2()
        .py_0p5()
        .rounded_full()
        .text_xs()
        .font_medium()
        .text_color(fg)
        .bg(bg)
        .child(label)
        .into_any_element()
}

/// The bar, in Rustium's neon: the download ramp laid along the whole
/// track (mint at the start, violet at the end), shown as far as the file
/// has come, with a short white-hot head while data arrives. No glow.
fn progress_bar(d: &DownloadSnapshot, cx: &App) -> AnyElement {
    let t = cx.theme();
    let total = match d.total {
        Some(total) if total > 0 => total,
        _ => {
            return Progress::new(SharedString::from(format!("bar-{}", d.id.0)))
                .loading(true)
                .h(px(4.))
                .into_any_element();
        }
    };
    let dark = t.is_dark();
    let paused = !crate::app::is_active(&d.state);
    let share = (d.downloaded.min(total) as f32 / total as f32).clamp(0.0, 1.0);
    // Mint, aqua, sky, violet: three short gradients make the four-stop ramp.
    let ramp = palette::download_ramp();
    let ramp = [ramp[0], ramp[1], ramp[2], ramp[4]].map(|c| if dark { c } else { c.blend(black().opacity(0.18)) });
    let segment = |from: Hsla, to: Hsla| div().h_full().flex_1().bg(linear_gradient(90., linear_color_stop(from, 0.), linear_color_stop(to, 1.)));
    let colours = h_flex()
        .h_full()
        // As wide as the whole track, so each colour keeps its place.
        .w(relative(1.0 / share.max(0.01)))
        .child(segment(ramp[0], ramp[1]))
        .child(segment(ramp[1], ramp[2]))
        .child(segment(ramp[2], ramp[3]));
    let head = (d.state == DownloadState::Downloading && share > 0.0).then(|| {
        div()
            .absolute()
            .top_0()
            .bottom_0()
            .right_0()
            .w(px(10.))
            .bg(linear_gradient(90., linear_color_stop(white().opacity(0.), 0.), linear_color_stop(white().opacity(if dark { 0.95 } else { 0.85 }), 1.)))
    });
    div()
        .w_full()
        .h(px(4.))
        .rounded_full()
        .bg(if dark { rgb(0x26262A).into() } else { black().opacity(0.08) })
        .overflow_hidden()
        .child(
            div()
                .relative()
                .h_full()
                .w(relative(share))
                .rounded_full()
                .overflow_hidden()
                .when(paused, |this| this.opacity(0.45))
                .child(colours)
                .children(head),
        )
        .into_any_element()
}

fn meta_line(app: &RustiumApp, d: &DownloadSnapshot, cx: &App) -> impl IntoElement {
    let t = cx.theme();
    let muted = t.muted_foreground;
    let torrent = d.source == Source::Torrent;
    let mut parts: Vec<String> = Vec::new();
    match &d.state {
        DownloadState::Completed => {
            parts.push(format::bytes(d.total.unwrap_or(d.downloaded)));
            let nets = d.per_network.iter().filter(|s| s.bytes > 0).count();
            if nets > 1 {
                parts.push(t!("row-over-networks", count = nets));
            }
        }
        DownloadState::Failed(reason) => parts.push(failure_text(d, reason)),
        DownloadState::Connecting if torrent => parts.push(t!("row-torrent-details")),
        DownloadState::Connecting if is_video(d) => parts.push(t!("row-video-details")),
        DownloadState::Connecting => parts.push(t!("row-connecting")),
        state => {
            parts.push(format::progress(d.downloaded, d.total));
            if *state == DownloadState::Downloading && torrent {
                // Torrents show both directions, and say why nothing moves when nothing does.
                if d.checking {
                    parts.push(t!("row-checking"));
                } else if d.peers == 0 {
                    parts.push(t!("row-finding-peers"));
                } else {
                    parts.push(format!("↓ {}", format::speed(d.speed_bps)));
                    parts.push(format!("↑ {}", format::speed(d.upload_bps)));
                    parts.push(t!("row-peers", count = d.peers));
                }
                if let Some(eta) = d.eta_secs {
                    parts.push(t!("row-time-left", time = format::duration(eta)));
                }
            } else if *state == DownloadState::Downloading {
                parts.push(format::speed(d.speed_bps));
                if let Some(eta) = d.eta_secs {
                    parts.push(t!("row-time-left", time = format::duration(eta)));
                }
            }
            if d.down_limit_bps > 0 && crate::app::is_active(state) {
                parts.push(t!("row-limit", limit = format::limit(d.down_limit_bps)));
            }
        }
    }
    let failed = matches!(d.state, DownloadState::Failed(_));
    h_flex()
        .gap_3()
        .text_xs()
        .text_color(if failed { t.red } else { muted })
        .when(d.state == DownloadState::Completed, |this| {
            this.child(icons::sized(Glyph::Done, 13., cx))
        })
        .child(div().truncate().child(parts.join("  ·  ")))
        .when(d.state == DownloadState::Downloading, |this| {
            this.children(
                d.per_network
                    .iter()
                    .filter(|s| s.speed_bps > 0)
                    .map(|share| network_chip(app, share.network.0.as_str(), &share.network, share.speed_bps, cx)),
            )
        })
}

/// [video] A download from a video or social site (never, in store editions).
fn is_video(d: &DownloadSnapshot) -> bool {
    #[cfg(feature = "video-sites")]
    return d.source == Source::Video;
    #[cfg(not(feature = "video-sites"))]
    {
        let _ = d;
        false
    }
}

/// Why a download stopped. [video] A site that wants the user signed in reads in the app's
/// language and points to the Sign-in choice.
fn failure_text(d: &DownloadSnapshot, reason: &str) -> String {
    #[cfg(feature = "video-sites")]
    if is_video(d) && rustium_engine::needs_sign_in(reason) {
        return t!("row-video-needs-sign-in");
    }
    let _ = d;
    reason.to_string()
}

fn network_chip(
    app: &RustiumApp,
    fallback: &str,
    id: &rustium_engine::NetworkId,
    speed: u64,
    cx: &App,
) -> impl IntoElement {
    let color = theme::network_color(app.network_index(id), cx);
    let name = app
        .networks
        .iter()
        .find(|n| &n.id == id)
        .map(|n| n.name.clone())
        .unwrap_or_else(|| fallback.to_string());
    h_flex()
        .gap_1()
        .flex_shrink_0()
        .child(div().size(px(6.)).rounded_full().bg(color))
        .child(format!("{name} {}", format::speed(speed)))
}

fn actions(d: &DownloadSnapshot, cx: &mut Context<RustiumApp>) -> impl IntoElement {
    let id = d.id;
    let path = d.path.clone();
    let folder = d.path.parent().map(|p| p.to_path_buf()).unwrap_or_default();
    let key = d.id.0;
    let mut row = h_flex()
        .gap_0p5()
        .flex_shrink_0()
        // A press on these buttons is theirs alone: it must not also reach the
        // row, where it would open or close the details panel.
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation());
    row = match &d.state {
        DownloadState::Completed => row
            .child(
                Button::new(SharedString::from(format!("open-{key}")))
                    .small()
                    .outline()
                    .label(t!("row-open"))
                    .tooltip_with_action(t!("row-open"), &crate::shortcuts::OpenSelected, Some(crate::app::CONTEXT))
                    .on_click(move |_, _, cx| cx.open_with_system(&path)),
            )
            .child(
                icons::icon_button(SharedString::from(format!("reveal-{key}")), Glyph::Folder, cx)
                    .tooltip_with_action(t!("row-reveal-tip"), &crate::shortcuts::RevealSelected, Some(crate::app::CONTEXT))
                    .on_click({
                        let file = d.path.clone();
                        move |_, _, cx| cx.reveal_path(if file.exists() { &file } else { &folder })
                    }),
            ),
        DownloadState::Paused | DownloadState::Failed(_) => {
            let failed = matches!(d.state, DownloadState::Failed(_));
            row.child(
                icons::icon_button(SharedString::from(format!("resume-{key}")), if failed { Glyph::Retry } else { Glyph::Play }, cx)
                    .tooltip_with_action(if failed { t!("row-retry-tip") } else { t!("row-resume-tip") }, &crate::shortcuts::ToggleSelected, Some(crate::app::CONTEXT))
                    .on_click(cx.listener(move |this, _, _, cx| this.resume(id, cx))),
            )
        }
        _ => row.child(
            icons::icon_button(SharedString::from(format!("pause-{key}")), Glyph::Pause, cx)
                .tooltip_with_action(t!("row-pause-tip"), &crate::shortcuts::ToggleSelected, Some(crate::app::CONTEXT))
                .on_click(cx.listener(move |this, _, _, cx| this.pause(id, cx))),
        ),
    };
    row.child(
        icons::icon_button(SharedString::from(format!("remove-{key}")), Glyph::Close, cx)
            .tooltip_with_action(t!("row-remove-tip"), &crate::shortcuts::RemoveSelected, Some(crate::app::CONTEXT))
            .on_click(cx.listener(move |this, _, _, cx| this.remove(id, false, cx))),
    )
}
