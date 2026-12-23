//! Rustium Downloader engine: segmented downloads spread across every network.
//!
//! Each download is cut into blocks fetched over several connections, and every connection is
//! pinned to one network adapter (Wi-Fi, Ethernet, a tethered phone), so one file can use all of
//! them at once. See README.md for the design.

mod config;
mod control;
mod details;
mod download;
mod engine;
mod limit;
// The local log behind "Copy a report" (sites only, no paths, never sent by the app).
pub mod log;
mod net;
// Settings the app changes while running (settings branch).
mod prefs;
mod snapshot;
mod speed;
// How fast each network is alone and all of them together.
pub mod speedtest;
mod state;
mod store;
mod torrent;
pub mod types;
// Automatic updates from GitHub Releases (platform branch).
pub mod update;
// Video and social sites through yt-dlp. Not in store editions.
#[cfg(feature = "video-sites")]
mod video;

pub use config::EngineConfig;
pub use engine::Engine;
pub use prefs::{DEFAULT_RETRIES, Folders};
pub use speedtest::{SpeedPlan, SpeedResult, SpeedStage, SpeedTarget, SpeedTest, SpeedTestState};
pub use types::*;
#[cfg(feature = "video-sites")]
pub use video::{
    is_video_site, may_hold_video, needs_sign_in, site_label, CookieBrowser, ListItem, ProbeKind, SubtitleTrack,
    Subtitles, UpdateStatus, VideoOptions, VideoProbe, VideoQuality, VideoRequest, VideoSetup, VideoTools,
    SIGN_IN_NEEDED,
};

/// Whether `RUSTIUM_DEBUG` is set: connection and error events then go to stderr.
pub(crate) fn debug_enabled() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("RUSTIUM_DEBUG").is_some())
}

macro_rules! debug {
    ($($arg:tt)*) => {
        if $crate::debug_enabled() {
            eprintln!("[rustium {:>7}ms] {}", $crate::speed::now_ms(), format!($($arg)*));
        }
    };
}
pub(crate) use debug;

/// An event worth keeping in the local log (and on stderr with RUSTIUM_DEBUG).
macro_rules! note {
    ($($arg:tt)*) => {{
        let text = format!($($arg)*);
        $crate::debug!("{text}");
        $crate::log::line(&text);
    }};
}
pub(crate) use note;

/// Locks a mutex, recovering the data if a panicking thread poisoned it.
pub(crate) fn lock<T>(m: &std::sync::Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|p| p.into_inner())
}
