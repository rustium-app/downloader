//! What the main window does for the shortcuts in `shortcuts.rs` that the
//! older code does not already handle. `listen` hangs every handler on the
//! window's root, in one call from `app.rs`.

use gpui_kit::component::notification::Notification;
use gpui_kit::component::WindowExt as _;
use gpui_kit::*;
use rustium_engine::{DownloadId, DownloadState, FileKind, Source};

use crate::app::{Filter, RustiumApp};
use crate::details::DetailsTab;
use crate::dashboard::Range;
use crate::shortcuts::*;
use crate::{limits, settings, shortcut_sheet, stream_picker, tour, tv};

/// Adds every handler to the window's root element.
pub fn listen(el: Stateful<Div>, cx: &Context<RustiumApp>) -> Stateful<Div> {
    el.on_action(cx.listener(|this, _: &OpenSettings, window, cx| settings::open(this, None, window, cx)))
        .on_action(cx.listener(|_, _: &ShowShortcuts, window, cx| shortcut_sheet::open(window, cx)))
        .on_action(cx.listener(|this, _: &StreamMode, window, cx| tv::open(this, window, cx)))
        .on_action(cx.listener(|this, _: &SpeedLimits, window, cx| limits::open(this, limits::Target::All, window, cx)))
        .on_action(cx.listener(|this, _: &TakeTour, _, cx| tour::start(this, cx)))
        .on_action(cx.listener(|this, _: &ShowDashboard, _, cx| this.open_dashboard(cx)))
        .on_action(cx.listener(|this, _: &ShowSpeedTest, _, cx| this.open_speed_test(cx)))
        .on_action(cx.listener(|this, _: &ShowAll, _, cx| this.set_filter(Filter::All, cx)))
        .on_action(cx.listener(|this, _: &ShowActive, _, cx| this.set_filter(Filter::Active, cx)))
        .on_action(cx.listener(|this, _: &ShowCompleted, _, cx| this.set_filter(Filter::Completed, cx)))
        .on_action(cx.listener(|this, _: &ShowVideos, _, cx| this.set_filter(Filter::Kind(FileKind::Video), cx)))
        .on_action(cx.listener(|this, _: &ShowMusic, _, cx| this.set_filter(Filter::Kind(FileKind::Music), cx)))
        .on_action(cx.listener(|this, _: &ShowDocuments, _, cx| this.set_filter(Filter::Kind(FileKind::Document), cx)))
        .on_action(cx.listener(|this, _: &ShowArchives, _, cx| this.set_filter(Filter::Kind(FileKind::Archive), cx)))
        .on_action(cx.listener(|this, _: &ShowPrograms, _, cx| this.set_filter(Filter::Kind(FileKind::Program), cx)))
        .on_action(cx.listener(|this, _: &ShowImages, _, cx| this.set_filter(Filter::Kind(FileKind::Image), cx)))
        .on_action(cx.listener(|this, _: &ToggleSelected, _, cx| toggle(this, cx)))
        .on_action(cx.listener(|this, _: &OpenSelected, window, cx| open(this, window, cx)))
        .on_action(cx.listener(|this, _: &RevealSelected, _, cx| reveal(this, cx)))
        .on_action(cx.listener(|this, _: &RemoveSelected, _, cx| {
            if let Some(id) = target(this) {
                this.remove(id, false, cx);
            }
        }))
        .on_action(cx.listener(|this, _: &StreamSelected, window, cx| stream(this, window, cx)))
        .on_action(cx.listener(|this, _: &TabOverview, _, cx| tab(this, DetailsTab::Overview, cx)))
        .on_action(cx.listener(|this, _: &TabFlow, _, cx| tab(this, DetailsTab::Flow, cx)))
        .on_action(cx.listener(|this, _: &TabFiles, _, cx| tab(this, DetailsTab::Files, cx)))
        .on_action(cx.listener(|this, _: &TabTrackers, _, cx| tab(this, DetailsTab::Trackers, cx)))
        .on_action(cx.listener(|this, _: &RangeHours, _, cx| range(this, Range::Hours, cx)))
        .on_action(cx.listener(|this, _: &RangeDays, _, cx| range(this, Range::Days, cx)))
        .on_action(cx.listener(|this, _: &Back, _, cx| back(this, cx)))
        .on_action(cx.listener(|this, _: &TourNext, _, cx| step(this, 1, cx)))
        .on_action(cx.listener(|this, _: &TourBack, _, cx| step(this, -1, cx)))
        .on_action(cx.listener(|this, _: &Network1, window, cx| network(this, 0, window, cx)))
        .on_action(cx.listener(|this, _: &Network2, window, cx| network(this, 1, window, cx)))
        .on_action(cx.listener(|this, _: &Network3, window, cx| network(this, 2, window, cx)))
        .on_action(cx.listener(|this, _: &Network4, window, cx| network(this, 3, window, cx)))
        .on_action(cx.listener(|this, _: &Network5, window, cx| network(this, 4, window, cx)))
}

/// The download a one-download shortcut acts on: the row under the pointer,
/// else the one in the details panel.
fn target(app: &RustiumApp) -> Option<DownloadId> {
    crate::shortcuts::hovered_row()
        .filter(|id| app.downloads.iter().any(|d| d.id == *id))
        .or(app.selected)
}

fn toggle(app: &mut RustiumApp, cx: &mut Context<RustiumApp>) {
    let Some(id) = target(app) else { return };
    let Some(d) = app.downloads.iter().find(|d| d.id == id) else { return };
    match d.state {
        DownloadState::Paused | DownloadState::Failed(_) => app.resume(id, cx),
        DownloadState::Completed => {}
        _ => app.pause(id, cx),
    }
}

/// Opens the finished file; in stream mode, starts streaming what is ticked.
fn open(app: &mut RustiumApp, window: &mut Window, cx: &mut Context<RustiumApp>) {
    if app.stream_select {
        stream_picker::start(app, window, cx);
        return;
    }
    let Some(id) = target(app) else { return };
    if let Some(d) = app.downloads.iter().find(|d| d.id == id && d.state == DownloadState::Completed) {
        cx.open_with_system(&d.path);
    }
}

fn reveal(app: &mut RustiumApp, cx: &mut Context<RustiumApp>) {
    let Some(id) = target(app) else { return };
    if let Some(d) = app.downloads.iter().find(|d| d.id == id) {
        let folder = d.path.parent().map(|p| p.to_path_buf()).unwrap_or_default();
        cx.reveal_path(if d.path.exists() { &d.path } else { &folder });
    }
}

fn stream(app: &mut RustiumApp, window: &mut Window, cx: &mut Context<RustiumApp>) {
    let Some(id) = target(app) else { return };
    let Some(d) = app.downloads.iter().find(|d| d.id == id) else { return };
    if !stream_picker::can_stream(d) {
        window.push_notification(
            Notification::info("Only finished videos, songs and photos can be streamed.").title("Nothing to stream here"),
            cx,
        );
        return;
    }
    if d.kind == FileKind::Image {
        stream_picker::begin(app, Some(id), cx);
    } else {
        stream_picker::stream_now(app, id, window, cx);
    }
}

fn tab(app: &mut RustiumApp, tab: DetailsTab, cx: &mut Context<RustiumApp>) {
    if app.selected.is_none() {
        return;
    }
    let torrent = app.details.as_ref().is_some_and(|_| {
        app.downloads.iter().any(|d| Some(d.id) == app.selected && d.source == Source::Torrent)
    });
    if matches!(tab, DetailsTab::Files | DetailsTab::Trackers) && !torrent {
        return;
    }
    app.set_details_tab(tab, cx);
}

fn range(app: &mut RustiumApp, range: Range, cx: &mut Context<RustiumApp>) {
    if app.on_dashboard() {
        app.dash.range = range;
        cx.notify();
    }
}

/// Esc: leaves the tour, then stream mode, then closes the details panel.
fn back(app: &mut RustiumApp, cx: &mut Context<RustiumApp>) {
    if app.tour.is_some() {
        tour::finish(app, cx);
    } else if app.stream_select {
        stream_picker::cancel(app, cx);
    } else if app.selected.is_some() && app.on_list() {
        app.close_details(cx);
    } else if app.on_speed_test() {
        // Back to where the page was opened from.
        app.speed.open = false;
        cx.notify();
    } else {
        cx.propagate();
    }
}

fn step(app: &mut RustiumApp, by: isize, cx: &mut Context<RustiumApp>) {
    match app.tour {
        Some(ix) => tour::go(app, ix.saturating_add_signed(by), cx),
        None => cx.propagate(),
    }
}

fn network(app: &mut RustiumApp, index: usize, window: &mut Window, cx: &mut Context<RustiumApp>) {
    if let Some(net) = app.networks.get(index).cloned() {
        app.set_network_enabled(&net.id, !net.enabled, window, cx);
    }
}
