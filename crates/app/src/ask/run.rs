//! Running a command. Each one goes through the same code as its button or
//! menu item, so typing, speaking and clicking always agree, and the reply
//! is a few plain words.

use gpui_kit::*;
use rustium_engine::{DownloadState, NetworkKind, SpeedLimits};

use super::intent::{Intent, short_name};
use crate::app::{RustiumApp, is_active, is_link};
use crate::{format, stream_picker};

/// What running a command did.
pub struct Done {
    pub reply: String,
    /// Close the bar: the command opened something the person needs to see.
    pub close: bool,
    /// It went as asked (the face brightens), or it could not (warm tint).
    pub ok: bool,
}

fn said(reply: impl Into<String>) -> Done {
    Done { reply: reply.into(), close: false, ok: true }
}

fn refused(reply: impl Into<String>) -> Done {
    Done { reply: reply.into(), close: false, ok: false }
}

pub fn run(app: &mut RustiumApp, intent: Intent, window: &mut Window, cx: &mut Context<RustiumApp>) -> Done {
    app.refresh(cx);
    let find = |app: &RustiumApp, id| app.downloads.iter().find(|d| d.id == id).cloned();
    let gone = || refused(t!("ask-gone"));
    match intent {
        Intent::PauseAll => {
            let n = app.downloads.iter().filter(|d| is_active(&d.state)).count();
            if n == 0 {
                return refused(t!("ask-nothing-downloading"));
            }
            app.engine.pause_all();
            app.refresh(cx);
            said(t!("ask-paused-count", count = n))
        }
        Intent::ResumeAll => {
            let n = app.downloads.iter().filter(|d| matches!(d.state, DownloadState::Paused | DownloadState::Failed(_))).count();
            if n == 0 {
                return refused(t!("ask-nothing-paused"));
            }
            app.engine.resume_all();
            app.refresh(cx);
            said(t!("ask-resumed-count", count = n))
        }
        Intent::Pause(id) => {
            let Some(d) = find(app, id) else { return gone() };
            let name = short_name(&d.file_name);
            match d.state {
                DownloadState::Completed => refused(t!("ask-already-done", name = name)),
                DownloadState::Paused | DownloadState::Failed(_) => refused(t!("ask-already-paused", name = name)),
                _ => {
                    app.pause(id, cx);
                    said(t!("ask-paused-one", name = name))
                }
            }
        }
        Intent::Resume(id) => {
            let Some(d) = find(app, id) else { return gone() };
            let name = short_name(&d.file_name);
            match d.state {
                DownloadState::Completed => refused(t!("ask-already-done", name = name)),
                DownloadState::Paused | DownloadState::Failed(_) => {
                    app.resume(id, cx);
                    said(t!("ask-resumed-one", name = name))
                }
                _ => refused(t!("ask-already-downloading", name = name)),
            }
        }
        Intent::Cancel(id) => {
            let Some(d) = find(app, id) else { return gone() };
            let name = short_name(&d.file_name);
            if d.state == DownloadState::Completed {
                return refused(t!("ask-cancel-done", name = name));
            }
            // As the row's Remove button: off the list, the file left alone.
            app.remove(id, false, cx);
            said(t!("ask-cancelled", name = name))
        }
        Intent::Finish(Some(id)) => {
            let Some(d) = find(app, id) else { return gone() };
            let name = short_name(&d.file_name);
            let left = d.total.map(|t| format::bytes(t.saturating_sub(d.downloaded)));
            match (&d.state, d.eta_secs) {
                (DownloadState::Completed, _) => said(t!("ask-finish-done", name = name)),
                (DownloadState::Downloading, Some(eta)) => said(t!("ask-finish-in", name = name, time = about(eta))),
                (DownloadState::Paused, _) => said(match left {
                    Some(left) => t!("ask-finish-paused-left", name = name, size = left),
                    None => t!("ask-finish-paused", name = name),
                }),
                (DownloadState::Failed(why), _) => refused(t!("ask-finish-failed", name = name, reason = why.to_string())),
                (DownloadState::Queued, _) => said(t!("ask-finish-queued", name = name)),
                _ => said(t!("ask-finish-starting", name = name)),
            }
        }
        Intent::Finish(None) => {
            let running: Vec<_> = app.downloads.iter().filter(|d| is_active(&d.state)).collect();
            if running.is_empty() {
                return said(t!("ask-nothing-downloading"));
            }
            match running.iter().filter_map(|d| d.eta_secs).max() {
                Some(eta) => said(t!("ask-all-finish-in", time = about(eta))),
                None => said(t!("ask-all-no-time", count = running.len())),
            }
        }
        Intent::Left => {
            let left: Vec<_> = app.downloads.iter().filter(|d| d.state != DownloadState::Completed).collect();
            if left.is_empty() {
                return said(t!("ask-nothing-left"));
            }
            let bytes: u64 = left.iter().filter_map(|d| d.total.map(|t| t.saturating_sub(d.downloaded))).sum();
            let eta = left.iter().filter(|d| is_active(&d.state)).filter_map(|d| d.eta_secs).max();
            let count = left.len();
            said(match ((bytes > 0).then(|| format::bytes(bytes)), eta.map(about)) {
                (None, None) => t!("ask-left", count = count),
                (Some(size), None) => t!("ask-left-size", count = count, size = size),
                (None, Some(time)) => t!("ask-left-time", count = count, time = time),
                (Some(size), Some(time)) => t!("ask-left-size-time", count = count, size = size, time = time),
            })
        }
        Intent::DownloadCopied => {
            let text = {
                let _busy = crate::watchdog::doing("reading the clipboard");
                cx.read_from_clipboard().and_then(|item| item.text()).unwrap_or_default()
            };
            let links: Vec<String> = text.split_whitespace().filter(|w| is_link(w)).map(str::to_string).collect();
            if links.is_empty() {
                return refused(t!("ask-no-link"));
            }
            let started = links.iter().filter(|link| app.start_download(link, window, cx)).count();
            if started == 0 {
                return refused(t!("ask-bad-link"));
            }
            said(t!("ask-started-count", count = started))
        }
        Intent::Stream(id) => {
            let Some(d) = find(app, id) else { return gone() };
            let name = short_name(&d.file_name);
            if d.state != DownloadState::Completed {
                return refused(t!("ask-still-downloading", name = name));
            }
            if !stream_picker::can_stream(&d) {
                return refused(t!("ask-cant-play", name = name));
            }
            stream_picker::stream_now(app, id, window, cx);
            Done { reply: t!("ask-streaming", name = name), close: true, ok: true }
        }
        Intent::PickStream => {
            if !app.downloads.iter().any(stream_picker::can_stream) {
                return refused(t!("ask-nothing-to-watch"));
            }
            stream_picker::begin(app, None, cx);
            Done { reply: t!("ask-pick-watch"), close: true, ok: true }
        }
        Intent::OpenFolder(Some(id)) => {
            let Some(d) = find(app, id) else { return gone() };
            let folder = d.path.parent().map(|p| p.to_path_buf()).unwrap_or_default();
            cx.reveal_path(if d.path.exists() { &d.path } else { &folder });
            said(t!("ask-showing", name = short_name(&d.file_name)))
        }
        Intent::OpenFolder(None) => {
            let folder = super::download_dir();
            let _ = std::fs::create_dir_all(&folder);
            cx.open_with_system(&folder);
            said(t!("ask-opened-folder"))
        }
        Intent::Limit(bps) => {
            let now = app.engine.global_limits();
            app.engine.set_global_limits(SpeedLimits { down_bps: bps.unwrap_or(0), up_bps: now.up_bps });
            app.refresh(cx);
            match bps {
                Some(bps) => said(t!("ask-limit-set", speed = format::limit(bps))),
                None => said(t!("ask-limit-off")),
            }
        }
        Intent::OnlyWifi => {
            let wifi: Vec<_> = app.networks.iter().filter(|n| n.kind == NetworkKind::WiFi).map(|n| n.id.clone()).collect();
            if wifi.is_empty() {
                return refused(t!("ask-no-wifi"));
            }
            // Wi-Fi on first, so a network is always left on.
            for id in &wifi {
                app.set_network_enabled(id, true, window, cx);
            }
            let others: Vec<_> = app.networks.iter().filter(|n| n.kind != NetworkKind::WiFi && n.enabled).map(|n| n.id.clone()).collect();
            for id in &others {
                app.set_network_enabled(id, false, window, cx);
            }
            said(t!("ask-only-wifi-done"))
        }
        Intent::EveryNetwork => {
            let off: Vec<_> = app.networks.iter().filter(|n| !n.enabled).map(|n| n.id.clone()).collect();
            for id in &off {
                app.set_network_enabled(id, true, window, cx);
            }
            match app.networks.len() {
                0 | 1 => said(t!("ask-one-network")),
                n => said(t!("ask-all-networks", count = n)),
            }
        }
        Intent::Help => said(t!(
            "ask-help",
            first = t!("ask-example-pause-all"),
            second = t!("ask-example-what-is-left"),
            third = t!("ask-example-stream-movie")
        )),
    }
}

/// A time to finish, rounded the way people say it.
fn about(secs: u64) -> String {
    match secs {
        0..=59 => t!("ask-about-a-minute"),
        60..=5399 => t!("ask-about-minutes", count = (secs + 30) / 60),
        _ => format::duration(secs.div_ceil(60) * 60),
    }
}

#[cfg(test)]
mod tests {
    use super::about;

    #[test]
    fn times_read_like_speech() {
        assert_eq!(about(20), "a minute");
        assert_eq!(about(89), "1 minute");
        assert_eq!(about(300), "5 minutes");
        assert_eq!(about(7300), "2 h 2 min");
    }
}
