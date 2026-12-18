//! Settings that reach outside the window: starting with the computer,
//! closing to the tray, telling the user a download finished, and using one
//! network only. Test runs (RUSTIUM_DATA_DIR set) never change the system.

use std::cell::RefCell;
use std::collections::HashSet;

use gpui_kit::component::notification::Notification;
use gpui_kit::component::WindowExt as _;
use gpui_kit::*;
use rustium_engine::{DownloadId, DownloadState};

use crate::app::RustiumApp;

/// The flag the app gets when the system starts it at sign-in: it opens
/// minimised, so it waits quietly in the taskbar or Dock.
pub const BACKGROUND_FLAG: &str = "--background";

fn test_run() -> bool {
    std::env::var_os("RUSTIUM_DATA_DIR").is_some()
}

/// Turns "start with the computer" on or off for this user.
pub fn set_start_with_computer(on: bool) {
    if test_run() {
        eprintln!("rustium-downloader: test run, start with the computer left as it is ({on})");
        return;
    }
    let Ok(exe) = std::env::current_exe() else { return };
    if let Err(err) = autostart::set(on, &exe) {
        eprintln!("rustium-downloader: could not change start with the computer: {err}");
    }
}

#[cfg(windows)]
mod autostart {
    use std::path::Path;

    use windows_sys::Win32::System::Registry::{HKEY_CURRENT_USER, REG_SZ, RegDeleteKeyValueW, RegSetKeyValueW};

    const RUN_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
    const VALUE: &str = "Rustium Downloader";

    fn wide(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(Some(0)).collect()
    }

    /// The user's Run key starts the app at sign-in.
    pub fn set(on: bool, exe: &Path) -> std::io::Result<()> {
        let (key, value) = (wide(RUN_KEY), wide(VALUE));
        let status = if on {
            let command = wide(&format!("\"{}\" {}", exe.display(), super::BACKGROUND_FLAG));
            // SAFETY: every string is NUL-terminated UTF-16 and the data size
            // is the command's length in bytes, its NUL included.
            unsafe {
                RegSetKeyValueW(
                    HKEY_CURRENT_USER,
                    key.as_ptr(),
                    value.as_ptr(),
                    REG_SZ,
                    command.as_ptr().cast(),
                    (command.len() * 2) as u32,
                )
            }
        } else {
            // SAFETY: both names are NUL-terminated UTF-16.
            let status = unsafe { RegDeleteKeyValueW(HKEY_CURRENT_USER, key.as_ptr(), value.as_ptr()) };
            // Already gone is fine.
            if status == 2 { 0 } else { status }
        };
        if status == 0 { Ok(()) } else { Err(std::io::Error::from_raw_os_error(status as i32)) }
    }
}

#[cfg(target_os = "macos")]
mod autostart {
    use std::path::{Path, PathBuf};

    const LABEL: &str = "app.rustium.downloader";

    fn agent() -> Option<PathBuf> {
        std::env::var_os("HOME").map(|home| PathBuf::from(home).join("Library/LaunchAgents").join(format!("{LABEL}.plist")))
    }

    /// A launch agent in the user's library starts the app at login.
    pub fn set(on: bool, exe: &Path) -> std::io::Result<()> {
        let Some(path) = agent() else { return Ok(()) };
        if !on {
            return match std::fs::remove_file(&path) {
                Err(err) if err.kind() != std::io::ErrorKind::NotFound => Err(err),
                _ => Ok(()),
            };
        }
        let escape = |s: &str| s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;");
        let plist = format!(
            "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<!DOCTYPE plist PUBLIC \"-//Apple//DTD PLIST 1.0//EN\" \"http://www.apple.com/DTDs/PropertyList-1.0.dtd\">\n<plist version=\"1.0\">\n<dict>\n  <key>Label</key><string>{LABEL}</string>\n  <key>ProgramArguments</key><array><string>{}</string><string>{}</string></array>\n  <key>RunAtLoad</key><true/>\n</dict>\n</plist>\n",
            escape(&exe.display().to_string()),
            super::BACKGROUND_FLAG,
        );
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir)?;
        }
        std::fs::write(path, plist)
    }
}

#[cfg(not(any(windows, target_os = "macos")))]
mod autostart {
    pub fn set(_: bool, _: &std::path::Path) -> std::io::Result<()> {
        Ok(())
    }
}

/// With "close to tray" on, closing the main window keeps the app and its
/// downloads running: the window goes to the taskbar (or the Dock) until a
/// tray icon takes its place.
// TODO(platform branch): when the tray icon lands, hide the window instead
// of minimising it, and show it again from the tray.
pub fn guard_close(window: &mut Window, cx: &mut App) {
    window.on_window_should_close(cx, |window, cx| {
        if super::prefs::get(cx).general.close_to_tray {
            window.minimize_window();
            false
        } else {
            true
        }
    });
}

thread_local! {
    /// Downloads already known to be finished, so each one is announced once.
    static FINISHED: RefCell<Option<HashSet<DownloadId>>> = const { RefCell::new(None) };
}

/// Runs as the main window draws: announces downloads that just finished
/// and, with "combine networks" off, keeps only the chosen network on.
pub fn tick(app: &RustiumApp, window: &mut Window, cx: &mut App) {
    let done: HashSet<DownloadId> =
        app.downloads.iter().filter(|d| d.state == DownloadState::Completed).map(|d| d.id).collect();
    let fresh: Vec<String> = FINISHED.with(|seen| {
        let mut seen = seen.borrow_mut();
        if seen.is_none() {
            // The first frame: what is already finished is not news.
            *seen = Some(done);
            return Vec::new();
        }
        let Some(known) = seen.as_mut() else { return Vec::new() };
        let fresh = app
            .downloads
            .iter()
            .filter(|d| d.state == DownloadState::Completed && !known.contains(&d.id))
            .map(|d| d.file_name.clone())
            .collect();
        *known = done;
        fresh
    });
    if !fresh.is_empty() && super::prefs::get(cx).general.notifications {
        let (title, body) = match fresh.as_slice() {
            [one] => ("Download finished".to_string(), one.clone()),
            many => (format!("{} downloads finished", many.len()), many.join(", ")),
        };
        // Shown after this frame, as the window cannot change while it draws.
        window.defer(cx, move |window, cx| {
            window.push_notification(Notification::success(body).title(title), cx);
        });
        // TODO(platform branch): also tell the system (Windows toast, macOS
        // notification centre) when the window is minimised.
    }
    one_network(app, cx);
}

/// With "combine networks" off, only one network carries downloads. Turning
/// another one on (in the sidebar) makes it the one.
fn one_network(app: &RustiumApp, cx: &mut App) {
    thread_local! {
        /// Each network and whether it was on last time, to tell a switch the
        /// user flipped from an adapter that just appeared.
        static LAST: RefCell<std::collections::HashMap<String, bool>> = RefCell::new(Default::default());
    }
    let now: std::collections::HashMap<String, bool> = app.networks.iter().map(|n| (n.id.0.clone(), n.enabled)).collect();
    let last = LAST.with(|l| std::mem::replace(&mut *l.borrow_mut(), now));
    let nets = &super::prefs::get(cx).networks;
    if nets.combine || app.networks.is_empty() {
        return;
    }
    let only = nets.only.clone();
    let on: Vec<_> = app.networks.iter().filter(|n| n.enabled).collect();
    // One the user just switched on (known, and off last time) becomes the
    // one; otherwise the chosen one stays and a new adapter is switched off.
    let flipped = on.iter().find(|n| Some(&n.id.0) != only.as_ref() && last.get(&n.id.0) == Some(&false));
    let keep = match on.as_slice() {
        [] | [_] => return,
        many => match flipped {
            Some(n) => n.id.clone(),
            None => many.iter().find(|n| Some(&n.id.0) == only.as_ref()).unwrap_or(&many[0]).id.clone(),
        },
    };
    for n in &on {
        if n.id != keep {
            app.engine.set_network_enabled(&n.id, false);
        }
    }
    if only.as_deref() != Some(keep.0.as_str()) {
        // Saved after this frame: the window is drawing now.
        cx.defer(move |cx| super::prefs::update(cx, |p| p.networks.only = Some(keep.0.clone())));
    }
}

/// Turns "combine networks" off: the chosen network stays on, the others go off.
pub fn use_only(id: &rustium_engine::NetworkId, cx: &mut App) {
    let engine = cx.global::<super::prefs::Store>().engine.clone();
    engine.set_network_enabled(id, true);
    for n in engine.networks().iter().filter(|n| &n.id != id) {
        engine.set_network_enabled(&n.id, false);
    }
    let id = id.0.clone();
    super::prefs::update(cx, |p| {
        p.networks.combine = false;
        p.networks.only = Some(id);
    });
}

/// Turns "combine networks" back on: every network is used again.
pub fn combine(cx: &mut App) {
    let engine = cx.global::<super::prefs::Store>().engine.clone();
    for n in engine.networks() {
        engine.set_network_enabled(&n.id, true);
    }
    super::prefs::update(cx, |p| p.networks.combine = true);
}
