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

fn count(n: usize, one: &str, many: &str) -> String {
    if n == 1 { format!("1 {one}") } else { format!("{n} {many}") }
}

pub fn run(app: &mut RustiumApp, intent: Intent, window: &mut Window, cx: &mut Context<RustiumApp>) -> Done {
    app.refresh(cx);
    let find = |app: &RustiumApp, id| app.downloads.iter().find(|d| d.id == id).cloned();
    let gone = || refused("That download is no longer on the list");
    match intent {
        Intent::PauseAll => {
            let n = app.downloads.iter().filter(|d| is_active(&d.state)).count();
            if n == 0 {
                return refused("Nothing is downloading");
            }
            app.engine.pause_all();
            app.refresh(cx);
            said(format!("Paused {}", count(n, "download", "downloads")))
        }
        Intent::ResumeAll => {
            let n = app.downloads.iter().filter(|d| matches!(d.state, DownloadState::Paused | DownloadState::Failed(_))).count();
            if n == 0 {
                return refused("Nothing is paused");
            }
            app.engine.resume_all();
            app.refresh(cx);
            said(format!("Resumed {}", count(n, "download", "downloads")))
        }
        Intent::Pause(id) => {
            let Some(d) = find(app, id) else { return gone() };
            let name = short_name(&d.file_name);
            match d.state {
                DownloadState::Completed => refused(format!("{name} is already done")),
                DownloadState::Paused | DownloadState::Failed(_) => refused(format!("{name} is already paused")),
                _ => {
                    app.pause(id, cx);
                    said(format!("Paused {name}"))
                }
            }
        }
        Intent::Resume(id) => {
            let Some(d) = find(app, id) else { return gone() };
            let name = short_name(&d.file_name);
            match d.state {
                DownloadState::Completed => refused(format!("{name} is already done")),
                DownloadState::Paused | DownloadState::Failed(_) => {
                    app.resume(id, cx);
                    said(format!("Resumed {name}"))
                }
                _ => refused(format!("{name} is already downloading")),
            }
        }
        Intent::Cancel(id) => {
            let Some(d) = find(app, id) else { return gone() };
            let name = short_name(&d.file_name);
            if d.state == DownloadState::Completed {
                return refused(format!("{name} is already done. Its menu can remove it"));
            }
            // As the row's Remove button: off the list, the file left alone.
            app.remove(id, false, cx);
            said(format!("Cancelled {name}"))
        }
        Intent::Finish(Some(id)) => {
            let Some(d) = find(app, id) else { return gone() };
            let name = short_name(&d.file_name);
            let left = d.total.map(|t| format::bytes(t.saturating_sub(d.downloaded)));
            match (&d.state, d.eta_secs) {
                (DownloadState::Completed, _) => said(format!("{name} is done")),
                (DownloadState::Downloading, Some(eta)) => said(format!("{name} finishes in about {}", about(eta))),
                (DownloadState::Paused, _) => said(match left {
                    Some(left) => format!("{name} is paused with {left} to go"),
                    None => format!("{name} is paused"),
                }),
                (DownloadState::Failed(why), _) => refused(format!("{name} stopped: {why}")),
                (DownloadState::Queued, _) => said(format!("{name} is waiting its turn")),
                _ => said(format!("{name} is starting, no time yet")),
            }
        }
        Intent::Finish(None) => {
            let running: Vec<_> = app.downloads.iter().filter(|d| is_active(&d.state)).collect();
            if running.is_empty() {
                return said("Nothing is downloading");
            }
            match running.iter().filter_map(|d| d.eta_secs).max() {
                Some(eta) => said(format!("Everything finishes in about {}", about(eta))),
                None => said(format!("{} on the way, no time yet", count(running.len(), "download", "downloads"))),
            }
        }
        Intent::Left => {
            let left: Vec<_> = app.downloads.iter().filter(|d| d.state != DownloadState::Completed).collect();
            if left.is_empty() {
                return said("Nothing left. All done");
            }
            let bytes: u64 = left.iter().filter_map(|d| d.total.map(|t| t.saturating_sub(d.downloaded))).sum();
            let eta = left.iter().filter(|d| is_active(&d.state)).filter_map(|d| d.eta_secs).max();
            let mut reply = format!("{} left", count(left.len(), "download", "downloads"));
            if bytes > 0 {
                reply.push_str(&format!(", {} to go", format::bytes(bytes)));
            }
            if let Some(eta) = eta {
                reply.push_str(&format!(", about {}", about(eta)));
            }
            said(reply)
        }
        Intent::DownloadCopied => {
            let text = {
                let _busy = crate::watchdog::doing("reading the clipboard");
                cx.read_from_clipboard().and_then(|item| item.text()).unwrap_or_default()
            };
            let links: Vec<String> = text.split_whitespace().filter(|w| is_link(w)).map(str::to_string).collect();
            if links.is_empty() {
                return refused("No download link on the clipboard");
            }
            let started = links.iter().filter(|link| app.start_download(link, window, cx)).count();
            if started == 0 {
                return refused("That link can't be downloaded");
            }
            said(format!("Started {}", count(started, "download", "downloads")))
        }
        Intent::Stream(id) => {
            let Some(d) = find(app, id) else { return gone() };
            let name = short_name(&d.file_name);
            if d.state != DownloadState::Completed {
                return refused(format!("{name} is still downloading"));
            }
            if !stream_picker::can_stream(&d) {
                return refused(format!("{name} can't play on a TV"));
            }
            stream_picker::stream_now(app, id, window, cx);
            Done { reply: format!("Streaming {name}"), close: true, ok: true }
        }
        Intent::PickStream => {
            if !app.downloads.iter().any(stream_picker::can_stream) {
                return refused("Nothing finished to watch yet");
            }
            stream_picker::begin(app, None, cx);
            Done { reply: "Pick what to watch".into(), close: true, ok: true }
        }
        Intent::OpenFolder(Some(id)) => {
            let Some(d) = find(app, id) else { return gone() };
            let folder = d.path.parent().map(|p| p.to_path_buf()).unwrap_or_default();
            cx.reveal_path(if d.path.exists() { &d.path } else { &folder });
            said(format!("Showing {}", short_name(&d.file_name)))
        }
        Intent::OpenFolder(None) => {
            let folder = super::download_dir();
            let _ = std::fs::create_dir_all(&folder);
            cx.open_with_system(&folder);
            said("Opened the downloads folder")
        }
        Intent::Limit(bps) => {
            let now = app.engine.global_limits();
            app.engine.set_global_limits(SpeedLimits { down_bps: bps.unwrap_or(0), up_bps: now.up_bps });
            app.refresh(cx);
            match bps {
                Some(bps) => said(format!("Speed limit {}", format::limit(bps))),
                None => said("No speed limit"),
            }
        }
        Intent::OnlyWifi => {
            let wifi: Vec<_> = app.networks.iter().filter(|n| n.kind == NetworkKind::WiFi).map(|n| n.id.clone()).collect();
            if wifi.is_empty() {
                return refused("No Wi-Fi network on this computer");
            }
            // Wi-Fi on first, so a network is always left on.
            for id in &wifi {
                app.set_network_enabled(id, true, window, cx);
            }
            let others: Vec<_> = app.networks.iter().filter(|n| n.kind != NetworkKind::WiFi && n.enabled).map(|n| n.id.clone()).collect();
            for id in &others {
                app.set_network_enabled(id, false, window, cx);
            }
            said("Using only Wi-Fi")
        }
        Intent::EveryNetwork => {
            let off: Vec<_> = app.networks.iter().filter(|n| !n.enabled).map(|n| n.id.clone()).collect();
            for id in &off {
                app.set_network_enabled(id, true, window, cx);
            }
            match app.networks.len() {
                0 | 1 => said("Using your one network"),
                n => said(format!("Using all {n} networks")),
            }
        }
        Intent::Help => said("Try \"pause all\", \"what is left\" or \"stream the movie to the TV\""),
    }
}

/// A time to finish, rounded the way people say it.
fn about(secs: u64) -> String {
    match secs {
        0..=59 => "a minute".into(),
        60..=5399 => {
            let minutes = (secs + 30) / 60;
            if minutes == 1 { "1 minute".into() } else { format!("{minutes} minutes") }
        }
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
