//! Settings > Browser: each browser, whether Rustium's extension reaches the
//! app, and the one action that fits it.
//! - Connect: the browser is here and the extension has never said hello.
//! - Connected: nothing to do; a quiet line says when it was last heard from.
//! - Reinstall: it worked before and something broke (the browser's link to
//!   this copy is wrong, or the extension went quiet).
//! - Not on this computer.
//!
//! Connect sets the browser's link to this copy up (the helper, as in
//! `rustium_handoff::browsers`), then opens the add-on store page. Until the
//! stores list the extension, it saves the extension (built into the app, so
//! it always matches this version and keeps the id the helper allows) and
//! shows the four steps to add it by hand. Other browsers built on Chromium
//! get the same with "Get the extension file". Firefox only takes add-ons
//! Mozilla has signed, so it waits for `FIREFOX_READY`.

use std::path::PathBuf;

use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::clipboard::Clipboard;
use gpui_kit::component::dialog::{DialogClose, DialogFooter};
use gpui_kit::component::notification::Notification;
use gpui_kit::component::{ActiveTheme as _, Sizable as _, StyledExt as _, WindowExt as _, h_flex, v_flex};
use gpui_kit::*;
pub use rustium_handoff::Browser;
use rustium_handoff::{BrowserStatus, State};

use crate::icons::{self, Glyph};

/// The browsers listed by name; other Chromium browsers share one row.
pub const LISTED: [Browser; 6] =
    [Browser::Chrome, Browser::Edge, Browser::Brave, Browser::Opera, Browser::Vivaldi, Browser::Firefox];

/// Firefox only adds add-ons Mozilla has signed. Set to true once the signed
/// add-on is out (Firefox Add-ons, or a signed .xpi on the release page), with
/// its page in `Browser::store_page`.
pub const FIREFOX_READY: bool = false;

/// Every release, with the extension file and its SHA-256, is published here.
pub const RELEASES: &str = "https://github.com/rustium-app/downloader/releases/latest";

/// Where one browser stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Link {
    NotInstalled,
    Connect,
    Connected,
    Reinstall,
    /// Firefox, until its signed add-on is out.
    Soon,
}

#[derive(Clone, Debug)]
pub struct Row {
    pub browser: Browser,
    pub link: Link,
    pub status: Option<BrowserStatus>,
}

/// Each listed browser and its state (read at most every few seconds).
pub fn rows() -> Vec<Row> {
    let all = crate::integrations::browser_status();
    LISTED
        .iter()
        .map(|&browser| {
            let status = all.iter().find(|s| s.browser == browser).cloned();
            Row { browser, link: link(browser, status.as_ref()), status }
        })
        .collect()
}

/// Which state a browser is in. A browser that isn't installed but talked to
/// the app lately (a portable copy) still counts as connected.
pub fn link(browser: Browser, status: Option<&BrowserStatus>) -> Link {
    let Some(status) = status else { return Link::NotInstalled };
    match (status.state(), status.last_seen) {
        (State::Connected, _) => Link::Connected,
        _ if !status.installed => Link::NotInstalled,
        (_, None) if browser.is_firefox() && !FIREFOX_READY => Link::Soon,
        (_, None) => Link::Connect,
        _ => Link::Reinstall,
    }
}

/// The quiet line under a browser: when it was last heard from, or what broke.
pub fn detail(row: &Row) -> Option<String> {
    let status = row.status.as_ref()?;
    let browser = row.browser.name();
    let ago = || status.last_seen.map(heard_ago).unwrap_or_default();
    match row.link {
        Link::Connected => Some(match status.extension_version.as_deref().filter(|v| !v.is_empty()) {
            Some(version) => t!("handoff-detail-version", version = version, ago = ago()),
            None => t!("handoff-detail-heard", ago = ago()),
        }),
        // The computer's own reason (status.setup) is English and technical: the
        // plain sentence is enough, and Reinstall fixes either case.
        Link::Reinstall => Some(match &status.setup {
            Err(_) => t!("settings-browser-broken-note", browser = browser),
            Ok(()) => t!("handoff-detail-still-added", ago = ago(), browser = browser),
        }),
        Link::Soon => Some(t!("settings-browser-firefox-note")),
        Link::Connect | Link::NotInstalled => None,
    }
}

/// "just now", "3 minutes ago", "2 days ago".
fn heard_ago(time: std::time::SystemTime) -> String {
    let secs = time.elapsed().map(|d| d.as_secs()).unwrap_or(0);
    match secs {
        0..60 => t!("handoff-ago-now"),
        60..3600 => t!("handoff-ago-minutes", count = secs / 60),
        3600..86_400 => t!("handoff-ago-hours", count = secs / 3600),
        _ => t!("handoff-ago-days", count = secs / 86_400),
    }
}

/// Connect or Reinstall: sets the browser's link to this copy up again (off
/// the window's thread: it runs the helper once to test it), then opens the
/// store page, or saves the extension and shows how to add it. For Firefox,
/// whose add-on stays put, Reinstall only sets the link up again.
pub fn connect(browser: Browser, window: &mut Window, cx: &mut App) {
    let task = cx.background_executor().spawn(async move { crate::integrations::repair_browser(browser) });
    window
        .spawn(cx, async move |cx| {
            let result = task.await;
            cx.update(|window, cx| match result {
                Err(err) => window.push_notification(
                    Notification::error(err).title(t!("integrations-not-connected", browser = browser.name())),
                    cx,
                ),
                Ok(()) => match browser.store_page() {
                    Some(page) => {
                        if browser.open_in(page).is_err() {
                            cx.open_url(page);
                        }
                    }
                    None if browser.is_firefox() => window.push_notification(
                        Notification::success(t!("integrations-repaired", browser = browser.name()))
                            .title(t!("integrations-repaired-title")),
                        cx,
                    ),
                    None => show_steps(Some(browser), window, cx),
                },
            })
            .ok();
        })
        .detach();
}

/// "Get the extension file": for browsers built on Chromium that aren't
/// listed. Most of them read Chrome's or Chromium's helper settings, which
/// this sets up, then saves the extension and shows the steps.
pub fn get_file(window: &mut Window, cx: &mut App) {
    let task = cx.background_executor().spawn(async { crate::integrations::repair_browser(Browser::Chromium) });
    window
        .spawn(cx, async move |cx| {
            // The steps work even if this browser can't be tested from here.
            let _ = task.await;
            cx.update(|window, cx| show_steps(None, window, cx)).ok();
        })
        .detach();
}

/// The extension's files, built into the app. The manifest keeps its "key",
/// so a browser that loads the folder gives it the id the helper allows
/// (`rustium_handoff::CHROMIUM_IDS[0]`).
const FILES: &[(&str, &[u8])] = &[
    ("manifest.json", include_bytes!("../../../../extension/manifest.chromium.json")),
    ("background.js", include_bytes!("../../../../extension/src/background.js")),
    ("content.js", include_bytes!("../../../../extension/src/content.js")),
    ("grabber.js", include_bytes!("../../../../extension/src/grabber.js")),
    ("popup.html", include_bytes!("../../../../extension/src/popup.html")),
    ("popup.css", include_bytes!("../../../../extension/src/popup.css")),
    ("popup.js", include_bytes!("../../../../extension/src/popup.js")),
    ("logo.svg", include_bytes!("../../../../extension/src/logo.svg")),
    ("icons/16.png", include_bytes!("../../../../extension/src/icons/16.png")),
    ("icons/32.png", include_bytes!("../../../../extension/src/icons/32.png")),
    ("icons/48.png", include_bytes!("../../../../extension/src/icons/48.png")),
    ("icons/128.png", include_bytes!("../../../../extension/src/icons/128.png")),
];

/// Where the extension is saved: in the app's own data folder, which stays
/// put, because the browser loads the extension from there every time.
pub fn extension_folder() -> PathBuf {
    crate::data_dir().join("extension").join("chromium")
}

/// Writes the extension's files (only those that changed), so the folder
/// always matches this version of the app.
pub fn save_extension() -> std::io::Result<PathBuf> {
    let folder = extension_folder();
    for (name, bytes) in FILES {
        let path = folder.join(name);
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir)?;
        }
        if std::fs::read(&path).ok().as_deref() != Some(*bytes) {
            std::fs::write(&path, bytes)?;
        }
    }
    Ok(folder)
}

/// The four steps to add the saved extension by hand: in `browser`, or in
/// "your browser" for the ones not listed.
pub fn show_steps(browser: Option<Browser>, window: &mut Window, cx: &mut App) {
    let folder = match save_extension() {
        Ok(folder) => folder,
        Err(err) => {
            window.push_notification(Notification::error(t!("ext-save-failed", error = err.to_string())), cx);
            return;
        }
    };
    window.open_dialog(cx, move |dialog, _, cx| {
        let title = match browser {
            Some(b) => t!("ext-steps-title", browser = b.name()),
            None => t!("ext-steps-title-other"),
        };
        dialog
            .title(title)
            .w(px(520.))
            .child(steps(browser, &folder, cx))
            .footer(DialogFooter::new().child(DialogClose::new().child(Button::new("ext-done").primary().label(t!("tv-done")))))
    });
}

fn steps(browser: Option<Browser>, folder: &std::path::Path, cx: &App) -> Div {
    let t = cx.theme();
    let muted = t.muted_foreground;
    let page = browser.map_or("chrome://extensions", |b| b.extensions_url());
    let first = match browser {
        Some(b) => step(1, t!("ext-steps-open", browser = b.name(), page = page), Some(h_flex().child(open_button(b, page)).into_any_element()), cx),
        None => step(1, t!("ext-steps-open-other", page = page), None, cx),
    };
    let path: SharedString = folder.display().to_string().into();
    let reveal = folder.to_path_buf();
    let folder_row = h_flex()
        .w_full()
        .gap_2()
        .px_3()
        .py_2()
        .rounded(t.radius)
        .bg(t.muted)
        .child(icons::sized(Glyph::Folder, 16., cx))
        .child(div().flex_1().min_w_0().truncate().text_sm().child(path.clone()))
        .child(Clipboard::new("ext-copy-folder").value(path))
        .child(
            Button::new("ext-show-folder")
                .ghost()
                .xsmall()
                .label(t!("ext-steps-show-folder"))
                .tooltip(t!("ext-steps-show-folder-tip"))
                .on_click(move |_, _, cx| cx.open_with_system(&reveal)),
        )
        .into_any_element();
    let last = match browser {
        Some(b) => t!("ext-steps-done", browser = b.name()),
        None => t!("ext-steps-done-other"),
    };
    v_flex()
        .gap_4()
        .child(first)
        .child(step(2, t!("ext-steps-developer"), None, cx))
        .child(step(3, t!("ext-steps-load"), Some(folder_row), cx))
        .child(step(4, last, None, cx))
        .child(
            h_flex()
                .gap_2()
                .child(div().flex_1().text_xs().text_color(muted).child(t!("ext-steps-github")))
                .child(
                    Button::new("ext-release-page")
                        .ghost()
                        .xsmall()
                        .label(t!("ext-steps-github-button"))
                        .tooltip(t!("ext-steps-github-tip"))
                        .on_click(|_, _, cx| cx.open_url(RELEASES)),
                ),
        )
}

fn open_button(browser: Browser, page: &'static str) -> AnyElement {
    Button::new("ext-open-page")
        .outline()
        .small()
        .label(t!("ext-steps-open-button"))
        .tooltip(t!("ext-steps-open-tip", browser = browser.name(), page = page))
        .on_click(move |_, window, cx| {
            if let Err(err) = browser.open_in(page) {
                window.push_notification(
                    Notification::error(t!("ext-open-failed", browser = browser.name(), error = err.to_string())),
                    cx,
                );
            }
        })
        .into_any_element()
}

/// One numbered step: its words, and a control under them when it has one.
fn step(number: usize, text: String, extra: Option<AnyElement>, cx: &App) -> Div {
    let t = cx.theme();
    h_flex()
        .items_start()
        .gap_3()
        .child(
            div()
                .flex_shrink_0()
                .size(px(22.))
                .rounded_full()
                .bg(t.muted)
                .flex()
                .items_center()
                .justify_center()
                .text_xs()
                .font_semibold()
                .child(number.to_string()),
        )
        .child(
            v_flex()
                .flex_1()
                .min_w_0()
                .gap_2()
                .pt(px(2.))
                .child(div().text_sm().child(text))
                .children(extra),
        )
}

#[cfg(test)]
mod tests {
    use super::{link, Browser, BrowserStatus, Link, FILES, FIREFOX_READY};
    use std::time::{Duration, SystemTime};

    fn status(installed: bool, setup: Result<(), String>, seen_ago: Option<u64>) -> BrowserStatus {
        BrowserStatus {
            browser: Browser::Chrome,
            installed,
            setup,
            last_seen: seen_ago.map(|s| SystemTime::now() - Duration::from_secs(s)),
            extension_version: Some("0.1.0".into()),
        }
    }

    #[test]
    fn each_state_has_one_action() {
        let chrome = Browser::Chrome;
        assert_eq!(link(chrome, None), Link::NotInstalled);
        assert_eq!(link(chrome, Some(&status(false, Ok(()), None))), Link::NotInstalled);
        // Installed, never heard from: Connect, even before the helper is set up.
        assert_eq!(link(chrome, Some(&status(true, Ok(()), None))), Link::Connect);
        assert_eq!(link(chrome, Some(&status(true, Err("moved".into()), None))), Link::Connect);
        assert_eq!(link(chrome, Some(&status(true, Ok(()), Some(60)))), Link::Connected);
        // A portable copy that talks to the app is connected too.
        assert_eq!(link(chrome, Some(&status(false, Ok(()), Some(60)))), Link::Connected);
        // Worked before, broken now: Reinstall.
        assert_eq!(link(chrome, Some(&status(true, Err("moved".into()), Some(60)))), Link::Reinstall);
        assert_eq!(link(chrome, Some(&status(true, Ok(()), Some(30 * 86_400)))), Link::Reinstall);
        // Firefox waits for Mozilla's signature.
        let firefox = BrowserStatus { browser: Browser::Firefox, ..status(true, Ok(()), None) };
        assert_eq!(link(Browser::Firefox, Some(&firefox)), if FIREFOX_READY { Link::Connect } else { Link::Soon });
    }

    #[test]
    fn the_saved_extension_keeps_its_id() {
        let manifest: serde_json::Value = serde_json::from_slice(FILES[0].1).unwrap();
        assert!(manifest["key"].as_str().is_some_and(|k| !k.is_empty()), "the unpacked id comes from the key");
        assert_eq!(manifest["manifest_version"], 3);
        // Every file the manifest names is in the list.
        let names: Vec<&str> = FILES.iter().map(|(n, _)| *n).collect();
        for needed in ["background.js", "content.js", "grabber.js", "popup.html", "icons/128.png"] {
            assert!(names.contains(&needed), "{needed} is missing");
        }
    }
}
