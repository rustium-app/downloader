//! Settings > Updates: asks GitHub for the newest release and compares it
//! with this build. Nothing about the user is sent: one plain request with
//! the app's name as its user agent.
//!
//! SLOT FOR THE PLATFORM BRANCH: `install` opens the release page today.
//!
//! Merging feat/platform: it has the real updater (`crate::updates::updater
//! (cx)`: enabled / set_enabled / check_now / status, saved in update.json).
//! Then Settings > Updates should drive that instead: the switch calls
//! `set_enabled`, "Check now" calls `check_now` and shows `status()`, and
//! `settings::check_for_updates` plus `prefs.updates` go away, so there is one
//! check, not two.

use serde::Deserialize;

/// The releases of Rustium Downloader on GitHub.
pub const RELEASES_API: &str = "https://api.github.com/repos/rustium-app/downloader/releases/latest";
pub const RELEASES_PAGE: &str = "https://github.com/rustium-app/downloader/releases";

/// What a check found.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Found {
    UpToDate,
    Newer { version: String, page: String },
}

#[derive(Deserialize)]
struct Release {
    tag_name: String,
    html_url: String,
}

/// This build's version, "0.1.0".
pub fn current() -> &'static str {
    env!("CARGO_PKG_VERSION")
}

/// Asks GitHub for the latest release. Blocking: run it off the UI thread.
pub fn check() -> Result<Found, String> {
    let body = fetch(RELEASES_API)?;
    let release: Release = serde_json::from_slice(&body).map_err(|_| "GitHub sent an answer Rustium could not read".to_string())?;
    Ok(if newer(&release.tag_name, current()) {
        Found::Newer { version: release.tag_name.trim_start_matches('v').to_string(), page: release.html_url }
    } else {
        Found::UpToDate
    })
}

/// Gets the update. Today: opens its release page in the browser.
pub fn install(page: &str, cx: &gpui_kit::App) {
    cx.open_url(page);
}

/// Whether `tag` ("v0.2.0") is a later version than `ours` ("0.1.0").
pub fn newer(tag: &str, ours: &str) -> bool {
    let parse = |v: &str| -> Vec<u64> {
        v.trim().trim_start_matches('v').split(['.', '-', '+']).take(3).map(|p| p.parse().unwrap_or(0)).collect()
    };
    parse(tag) > parse(ours)
}

/// One HTTPS GET through the system's curl (Windows 10 and later and every
/// Mac have it), so the app carries no web client of its own for this.
fn fetch(url: &str) -> Result<Vec<u8>, String> {
    let mut cmd = std::process::Command::new("curl");
    cmd.args([
        "--silent",
        "--show-error",
        "--fail",
        "--location",
        "--max-time",
        "15",
        "--user-agent",
        concat!("RustiumDownloader/", env!("CARGO_PKG_VERSION")),
        "--header",
        "Accept: application/vnd.github+json",
        url,
    ]);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt as _;
        // No console window flashes up from a windowed app.
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    let out = cmd.output().map_err(|_| "This computer has no curl to check with".to_string())?;
    if out.status.success() {
        Ok(out.stdout)
    } else if String::from_utf8_lossy(&out.stderr).contains("404") {
        Err("No release is published yet".to_string())
    } else {
        Err("Rustium could not reach GitHub. Check the connection and try again".to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::newer;

    #[test]
    fn compares_versions() {
        assert!(newer("v0.2.0", "0.1.0"));
        assert!(newer("0.1.1", "0.1.0"));
        assert!(newer("v1.0.0", "0.9.9"));
        assert!(!newer("v0.1.0", "0.1.0"));
        assert!(!newer("v0.0.9", "0.1.0"));
        assert!(!newer("v0.10.0-beta", "0.10.0"));
    }
}
