//! Stream mode: the download list turns into a picker of everything that can
//! be streamed, finished videos, songs and photos, with their thumbnails,
//! whatever the sidebar showed before. Each click picks a file and shows its
//! number, 1, 2, 3, in the order of the clicks; clicking a picked file takes
//! it out and the ones after it move up a number. Stream plays them all, in
//! that order, on the TV or phone. Stream again, Escape, Cancel or anything
//! in the sidebar leaves stream mode. Only the chosen files are shared, so
//! the TV and phone show exactly that selection.

use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::notification::Notification;
use gpui_kit::component::{ActiveTheme as _, Disableable as _, StyledExt as _, WindowExt as _, h_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use rustium_engine::{DownloadId, DownloadSnapshot, DownloadState, FileKind};

use crate::app::{RustiumApp, streamable};
use crate::icons::{self, Glyph};
use crate::share::{self, Play};

/// Side of the number badge at the start of a row.
const BADGE: f32 = 22.;
/// The dark ink of the number on the lavender badge.
const BADGE_INK: u32 = 0x1B1535;

/// A download that can be streamed: finished, playable in a browser, still on disk.
pub fn can_stream(d: &DownloadSnapshot) -> bool {
    // Asked on every draw: answered from memory, checked on the disk in the background.
    d.state == DownloadState::Completed && streamable(d.kind) && crate::disk_check::exists(&d.path)
}

/// Picks `id`, or takes it out when it is picked. Picks keep the order they
/// were made in, so taking one out moves the ones after it up a number.
pub fn toggle(pick: &mut Vec<DownloadId>, id: DownloadId) {
    match pick.iter().position(|p| *p == id) {
        Some(i) => {
            pick.remove(i);
        }
        None => pick.push(id),
    }
}

/// The number a download shows in stream mode: its place in the order,
/// counted from 1, or none when it is not picked.
pub fn number(pick: &[DownloadId], id: DownloadId) -> Option<usize> {
    pick.iter().position(|p| *p == id).map(|i| i + 1)
}

/// Leaves stream mode, forgetting the picks. Every way out comes here:
/// Stream pressed again, Escape, Cancel, and every place in the sidebar.
pub fn leave(select: &mut bool, pick: &mut Vec<DownloadId>) {
    *select = false;
    pick.clear();
}

/// Turns the list into the stream picker, with `preselect` already picked as 1.
pub fn begin(app: &mut RustiumApp, preselect: Option<DownloadId>, cx: &mut Context<RustiumApp>) {
    app.stream_select = true;
    app.stream_pick = preselect.into_iter().collect();
    app.close_details(cx);
}

/// Leaves stream mode without sharing anything new.
pub fn cancel(app: &mut RustiumApp, cx: &mut Context<RustiumApp>) {
    leave(&mut app.stream_select, &mut app.stream_pick);
    cx.notify();
}

/// Picks or unpicks a download (a click on its row).
pub fn pick(app: &mut RustiumApp, id: DownloadId, cx: &mut Context<RustiumApp>) {
    if app.downloads.iter().any(|d| d.id == id) {
        toggle(&mut app.stream_pick, id);
        cx.notify();
    }
}

/// Streams one download straight away: a video or song on its own.
pub fn stream_now(app: &mut RustiumApp, id: DownloadId, window: &mut Window, cx: &mut Context<RustiumApp>) {
    app.stream_pick = vec![id];
    start(app, window, cx);
}

/// The kinds of the picked downloads, in the order they were picked.
fn picked_kinds(app: &RustiumApp) -> Vec<FileKind> {
    app.stream_pick
        .iter()
        .filter_map(|id| app.downloads.iter().find(|d| d.id == *id).map(|d| d.kind))
        .collect()
}

/// The bar under the list in stream mode: what is picked, Cancel and Stream.
pub fn action_bar(app: &RustiumApp, cx: &mut Context<RustiumApp>) -> impl IntoElement {
    let kinds = picked_kinds(app);
    let photos = kinds.iter().all(|k| *k == FileKind::Image);
    let (summary, label) = match kinds.as_slice() {
        [] => (t!("stream-pick-none"), t!("stream-start")),
        [FileKind::Video] => (t!("stream-selected-video"), t!("stream-start-video")),
        [FileKind::Music] => (t!("stream-selected-song"), t!("stream-start-song")),
        [FileKind::Image] => (t!("stream-selected-photos", count = 1), t!("stream-start-photos", count = 1)),
        [_] => (t!("stream-selected-file"), t!("stream-start-file")),
        many if photos => (t!("stream-picked", count = many.len()), t!("stream-start-photos", count = many.len())),
        many => (t!("stream-picked", count = many.len()), t!("stream-start-all", count = many.len())),
    };
    let t = cx.theme();
    let (border, surface) = (t.border, t.sidebar);
    h_flex()
        .flex_shrink_0()
        .h(px(56.))
        .px_6()
        .gap_3()
        .justify_between()
        .border_t_1()
        .border_color(border)
        .bg(surface)
        .child(
            h_flex()
                .gap_2()
                .min_w_0()
                .child(icons::sized(Glyph::Tv, 16., cx))
                .child(div().text_sm().truncate().child(summary)),
        )
        .child(
            h_flex()
                .gap_2()
                .flex_shrink_0()
                .child(
                    Button::new("stream-cancel")
                        .ghost()
                        .label(t!("stream-cancel"))
                        .tooltip_with_action(t!("stream-cancel-tip"), &crate::shortcuts::Back, Some(crate::app::CONTEXT))
                        .on_click(cx.listener(|this, _, _, cx| cancel(this, cx))),
                )
                .child(
                    Button::new("stream-start")
                        .primary()
                        // On a filled button the icon stays a plain dark line.
                        .icon(IconName::Tv)
                        .label(label)
                        .disabled(kinds.is_empty())
                        .tooltip_with_action(t!("stream-start-tip"), &crate::shortcuts::OpenSelected, Some(crate::app::CONTEXT))
                        .on_click(cx.listener(|this, _, window, cx| start(this, window, cx))),
                ),
        )
}

/// The badge at the start of a row in stream mode, beside the thumbnail so it
/// never covers the picture: an empty ring until picked, then a lavender disc
/// with the row's number in dark ink, clear on any background.
pub fn badge(number: Option<usize>, cx: &App) -> impl IntoElement {
    let t = cx.theme();
    let lavender = crate::palette::lavender();
    div()
        .size(px(BADGE))
        .flex_shrink_0()
        .rounded_full()
        .flex()
        .items_center()
        .justify_center()
        .map(|this| match number {
            Some(n) => this
                .bg(lavender)
                .shadow(vec![BoxShadow {
                    color: lavender.opacity(0.45),
                    offset: point(px(0.), px(0.)),
                    blur_radius: px(8.),
                    spread_radius: px(0.),
                    inset: false,
                }])
                .text_color(rgb(BADGE_INK))
                .text_size(px(if n < 10 { 12. } else { 10.5 }))
                .font_semibold()
                .font_features(crate::premium::tabular())
                .child(n.to_string()),
            None => this.border_2().border_color(t.border),
        })
}

/// Shares exactly the chosen files, leaves stream mode and shows the address to
/// open: one file plays on its own; several play one after another in the
/// order they were picked (photos alone make a slideshow).
pub fn start(app: &mut RustiumApp, window: &mut Window, cx: &mut Context<RustiumApp>) {
    let server = match share::ensure_server(app) {
        Ok(server) => server,
        Err(err) => {
            window.push_notification(Notification::error(err.to_string()).title(t!("stream-share-failed")), cx);
            return;
        }
    };
    let chosen: Vec<(String, std::path::PathBuf, FileKind)> = app
        .stream_pick
        .iter()
        .filter_map(|id| app.downloads.iter().find(|d| d.id == *id))
        .map(|d| (d.file_name.clone(), d.path.clone(), d.kind))
        .collect();
    leave(&mut app.stream_select, &mut app.stream_pick);
    // Stop sharing whatever was shared before, so the TV shows only this.
    for item in server.items() {
        server.unshare(&item.id);
    }
    // The TV and the browser page list shared files newest first, so share in
    // reverse to keep the order they were picked in: the first pick is shared
    // last and lists first.
    let mut first = None;
    for (name, path, _) in chosen.iter().rev() {
        match server.share(path.clone(), Some(name.clone())) {
            Ok(item) => {
                first = Some(item);
            }
            Err(err) => {
                window.push_notification(Notification::error(err.to_string()).title(t!("stream-share-file-failed", name = name.as_str())), cx);
            }
        }
    }
    server.refresh_renderers();
    cx.notify();
    let Some(first) = first else { return };
    let photos = chosen.iter().all(|c| c.2 == FileKind::Image);
    let (title, play) = match chosen.len() {
        0 | 1 => (chosen.first().map(|c| c.0.clone()).unwrap_or_default(), Play::One),
        n if photos => (t!("stream-photos-title", count = n), Play::Slideshow),
        n => (t!("stream-files-title", count = n), Play::InOrder),
    };
    share::show(&server, &first, title, play, window, cx);
}

#[cfg(test)]
mod tests {
    use super::{leave, number, toggle};
    use rustium_engine::DownloadId;

    fn ids(n: &[u64]) -> Vec<DownloadId> {
        n.iter().map(|i| DownloadId(*i)).collect()
    }

    #[test]
    fn picks_keep_the_order_they_were_made_in() {
        // Videos, songs and photos mix freely, numbered in the order of the clicks.
        let mut pick = Vec::new();
        for id in [7, 2, 9, 4] {
            toggle(&mut pick, DownloadId(id));
        }
        assert_eq!(pick, ids(&[7, 2, 9, 4]));
        assert_eq!(number(&pick, DownloadId(7)), Some(1));
        assert_eq!(number(&pick, DownloadId(2)), Some(2));
        assert_eq!(number(&pick, DownloadId(4)), Some(4));
        assert_eq!(number(&pick, DownloadId(5)), None, "an unpicked file shows no number");
    }

    #[test]
    fn taking_one_out_moves_the_rest_up() {
        let mut pick = ids(&[7, 2, 9, 4]);
        toggle(&mut pick, DownloadId(2));
        assert_eq!(pick, ids(&[7, 9, 4]));
        assert_eq!(number(&pick, DownloadId(9)), Some(2), "3 becomes 2");
        assert_eq!(number(&pick, DownloadId(4)), Some(3), "4 becomes 3");
        assert_eq!(number(&pick, DownloadId(2)), None);
        // Picked again, it goes to the end.
        toggle(&mut pick, DownloadId(2));
        assert_eq!(pick, ids(&[7, 9, 4, 2]));
        assert_eq!(number(&pick, DownloadId(2)), Some(4));
        // Taking out the first moves every other one up.
        toggle(&mut pick, DownloadId(7));
        assert_eq!(pick, ids(&[9, 4, 2]));
        assert_eq!(number(&pick, DownloadId(9)), Some(1));
    }

    #[test]
    fn there_is_no_limit_on_how_many() {
        let mut pick = Vec::new();
        for id in 0..60 {
            toggle(&mut pick, DownloadId(id));
        }
        assert_eq!(pick.len(), 60);
        assert_eq!(number(&pick, DownloadId(59)), Some(60));
    }

    #[test]
    fn every_way_out_leaves_stream_mode_and_forgets_the_picks() {
        // Stream again, Escape, Cancel and the sidebar all call `leave`.
        let (mut select, mut pick) = (true, ids(&[3, 1, 2]));
        leave(&mut select, &mut pick);
        assert!(!select);
        assert!(pick.is_empty(), "coming back starts with nothing picked");
        // Leaving when not in stream mode changes nothing.
        leave(&mut select, &mut pick);
        assert!(!select && pick.is_empty());
    }
}
