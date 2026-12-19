//! Settings > Downloads (where files go, how many run, connections and
//! retries) and, in editions with video sites, Settings > Video sites.

use gpui_kit::*;

use super::page_general::v_flex_page;
use super::prefs::{self, KIND_FOLDERS, update};
use super::ui::{card, folder_control, heading, row, stepper, text_row};
use super::{Section, SettingsWindow};
use crate::theme;

pub fn render(_: &mut SettingsWindow, _: &mut Window, cx: &mut Context<SettingsWindow>) -> AnyElement {
    let d = prefs::get(cx).downloads.clone();
    // The folder the engine really uses (a test run has its own).
    let main = cx.global::<prefs::Store>().engine.folders().default;
    let mut folders = card(Some(t!("settings-downloads-where")), cx).child(row(
        true,
        t!("settings-downloads-main"),
        Some(t!("settings-downloads-main-note").into()),
        folder_control("folder-main", &main, false, |path, _, cx| update(cx, |p| p.downloads.folder = path), cx),
        cx,
    ));
    for (ix, kind) in KIND_FOLDERS.iter().copied().enumerate() {
        let own = d.kind_folder(kind).cloned();
        let shown = own.clone().unwrap_or_else(|| main.clone());
        let note = if own.is_some() { None } else { Some(t!("settings-downloads-same-as-main").into()) };
        folders = folders.child(row(
            false,
            theme::kind_label(kind),
            note,
            folder_control(FOLDER_IDS[ix], &shown, own.is_some(), move |path, _, cx| update(cx, |p| p.downloads.set_kind_folder(kind, path)), cx),
            cx,
        ));
    }
    let connections = d.connections as u64;
    v_flex_page()
        .child(heading(Section::Downloads.title(), t!("settings-downloads-line"), cx))
        .child(folders)
        .child(
            card(Some(t!("settings-downloads-speed")), cx)
                .child(row(
                    true,
                    t!("settings-downloads-at-once"),
                    Some(t!("settings-downloads-at-once-note").into()),
                    stepper("max-active", d.max_active as u64, 1, 10, d.max_active.to_string(), |n, _, cx| {
                        update(cx, |p| p.downloads.max_active = n as usize)
                    }, cx),
                    cx,
                ))
                .child(row(
                    false,
                    t!("settings-downloads-connections"),
                    Some(t!("settings-downloads-connections-note").into()),
                    stepper("connections", connections, 1, 16, connections.to_string(), |n, _, cx| {
                        update(cx, |p| p.downloads.connections = n as usize)
                    }, cx),
                    cx,
                ))
                .child(row(
                    false,
                    t!("settings-downloads-retries"),
                    Some(t!("settings-downloads-retries-note").into()),
                    stepper("retries", u64::from(d.retries), 1, 20, d.retries.to_string(), |n, _, cx| {
                        update(cx, |p| p.downloads.retries = n as u32)
                    }, cx),
                    cx,
                ))
                .child(text_row(false, t!("settings-downloads-apply-note"), cx)),
        )
        .into_any_element()
}

const FOLDER_IDS: [&str; 5] = ["folder-videos", "folder-music", "folder-documents", "folder-programs", "folder-archives"];

/// Settings > Video sites: only in editions built with video sites.
#[cfg(feature = "video-sites")]
pub fn video(_: &mut SettingsWindow, _: &mut Window, cx: &mut Context<SettingsWindow>) -> AnyElement {
    use super::prefs::Quality;
    use super::ui::choices;
    use rustium_engine::FileKind;

    let p = prefs::get(cx);
    let v = p.video.clone();
    let main = cx.global::<prefs::Store>().engine.folders().default;
    let fallback = p.downloads.kind_folder(FileKind::Video).cloned().unwrap_or(main);
    let folder = v.folder.clone().unwrap_or(fallback);
    let options: Vec<(Quality, SharedString)> = Quality::ALL.iter().map(|q| (*q, q.label().into())).collect();
    v_flex_page()
        .child(heading(Section::VideoSites.title(), t!("settings-video-line"), cx))
        .child(
            card(Some(t!("settings-video-saving")), cx)
                .child(row(
                    true,
                    t!("settings-video-folder"),
                    Some(if v.folder.is_some() { t!("settings-video-folder-own").into() } else { t!("settings-video-folder-same").into() }),
                    folder_control("folder-video-sites", &folder, v.folder.is_some(), |path, _, cx| update(cx, |p| p.video.folder = path), cx),
                    cx,
                ))
                .child(row(
                    false,
                    t!("settings-video-quality"),
                    Some(t!("settings-video-quality-note").into()),
                    choices("quality", &options, v.quality, |q, _, cx| update(cx, |p| p.video.quality = q), cx),
                    cx,
                )),
        )
        .child(card(None, cx).child(text_row(true, t!("settings-video-rights"), cx)))
        .into_any_element()
}

