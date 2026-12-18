//! Automatic updates from GitHub Releases.
//!
//! Once a day (and on request) the updater asks GitHub for the latest release. When it is newer
//! and this copy can update itself (installed, portable or the Mac app), the matching file is
//! downloaded to `<data>/update/`, its SHA-256 checked against the release's SHA256SUMS.txt
//! (and that file's signature, once the app carries an update key), and it is installed the
//! next time the app starts (`apply_pending`, called from `main`). Nothing else is sent: the
//! request carries the app's name and version only.
//!
//! Switched off in the settings (`set_enabled(false)`), no automatic checks run; a manual check
//! still works. The choice is kept in `<data>/update.json`.

mod apply;
mod fetch;
mod github;
mod verify;

pub use apply::{apply_pending, portable_data_dir, restart_to_update, wait_for_previous};
pub use github::{Asset, Release, REPO};
pub use verify::UPDATE_PUBLIC_KEY;

use crate::lock;
use crate::net::connector::{build_client, HttpClient};
use anyhow::{anyhow, Context as _};
use apply::{drop_pending, is_newer, read_pending, update_dir, write_pending, Pending};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use tokio::sync::Notify;

/// How often the updater looks.
const CHECK_EVERY: Duration = Duration::from_secs(24 * 60 * 60);
/// The first automatic check waits this long, so the app starts without it.
const FIRST_CHECK_AFTER: Duration = Duration::from_secs(20);
/// How often the background thread wakes to see whether a check is due.
const WAKE_EVERY: Duration = Duration::from_secs(60 * 60);

/// What kind of copy is running, which says which release file updates it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Package {
    /// Installed with the Windows setup (per user).
    WindowsSetup,
    /// The Windows portable zip (portable.txt beside the exe).
    WindowsPortable,
    /// Rustium Downloader.app on a Mac.
    MacDmg,
}

impl Package {
    /// Release file name endings this copy installs, best first.
    pub(crate) fn suffixes(self) -> &'static [&'static str] {
        match self {
            Package::WindowsSetup => &["-windows-x64-setup.exe"],
            Package::WindowsPortable => &["-windows-x64-portable.zip"],
            Package::MacDmg if cfg!(target_arch = "aarch64") => &["-macos-universal.dmg", "-macos-arm64.dmg"],
            Package::MacDmg => &["-macos-universal.dmg", "-macos-x86_64.dmg"],
        }
    }
}

/// What the updater is doing, for the UI.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Status {
    /// No check has run since the app started.
    Idle,
    Checking,
    UpToDate,
    /// A newer version exists, but this copy cannot install it itself (a build from source):
    /// show the release page.
    Available { version: String, page: String },
    Downloading { version: String, done: u64, total: u64 },
    /// Downloaded and checked: restart to install.
    Ready { version: String },
    Failed { message: String },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct Settings {
    #[serde(default = "yes")]
    enabled: bool,
    /// Last finished check, in seconds since 1970.
    #[serde(default)]
    last_check: u64,
}

fn yes() -> bool {
    true
}

impl Default for Settings {
    fn default() -> Self {
        Settings { enabled: true, last_check: 0 }
    }
}

struct Inner {
    data_dir: PathBuf,
    current: String,
    package: Option<Package>,
    settings: Mutex<Settings>,
    status: Mutex<Status>,
    started: AtomicBool,
    /// A manual check was asked for.
    manual: AtomicBool,
    wake: Notify,
}

/// The app's updater. Cheap to clone; all clones share one background thread.
#[derive(Clone)]
pub struct Updater {
    inner: Arc<Inner>,
}

impl Updater {
    /// `current` is the running version (CARGO_PKG_VERSION of the app).
    pub fn new(data_dir: &Path, current: &str) -> Updater {
        let settings: Settings = std::fs::read(data_dir.join("update.json"))
            .ok()
            .and_then(|b| serde_json::from_slice(&b).ok())
            .unwrap_or_default();
        let status = match read_pending(&update_dir(data_dir)) {
            Some(p) if is_newer(&p.version, current) => Status::Ready { version: p.version },
            _ => Status::Idle,
        };
        Updater {
            inner: Arc::new(Inner {
                data_dir: data_dir.to_path_buf(),
                current: current.to_string(),
                package: Package::detect(),
                settings: Mutex::new(settings),
                status: Mutex::new(status),
                started: AtomicBool::new(false),
                manual: AtomicBool::new(false),
                wake: Notify::new(),
            }),
        }
    }

    /// Automatic checks are on (the default).
    pub fn enabled(&self) -> bool {
        lock(&self.inner.settings).enabled
    }

    /// Turns automatic checks on or off, and remembers the choice.
    pub fn set_enabled(&self, enabled: bool) {
        lock(&self.inner.settings).enabled = enabled;
        self.inner.save_settings();
        if enabled {
            self.inner.wake.notify_one();
        }
    }

    pub fn status(&self) -> Status {
        lock(&self.inner.status).clone()
    }

    /// The kind of copy running, or None for a build the updater does not manage.
    pub fn package(&self) -> Option<Package> {
        self.inner.package
    }

    /// Starts the background checks (once; later calls do nothing).
    pub fn start(&self) {
        if self.inner.started.swap(true, Ordering::SeqCst) {
            return;
        }
        let inner = self.inner.clone();
        let spawned = std::thread::Builder::new().name("rustium-update".into()).spawn(move || {
            match tokio::runtime::Builder::new_current_thread().enable_all().build() {
                Ok(rt) => rt.block_on(run(inner)),
                Err(err) => eprintln!("rustium-downloader: updater not started: {err}"),
            }
        });
        if let Err(err) = spawned {
            eprintln!("rustium-downloader: updater not started: {err}");
        }
    }

    /// Checks now, whether or not automatic checks are on.
    pub fn check_now(&self) {
        self.inner.manual.store(true, Ordering::SeqCst);
        self.start();
        self.inner.wake.notify_one();
    }
}

impl Inner {
    fn set(&self, status: Status) {
        *lock(&self.status) = status;
    }

    fn save_settings(&self) {
        let s = lock(&self.settings).clone();
        let _ = std::fs::create_dir_all(&self.data_dir);
        if let Ok(bytes) = serde_json::to_vec_pretty(&s) {
            let _ = std::fs::write(self.data_dir.join("update.json"), bytes);
        }
    }

    fn due(&self) -> bool {
        let s = lock(&self.settings);
        s.enabled && now().saturating_sub(s.last_check) >= CHECK_EVERY.as_secs()
    }
}

fn now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

async fn run(inner: Arc<Inner>) {
    let client = build_client(None);
    // Let the app settle first, unless someone asked.
    let _ = tokio::time::timeout(FIRST_CHECK_AFTER, inner.wake.notified()).await;
    loop {
        let manual = inner.manual.swap(false, Ordering::SeqCst);
        if manual || inner.due() {
            check(&inner, &client).await;
        }
        let _ = tokio::time::timeout(WAKE_EVERY, inner.wake.notified()).await;
    }
}

async fn check(inner: &Inner, client: &HttpClient) {
    // A download already waiting stays as it is until it is installed.
    if matches!(*lock(&inner.status), Status::Ready { .. } | Status::Downloading { .. }) {
        return;
    }
    inner.set(Status::Checking);
    let outcome = check_inner(inner, client).await;
    if outcome.is_ok() {
        lock(&inner.settings).last_check = now();
        inner.save_settings();
    }
    inner.set(match outcome {
        Ok(status) => status,
        Err(err) => Status::Failed { message: format!("{err:#}") },
    });
}

async fn check_inner(inner: &Inner, client: &HttpClient) -> anyhow::Result<Status> {
    let api = format!("https://api.github.com/repos/{REPO}/releases/latest");
    let json = fetch::small(client, &api, "application/vnd.github+json", 4 << 20).await?;
    let latest = github::parse(&json).context("GitHub's answer was not readable")?;
    let Some(release) = github::newer(&latest, &inner.current, inner.package) else {
        return Ok(Status::UpToDate);
    };
    let (Some(package), Some(file)) = (inner.package, release.file.clone()) else {
        return Ok(Status::Available { version: release.version, page: release.page });
    };
    download(inner, client, &release, package, &file).await?;
    Ok(Status::Ready { version: release.version })
}

/// Fetches, checks and records the update. Anything that does not check out is deleted.
async fn download(inner: &Inner, client: &HttpClient, release: &Release, package: Package, file: &Asset) -> anyhow::Result<()> {
    let sums_asset = release.sums.as_ref().ok_or_else(|| anyhow!("the release has no SHA256SUMS.txt"))?;
    let sums = fetch::small(client, &sums_asset.url, "application/octet-stream", 1 << 20).await?;
    if let Some(key) = UPDATE_PUBLIC_KEY {
        let sig_asset = release.signature.as_ref().ok_or_else(|| anyhow!("the release is not signed"))?;
        let sig = fetch::small(client, &sig_asset.url, "application/octet-stream", 4096).await?;
        verify::check_signature(&sums, &String::from_utf8_lossy(&sig), key)?;
    }
    let expected = *verify::parse_sums(&String::from_utf8_lossy(&sums))
        .get(&file.name)
        .ok_or_else(|| anyhow!("SHA256SUMS.txt does not list {}", file.name))?;

    let dir = update_dir(&inner.data_dir);
    drop_pending(&dir);
    std::fs::create_dir_all(&dir)?;
    // A plain local name: the release's file name is not trusted as a path.
    let local = match package {
        Package::WindowsSetup => "update-setup.exe",
        Package::WindowsPortable => "update-portable.zip",
        Package::MacDmg => "update.dmg",
    };
    let path = dir.join(local);
    let partial = dir.join(format!("{local}.part"));
    let total = file.size;
    inner.set(Status::Downloading { version: release.version.clone(), done: 0, total });
    let result = fetch::to_file(client, &file.url, &partial, |done| {
        *lock(&inner.status) = Status::Downloading { version: release.version.clone(), done, total };
    })
    .await;
    let hash = match result {
        Ok(hash) => hash,
        Err(err) => {
            let _ = std::fs::remove_file(&partial);
            return Err(err);
        }
    };
    if hash != expected {
        let _ = std::fs::remove_file(&partial);
        return Err(anyhow!("the download does not match its SHA-256 sum"));
    }
    std::fs::rename(&partial, &path)?;
    write_pending(
        &dir,
        &Pending {
            version: release.version.clone(),
            file: local.to_string(),
            sha256: verify::to_hex(&hash),
            package,
            attempts: 0,
        },
    )?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settings_default_to_on_and_persist() {
        let data = std::env::temp_dir().join(format!("rustium-updater-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&data);
        let u = Updater::new(&data, "0.1.0");
        assert!(u.enabled());
        assert_eq!(u.status(), Status::Idle);
        u.set_enabled(false);
        assert!(!Updater::new(&data, "0.1.0").enabled());
        assert!(!u.inner.due(), "switched off: no automatic check is due");
        u.set_enabled(true);
        assert!(u.inner.due(), "never checked: a check is due");
        std::fs::remove_dir_all(&data).unwrap();
    }

    #[test]
    fn a_waiting_update_shows_as_ready() {
        let data = std::env::temp_dir().join(format!("rustium-updater-ready-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&data);
        let p = Pending {
            version: "0.3.0".into(),
            file: "update.dmg".into(),
            sha256: String::new(),
            package: Package::MacDmg,
            attempts: 0,
        };
        write_pending(&update_dir(&data), &p).unwrap();
        assert_eq!(Updater::new(&data, "0.2.0").status(), Status::Ready { version: "0.3.0".into() });
        assert_eq!(Updater::new(&data, "0.3.0").status(), Status::Idle);
        std::fs::remove_dir_all(&data).unwrap();
    }
}
