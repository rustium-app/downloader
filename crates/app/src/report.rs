//! "Copy a report": what the app did lately, for the user to paste into an email or a message
//! when something went wrong. It is built from the local log (rustium_engine::log) plus the
//! app's version, the system, the settings that shape downloads, the kinds of networks and
//! the times the window stopped answering. It holds no full links, file names, folders or
//! addresses, and the app never sends it anywhere: it only goes on the clipboard.

use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use gpui_kit::{App, ClipboardItem};
use rustium_engine::{DownloadState, NetworkKind};

/// The newest part of the log the report carries.
const LOG_BYTES: usize = 48 * 1024;
/// How long the button says "Copied".
const COPIED_FOR: Duration = Duration::from_secs(3);

static COPIED_AT: AtomicU64 = AtomicU64::new(0);

fn unix_ms() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_millis() as u64)
}

/// Whether a report went on the clipboard a moment ago (the button says so).
pub fn just_copied() -> bool {
    let at = COPIED_AT.load(Ordering::SeqCst);
    at > 0 && unix_ms().saturating_sub(at) < COPIED_FOR.as_millis() as u64
}

/// What the window's thread knows without touching the disk.
struct Facts {
    version: &'static str,
    connections: usize,
    max_active: usize,
    retries: u32,
    combine: bool,
    networks: Vec<String>,
    downloads: String,
    stalls: Vec<crate::watchdog::Stall>,
    data_dir: std::path::PathBuf,
}

fn kind(k: NetworkKind) -> &'static str {
    match k {
        NetworkKind::WiFi => "Wi-Fi",
        NetworkKind::Ethernet => "Ethernet",
        NetworkKind::Phone => "Phone",
        NetworkKind::Other => "Other",
    }
}

fn facts(cx: &App) -> Facts {
    let store = cx.global::<crate::settings::prefs::Store>();
    let p = &store.prefs;
    let engine = &store.engine;
    let networks = engine
        .networks()
        .iter()
        .map(|n| format!("{} {} ({})", kind(n.kind), rustium_engine::log::net(&n.id), if n.enabled { "on" } else { "off" }))
        .collect();
    let list = engine.snapshot();
    let count = |f: &dyn Fn(&DownloadState) -> bool| list.iter().filter(|d| f(&d.state)).count();
    let downloads = format!(
        "{} in the list: {} running, {} waiting, {} paused, {} failed, {} finished",
        list.len(),
        count(&|s| matches!(s, DownloadState::Connecting | DownloadState::Downloading)),
        count(&|s| matches!(s, DownloadState::Queued)),
        count(&|s| matches!(s, DownloadState::Paused)),
        count(&|s| matches!(s, DownloadState::Failed(_))),
        count(&|s| matches!(s, DownloadState::Completed)),
    );
    Facts {
        version: env!("CARGO_PKG_VERSION"),
        connections: p.downloads.connections,
        max_active: p.downloads.max_active,
        retries: p.downloads.retries,
        combine: p.networks.combine,
        networks,
        downloads,
        stalls: crate::watchdog::stalls(),
        data_dir: store.data_dir.clone(),
    }
}

/// The system's name and version (reads the registry or asks the system: off the window thread).
fn system() -> String {
    #[cfg(windows)]
    {
        let build = windows_value("CurrentBuildNumber").and_then(|b| b.parse::<u32>().ok());
        let display = windows_value("DisplayVersion").unwrap_or_default();
        match build {
            Some(b) => format!("Windows {} {display} (build {b}), {}", if b >= 22_000 { 11 } else { 10 }, std::env::consts::ARCH),
            None => format!("Windows, {}", std::env::consts::ARCH),
        }
    }
    #[cfg(target_os = "macos")]
    {
        let v = std::process::Command::new("sw_vers")
            .arg("-productVersion")
            .output()
            .ok()
            .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
            .unwrap_or_default();
        format!("macOS {v}, {}", std::env::consts::ARCH)
    }
    #[cfg(not(any(windows, target_os = "macos")))]
    {
        format!("{} {}", std::env::consts::OS, std::env::consts::ARCH)
    }
}

#[cfg(windows)]
fn windows_value(name: &str) -> Option<String> {
    use windows_sys::Win32::System::Registry::{RegGetValueW, HKEY_LOCAL_MACHINE, RRF_RT_REG_SZ};
    let wide = |s: &str| s.encode_utf16().chain(std::iter::once(0)).collect::<Vec<u16>>();
    let key = wide(r"SOFTWARE\Microsoft\Windows NT\CurrentVersion");
    let value = wide(name);
    let mut buf = [0u16; 128];
    let mut len = std::mem::size_of_val(&buf) as u32;
    // SAFETY: valid NUL-terminated strings and a buffer of `len` bytes.
    let rc = unsafe {
        RegGetValueW(
            HKEY_LOCAL_MACHINE,
            key.as_ptr(),
            value.as_ptr(),
            RRF_RT_REG_SZ,
            std::ptr::null_mut(),
            buf.as_mut_ptr().cast(),
            &mut len,
        )
    };
    if rc != 0 {
        return None;
    }
    let chars = (len as usize / 2).saturating_sub(1).min(buf.len());
    Some(String::from_utf16_lossy(&buf[..chars]))
}

fn build(f: Facts) -> String {
    let mut out = String::new();
    let mut line = |s: String| {
        out.push_str(&s);
        out.push('\n');
    };
    line("Rustium Downloader report".into());
    line(format!("Made: {} (times in this report are UTC)", stamp_now()));
    line(format!("App: {} for {}", f.version, system()));
    line(format!(
        "Settings: up to {} connections per network, {} downloads at once, {} tries, networks {}",
        f.connections,
        f.max_active,
        f.retries,
        if f.combine { "combined" } else { "one at a time" }
    ));
    line(format!("Safe drawing: {}", if crate::drawing::safe(&f.data_dir) { "on" } else { "off" }));
    line(format!("Networks: {}", if f.networks.is_empty() { "none found".into() } else { f.networks.join(", ") }));
    line(format!("Downloads: {}", f.downloads));
    if f.stalls.is_empty() {
        line("The window answered all the time since the app started.".into());
    } else {
        line(format!("Times the window stopped answering since the app started: {}", f.stalls.len()));
        for s in &f.stalls {
            line(format!("  {:.1} s, {} min after start, while {}", s.secs, s.at_secs / 60, s.doing));
        }
    }
    line(String::new());
    line("What the app did lately (newest last):".into());
    let log = rustium_engine::log::recent(LOG_BYTES);
    if log.trim().is_empty() {
        line("(nothing written yet)".into());
    } else {
        out.push_str(&log);
    }
    out
}

fn stamp_now() -> String {
    rustium_engine::log::stamp(SystemTime::now())
}

/// Puts a report on the clipboard. The parts that read the disk run in the background; the
/// clipboard is written on the window's thread once they are done.
pub fn copy(cx: &mut App) {
    let facts = facts(cx);
    rustium_engine::log::line("a report was copied to the clipboard");
    cx.spawn(async move |cx| {
        let text = cx.background_executor().spawn(async move { build(facts) }).await;
        cx.update(|cx| {
            let _busy = crate::watchdog::doing("putting the report on the clipboard");
            cx.write_to_clipboard(ClipboardItem::new_string(text));
            COPIED_AT.store(unix_ms(), Ordering::SeqCst);
            cx.refresh_windows();
        });
    })
    .detach();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn report_has_no_paths_or_links() {
        let f = Facts {
            version: "0.1.0",
            connections: 4,
            max_active: 3,
            retries: 8,
            combine: true,
            networks: vec!["Wi-Fi net-1a2b (on)".into()],
            downloads: "1 in the list".into(),
            stalls: vec![crate::watchdog::Stall { at_secs: 120, secs: 3.4, doing: "saving settings".into() }],
            data_dir: std::env::temp_dir().join("rustium-report-test-none"),
        };
        let text = build(f);
        assert!(text.starts_with("Rustium Downloader report\n"));
        assert!(text.contains("3.4 s, 2 min after start, while saving settings"));
        assert!(!text.contains("://"));
        assert!(!text.contains("rustium-report-test-none"), "no folders: {text}");
    }
}
