//! Stream mode: the download list turns into a picker. Only finished videos,
//! songs and photos show, each with a tick; the user picks one video or song,
//! or up to 20 photos for a slideshow, and streams them from the bar at the
//! bottom. Only the chosen files are shared, so the TV and phone show exactly
//! that selection.

use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::notification::Notification;
use gpui_kit::component::{ActiveTheme as _, Disableable as _, WindowExt as _, h_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use rustium_engine::{DownloadId, DownloadSnapshot, DownloadState, FileKind};

use crate::app::{RustiumApp, streamable};
use crate::icons::{self, Glyph};
use crate::share;

/// Most photos one slideshow takes.
pub const MAX_PHOTOS: usize = 20;

/// A download that can be streamed: finished, playable in a browser, still on disk.
pub fn can_stream(d: &DownloadSnapshot) -> bool {
    // Asked on every draw: answered from memory, checked on the disk in the background.
    d.state == DownloadState::Completed && streamable(d.kind) && crate::disk_check::exists(&d.path)
}

/// What picking `id` does to the current selection. A video or song stands
/// alone; photos gather up to `MAX_PHOTOS`. Returns false when the photo limit
/// stopped it.
pub fn toggle(pick: &mut Vec<DownloadId>, id: DownloadId, kind: FileKind, kinds: impl Fn(DownloadId) -> Option<FileKind>) -> bool {
    if let Some(i) = pick.iter().position(|p| *p == id) {
        pick.remove(i);
        return true;
    }
    if kind != FileKind::Image {
        pick.clear();
        pick.push(id);
        return true;
    }
    // A photo replaces a chosen video or song.
    pick.retain(|p| kinds(*p) == Some(FileKind::Image));
    if pick.len() >= MAX_PHOTOS {
        return false;
    }
    pick.push(id);
    true
}

/// Turns the list into the stream picker, with `preselect` already ticked.
pub fn begin(app: &mut RustiumApp, preselect: Option<DownloadId>, cx: &mut Context<RustiumApp>) {
    app.stream_select = true;
    app.stream_pick = preselect.into_iter().collect();
    app.close_details(cx);
}

/// Leaves stream mode without sharing anything new.
pub fn cancel(app: &mut RustiumApp, cx: &mut Context<RustiumApp>) {
    app.stream_select = false;
    app.stream_pick.clear();
    cx.notify();
}

/// Ticks or unticks a download, following the one-video-or-20-photos rule.
pub fn pick(app: &mut RustiumApp, id: DownloadId, window: &mut Window, cx: &mut Context<RustiumApp>) {
    let Some(kind) = app.downloads.iter().find(|d| d.id == id).map(|d| d.kind) else { return };
    let kinds: Vec<(DownloadId, FileKind)> = app.downloads.iter().map(|d| (d.id, d.kind)).collect();
    let lookup = |p: DownloadId| kinds.iter().find(|(i, _)| *i == p).map(|(_, k)| *k);
    if !toggle(&mut app.stream_pick, id, kind, lookup) {
        window.push_notification(
            Notification::info(format!("A slideshow takes up to {MAX_PHOTOS} photos at a time.")),
            cx,
        );
    }
    cx.notify();
}

/// Streams one download straight away: a video or song on its own.
pub fn stream_now(app: &mut RustiumApp, id: DownloadId, window: &mut Window, cx: &mut Context<RustiumApp>) {
    app.stream_pick = vec![id];
    start(app, window, cx);
}

/// The bar under the list in stream mode: what is ticked, Cancel and Stream.
pub fn action_bar(app: &RustiumApp, cx: &mut Context<RustiumApp>) -> impl IntoElement {
    let kinds: Vec<FileKind> = app
        .stream_pick
        .iter()
        .filter_map(|id| app.downloads.iter().find(|d| d.id == *id).map(|d| d.kind))
        .collect();
    let (summary, label) = match kinds.as_slice() {
        [] => ("Tick one video or song, or up to 20 photos.".to_string(), "Stream".to_string()),
        [FileKind::Image] => ("1 photo selected".to_string(), "Stream 1 photo".to_string()),
        [kind] => (format!("1 {} selected", noun(*kind).to_lowercase()), format!("Stream {}", noun(*kind).to_lowercase())),
        many => (format!("{} photos selected", many.len()), format!("Stream {} photos", many.len())),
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
                        .label("Cancel")
                        .tooltip_with_action("Leave stream mode", &crate::shortcuts::Back, Some(crate::app::CONTEXT))
                        .on_click(cx.listener(|this, _, _, cx| cancel(this, cx))),
                )
                .child(
                    Button::new("stream-start")
                        .primary()
                        // On a filled button the icon stays a plain dark line.
                        .icon(IconName::Tv)
                        .label(label)
                        .disabled(kinds.is_empty())
                        .tooltip_with_action("Start streaming", &crate::shortcuts::OpenSelected, Some(crate::app::CONTEXT))
                        .on_click(cx.listener(|this, _, window, cx| start(this, window, cx))),
                ),
        )
}

/// The tick circle shown at the start of a row in stream mode: a dark
/// circle edged in the accent, with Rustium's tick once chosen.
pub fn tick(ticked: bool, cx: &App) -> impl IntoElement {
    let t = cx.theme();
    let dark = t.is_dark();
    div()
        .size(px(20.))
        .flex_shrink_0()
        .rounded_full()
        .border_2()
        .border_color(if ticked { t.primary } else { t.border })
        .when(ticked, |this| this.bg(if dark { crate::palette::card() } else { gpui_kit::white() }))
        .flex()
        .items_center()
        .justify_center()
        .when(ticked, |this| this.child(icons::sized(Glyph::Tick, 13., cx)))
}

/// "Video", "Song" or "Photo" for one file.
fn noun(kind: FileKind) -> &'static str {
    match kind {
        FileKind::Video => "Video",
        FileKind::Music => "Song",
        FileKind::Image => "Photo",
        _ => "File",
    }
}

/// Shares exactly the chosen files, leaves stream mode and shows the address to open.
pub fn start(app: &mut RustiumApp, window: &mut Window, cx: &mut Context<RustiumApp>) {
    let server = match share::ensure_server(app) {
        Ok(server) => server,
        Err(err) => {
            window.push_notification(Notification::error(err.to_string()).title("Couldn't start sharing"), cx);
            return;
        }
    };
    let chosen: Vec<(String, std::path::PathBuf, FileKind)> = app
        .stream_pick
        .iter()
        .filter_map(|id| app.downloads.iter().find(|d| d.id == *id))
        .map(|d| (d.file_name.clone(), d.path.clone(), d.kind))
        .collect();
    app.stream_select = false;
    app.stream_pick.clear();
    // Stop sharing whatever was shared before, so the TV shows only this.
    for item in server.items() {
        server.unshare(&item.id);
    }
    // The TV lists shared files newest first, so share in reverse to keep the
    // order they were picked in; the first pick is shared last.
    let mut first = None;
    for (name, path, _) in chosen.iter().rev() {
        match server.share(path.clone(), Some(name.clone())) {
            Ok(item) => {
                first = Some(item);
            }
            Err(err) => {
                window.push_notification(Notification::error(err.to_string()).title(format!("Couldn't share {name}")), cx);
            }
        }
    }
    server.refresh_renderers();
    cx.notify();
    let Some(first) = first else { return };
    let photos = chosen.iter().filter(|c| c.2 == FileKind::Image).count();
    let title = if photos > 1 {
        format!("{photos} photos")
    } else {
        chosen.first().map(|c| c.0.clone()).unwrap_or_default()
    };
    // Several photos open as a slideshow that moves on by itself.
    let slideshow = photos > 1;
    share::show_address(&server, &first, title, slideshow, window, cx);
}

#[cfg(test)]
mod tests {
    use super::{MAX_PHOTOS, toggle};
    use rustium_engine::{DownloadId, FileKind};

    fn kinds(id: DownloadId) -> Option<FileKind> {
        Some(if id.0 >= 100 { FileKind::Image } else { FileKind::Video })
    }

    #[test]
    fn a_video_stands_alone() {
        let mut pick = vec![DownloadId(100), DownloadId(101)];
        assert!(toggle(&mut pick, DownloadId(1), FileKind::Video, kinds));
        assert_eq!(pick, vec![DownloadId(1)]);
        assert!(toggle(&mut pick, DownloadId(2), FileKind::Video, kinds));
        assert_eq!(pick, vec![DownloadId(2)]);
    }

    #[test]
    fn photos_replace_a_video_and_stop_at_the_limit() {
        let mut pick = vec![DownloadId(1)];
        assert!(toggle(&mut pick, DownloadId(100), FileKind::Image, kinds));
        assert_eq!(pick, vec![DownloadId(100)]);
        for i in 101..100 + MAX_PHOTOS as u64 {
            assert!(toggle(&mut pick, DownloadId(i), FileKind::Image, kinds));
        }
        assert_eq!(pick.len(), MAX_PHOTOS);
        assert!(!toggle(&mut pick, DownloadId(999), FileKind::Image, kinds));
        assert_eq!(pick.len(), MAX_PHOTOS);
    }

    #[test]
    fn picking_again_removes_it() {
        let mut pick = vec![DownloadId(100), DownloadId(101)];
        assert!(toggle(&mut pick, DownloadId(100), FileKind::Image, kinds));
        assert_eq!(pick, vec![DownloadId(101)]);
    }
}
