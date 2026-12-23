//! Finds the helper programs and keeps yt-dlp current.
//!
//! Where they are looked for, first found wins:
//! 1. `RUSTIUM_VIDEO_TOOLS` (a folder; tests and development);
//! 2. next to the app (the bundled copies), and on macOS the bundle's Resources folder;
//! 3. `<data_dir>/video/bin` (what the one-time video setup fetched, see `kit`, and yt-dlp
//!    updates);
//! 4. the system PATH (ffmpeg and a JavaScript runtime only; on macOS also Homebrew's folders,
//!    which apps started from Finder don't have on their PATH).
//!
//! yt-dlp itself: the bundled copy or the downloaded one, whichever is newer. A download is
//! used only after its SHA-256 matches the release's SHA2-256SUMS file (and GitHub's own
//! record of the file, when it gives one). The bundled copy is never changed.

use super::proc;
use super::{UpdateStatus, VideoTools};
use crate::lock;
use crate::state::Shared;
use crate::store::write_atomic;
use anyhow::{anyhow, bail, Context};
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::Duration;

const RELEASES: &str = "https://api.github.com/repos/yt-dlp/yt-dlp/releases/latest";
const USER_AGENT: &str = concat!("RustiumDownloader/", env!("CARGO_PKG_VERSION"));
/// Automatic checks happen at most this often.
const CHECK_EVERY: Duration = Duration::from_secs(24 * 3600);
const VERSION_TIMEOUT: Duration = Duration::from_secs(60);

/// The release file for this system.
fn asset_name() -> &'static str {
    if cfg!(windows) {
        "yt-dlp.exe"
    } else if cfg!(target_os = "macos") {
        "yt-dlp_macos"
    } else if cfg!(target_arch = "aarch64") {
        "yt-dlp_linux_aarch64"
    } else {
        "yt-dlp_linux"
    }
}

pub(crate) fn exe(name: &str) -> String {
    if cfg!(windows) { format!("{name}.exe") } else { name.to_string() }
}

/// The helper programs found, ready to use.
#[derive(Debug, Clone, Default)]
pub(crate) struct Tools {
    pub ytdlp: Option<PathBuf>,
    pub version: Option<String>,
    pub ffmpeg: Option<PathBuf>,
    pub js: Option<(String, PathBuf)>,
}

/// What the engine keeps about video downloads between calls.
#[derive(Default)]
pub(crate) struct VideoShared {
    tools: Mutex<Option<Arc<Tools>>>,
    pub update: Mutex<UpdateStatus>,
    pub cookies: Mutex<Option<super::CookieBrowser>>,
    /// One look-up or install of the tools at a time.
    pub gate: tokio::sync::Mutex<()>,
    /// The one-time setup while it runs or after it failed (None: work it out from disk).
    pub setup: Mutex<Option<super::VideoSetup>>,
}

pub(crate) fn bin_dir(data_dir: &Path) -> PathBuf {
    data_dir.join("video").join("bin")
}

/// Folders holding the bundled programs.
fn bundled_dirs() -> Vec<PathBuf> {
    let mut dirs = Vec::new();
    if let Some(dir) = std::env::var_os("RUSTIUM_VIDEO_TOOLS") {
        dirs.push(PathBuf::from(dir));
    }
    if let Some(dir) = std::env::current_exe().ok().and_then(|p| p.parent().map(Path::to_path_buf)) {
        if cfg!(target_os = "macos") {
            if let Some(contents) = dir.parent() {
                dirs.push(contents.join("Resources"));
            }
        }
        dirs.push(dir);
    }
    dirs
}

fn on_path(name: &str) -> Option<PathBuf> {
    let mut dirs: Vec<PathBuf> = std::env::var_os("PATH").map(|p| std::env::split_paths(&p).collect()).unwrap_or_default();
    if cfg!(target_os = "macos") {
        dirs.extend(["/opt/homebrew/bin", "/usr/local/bin"].map(PathBuf::from));
    }
    dirs.into_iter().map(|d| d.join(exe(name))).find(|p| p.is_file())
}

/// A yt-dlp here: bundled, or fetched earlier.
pub(crate) fn have_ytdlp(data_dir: &Path) -> bool {
    first_file(&bundled_dirs(), &[exe("yt-dlp"), "yt-dlp_macos".to_string()]).is_some()
        || bin_dir(data_dir).join(exe("yt-dlp")).is_file()
}

/// ffmpeg: bundled, fetched by the setup, or on the PATH.
pub(crate) fn find_ffmpeg(data_dir: &Path) -> Option<PathBuf> {
    first_file(&bundled_dirs(), &[exe("ffmpeg")])
        .or_else(|| Some(bin_dir(data_dir).join(exe("ffmpeg"))).filter(|p| p.is_file()))
        .or_else(|| on_path("ffmpeg"))
}

/// The JavaScript runtime YouTube needs: Deno (bundled, fetched or on the PATH), else Node.
pub(crate) fn find_js(data_dir: &Path) -> Option<(String, PathBuf)> {
    first_file(&bundled_dirs(), &[exe("deno")])
        .or_else(|| Some(bin_dir(data_dir).join(exe("deno"))).filter(|p| p.is_file()))
        .or_else(|| on_path("deno"))
        .map(|p| ("deno".to_string(), p))
        .or_else(|| on_path("node").map(|p| ("node".to_string(), p)))
}

fn first_file(dirs: &[PathBuf], names: &[String]) -> Option<PathBuf> {
    dirs.iter().flat_map(|d| names.iter().map(move |n| d.join(n))).find(|p| p.is_file())
}

/// yt-dlp versions are dates ("2026.12.12", sometimes with a ".1" after it).
pub(crate) fn newer(a: &str, b: &str) -> bool {
    let parts = |s: &str| s.trim().split('.').map(|p| p.parse::<u64>().unwrap_or(0)).collect::<Vec<_>>();
    parts(a) > parts(b)
}

/// Asks a yt-dlp copy for its version. Remembered per file size and date, because the
/// self-unpacking builds take a few seconds to start.
pub(crate) async fn version_of(path: &Path, cache: &Path) -> Option<String> {
    let meta = std::fs::metadata(path).ok()?;
    let modified = meta.modified().ok().and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).map_or(0, |d| d.as_secs());
    let key = format!("{}|{}|{}", path.display(), meta.len(), modified);
    if let Ok(saved) = std::fs::read_to_string(cache) {
        if let Some((k, v)) = saved.rsplit_once('\n') {
            if k == key && !v.trim().is_empty() {
                return Some(v.trim().to_string());
            }
        }
    }
    let mut p = proc::spawn(path, &["--version".into()]).ok()?;
    let out = tokio::time::timeout(VERSION_TIMEOUT, async {
        use tokio::io::AsyncReadExt as _;
        let mut s = String::new();
        if let Some(mut stdout) = p.child.stdout.take() {
            let _ = stdout.read_to_string(&mut s).await;
        }
        s
    })
    .await;
    p.stop().await;
    let version = out.ok()?.lines().next()?.trim().to_string();
    if version.is_empty() || !version.chars().next()?.is_ascii_digit() {
        return None;
    }
    let _ = write_atomic(cache, format!("{key}\n{version}").as_bytes());
    Some(version)
}

async fn find(data_dir: &Path) -> Tools {
    let bundled = bundled_dirs();
    let bin = bin_dir(data_dir);
    let mut tools = Tools::default();

    let ytdlp_names = [exe("yt-dlp"), "yt-dlp_macos".to_string()];
    let shipped = first_file(&bundled, &ytdlp_names);
    let fetched = Some(bin.join(exe("yt-dlp"))).filter(|p| p.is_file());
    let shipped_v = match &shipped {
        Some(p) => version_of(p, &data_dir.join("video").join("bundled-version.txt")).await,
        None => None,
    };
    let fetched_v = match &fetched {
        Some(p) => version_of(p, &bin.join("version.txt")).await,
        None => None,
    };
    (tools.ytdlp, tools.version) = match (shipped, shipped_v, fetched, fetched_v) {
        (Some(s), Some(sv), Some(f), Some(fv)) => {
            if newer(&fv, &sv) { (Some(f), Some(fv)) } else { (Some(s), Some(sv)) }
        }
        (_, _, Some(f), Some(fv)) => (Some(f), Some(fv)),
        (Some(s), sv, _, _) => (Some(s), sv),
        (None, _, f, fv) => (f, fv),
    };

    tools.ffmpeg = find_ffmpeg(data_dir);
    tools.js = find_js(data_dir);
    tools
}

impl VideoShared {
    pub(crate) fn forget_tools(&self) {
        *lock(&self.tools) = None;
    }

    pub(crate) fn known_tools(&self) -> Option<Arc<Tools>> {
        lock(&self.tools).clone()
    }
}

/// The tools on this computer, found once and remembered (nothing is fetched).
async fn locate(shared: &Arc<Shared>) -> Arc<Tools> {
    if let Some(t) = shared.video.known_tools().filter(|t| t.ytdlp.is_some()) {
        return t;
    }
    let _one = shared.video.gate.lock().await;
    if let Some(t) = shared.video.known_tools().filter(|t| t.ytdlp.is_some()) {
        return t;
    }
    let tools = Arc::new(find(&shared.config.data_dir).await);
    if tools.ytdlp.is_some() {
        *lock(&shared.video.tools) = Some(tools.clone());
    }
    tools
}

/// The tools, found once and then remembered. With no yt-dlp anywhere, the latest release
/// is fetched (and checked) first.
pub(crate) async fn ensure(shared: &Arc<Shared>) -> anyhow::Result<Arc<Tools>> {
    let found = locate(shared).await;
    if found.ytdlp.is_some() {
        return Ok(found);
    }
    let _one = shared.video.gate.lock().await;
    let mut tools = find(&shared.config.data_dir).await;
    if tools.ytdlp.is_none() {
        install_latest(shared, None).await.context("Video support could not be set up")?;
        tools = find(&shared.config.data_dir).await;
    }
    if tools.ytdlp.is_none() {
        bail!("yt-dlp, which video downloads need, is missing");
    }
    let tools = Arc::new(tools);
    *lock(&shared.video.tools) = Some(tools.clone());
    Ok(tools)
}

/// What the Add dialog shows about the tools (found without starting anything).
pub(crate) fn status(shared: &Shared) -> VideoTools {
    let known = shared.video.known_tools();
    VideoTools {
        ytdlp: known.as_ref().and_then(|t| t.version.clone()),
        ffmpeg: known.as_ref().is_some_and(|t| t.ffmpeg.is_some()),
        js_runtime: known.as_ref().and_then(|t| t.js.as_ref().map(|j| j.0.clone())),
        update: lock(&shared.video.update).clone(),
    }
}

pub(crate) fn http() -> anyhow::Result<reqwest::Client> {
    #[allow(deprecated)]
    let _ = rustls::crypto::ring::default_provider().install_default();
    reqwest::Client::builder()
        .user_agent(USER_AGENT)
        .connect_timeout(Duration::from_secs(20))
        .timeout(Duration::from_secs(600))
        .build()
        .context("Cannot start a web client")
}

/// The latest release: its version, the program's address, its size and the SHA-256 it must
/// have.
pub(crate) struct Release {
    pub tag: String,
    url: String,
    pub size: u64,
    sha256: String,
}

pub(crate) async fn latest(client: &reqwest::Client) -> anyhow::Result<Release> {
    let body = client
        .get(RELEASES)
        .header("Accept", "application/vnd.github+json")
        .send()
        .await?
        .error_for_status()?
        .text()
        .await?;
    let json: serde_json::Value = serde_json::from_str(&body)?;
    let tag = json["tag_name"].as_str().ok_or_else(|| anyhow!("No version in the release"))?.to_string();
    let assets = json["assets"].as_array().ok_or_else(|| anyhow!("No files in the release"))?;
    let find = |name: &str| assets.iter().find(|a| a["name"].as_str() == Some(name));
    let program = find(asset_name()).ok_or_else(|| anyhow!("The release has no {}", asset_name()))?;
    let sums = find("SHA2-256SUMS").ok_or_else(|| anyhow!("The release has no checksum file"))?;
    let url = program["browser_download_url"].as_str().unwrap_or_default().to_string();
    let sums_url = sums["browser_download_url"].as_str().unwrap_or_default().to_string();
    let text = client.get(&sums_url).send().await?.error_for_status()?.text().await?;
    let sha256 = checksum_for(&text, asset_name()).ok_or_else(|| anyhow!("{} is not in the checksum file", asset_name()))?;
    // GitHub records each file's SHA-256 too; when it does, both must agree.
    if let Some(digest) = program["digest"].as_str().and_then(|d| d.strip_prefix("sha256:")) {
        if !digest.eq_ignore_ascii_case(&sha256) {
            bail!("The release's two checksums disagree");
        }
    }
    let size = program["size"].as_u64().unwrap_or(0);
    Ok(Release { tag, url, size, sha256 })
}

/// The SHA-256 a SHA2-256SUMS file gives for `name`.
pub(crate) fn checksum_for(sums: &str, name: &str) -> Option<String> {
    sums.lines().find_map(|line| {
        let (hash, file) = line.trim().split_once(char::is_whitespace)?;
        let file = file.trim().trim_start_matches('*');
        (file == name && hash.len() == 64 && hash.chars().all(|c| c.is_ascii_hexdigit())).then(|| hash.to_ascii_lowercase())
    })
}

/// Fetches `release` into the data folder and swaps it in once its checksum matches.
/// `arrived` hears of every piece of the file as it comes in (its length in bytes).
pub(crate) async fn fetch(
    client: &reqwest::Client,
    release: &Release,
    bin: &Path,
    arrived: &mut (dyn FnMut(u64) + Send),
) -> anyhow::Result<PathBuf> {
    tokio::fs::create_dir_all(bin).await?;
    let target = bin.join(exe("yt-dlp"));
    let partial = bin.join(format!("{}.part", exe("yt-dlp")));
    let mut response = client.get(&release.url).send().await?.error_for_status()?;
    let mut hasher = Sha256::new();
    {
        use tokio::io::AsyncWriteExt as _;
        let mut file = tokio::fs::File::create(&partial).await?;
        while let Some(chunk) = response.chunk().await? {
            hasher.update(&chunk);
            file.write_all(&chunk).await?;
            arrived(chunk.len() as u64);
        }
        file.flush().await?;
        file.sync_all().await?;
    }
    let got: String = hasher.finalize().iter().map(|b| format!("{b:02x}")).collect();
    if got != release.sha256 {
        let _ = tokio::fs::remove_file(&partial).await;
        bail!("The downloaded yt-dlp did not match its checksum, so it was thrown away");
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt as _;
        tokio::fs::set_permissions(&partial, std::fs::Permissions::from_mode(0o755)).await?;
    }
    // A running download may still hold the old copy (Windows refuses to replace it then).
    let mut moved = false;
    for _ in 0..20 {
        if tokio::fs::rename(&partial, &target).await.is_ok() {
            moved = true;
            break;
        }
        tokio::time::sleep(Duration::from_millis(500)).await;
    }
    if !moved {
        let _ = tokio::fs::remove_file(&partial).await;
        bail!("yt-dlp is in use; the update will be tried again later");
    }
    Ok(target)
}

/// Installs the latest yt-dlp unless the one in use (`current`) is as new.
async fn install_latest(shared: &Arc<Shared>, current: Option<&str>) -> anyhow::Result<UpdateStatus> {
    let client = http()?;
    let release = latest(&client).await?;
    if current.is_some_and(|c| !newer(&release.tag, c)) {
        return Ok(UpdateStatus::UpToDate(current.unwrap_or_default().to_string()));
    }
    let bin = bin_dir(&shared.config.data_dir);
    let path = fetch(&client, &release, &bin, &mut |_| {}).await?;
    let _ = tokio::fs::remove_file(bin.join("version.txt")).await;
    match version_of(&path, &bin.join("version.txt")).await {
        Some(v) if v == release.tag || newer(&v, current.unwrap_or("0")) => Ok(UpdateStatus::Updated(v)),
        _ => {
            let _ = tokio::fs::remove_file(&path).await;
            bail!("The new yt-dlp would not start")
        }
    }
}

fn last_check_path(data_dir: &Path) -> PathBuf {
    data_dir.join("video").join("last-check")
}

/// Checks for a newer yt-dlp and installs it. `forced` (the user asked) checks now;
/// otherwise at most once a day.
/// Look-up pictures (from the Add dialog) older than a day: the videos added kept copies.
fn tidy_lookups(data_dir: &Path) {
    let Ok(entries) = std::fs::read_dir(super::probe::thumbs_dir(data_dir)) else { return };
    for e in entries.flatten() {
        let old = e.metadata().ok().and_then(|m| m.modified().ok()).and_then(|t| t.elapsed().ok()).is_some_and(|age| age > CHECK_EVERY);
        if old && e.file_name().to_string_lossy().starts_with("look-") {
            let _ = std::fs::remove_file(e.path());
        }
    }
}

pub(crate) async fn check(shared: Arc<Shared>, forced: bool) {
    let stamp = last_check_path(&shared.config.data_dir);
    if !forced {
        let dir = shared.config.data_dir.clone();
        let _ = tokio::task::spawn_blocking(move || tidy_lookups(&dir)).await;
        // Find the tools, so the dialog can show their versions. With none here (a build
        // without them), yt-dlp is fetched when the first video link is looked up, not now.
        if locate(&shared).await.ytdlp.is_none() {
            return;
        }
        let last = std::fs::read_to_string(&stamp).ok().and_then(|s| s.trim().parse::<u64>().ok()).unwrap_or(0);
        if crate::speed::unix_now().saturating_sub(last) < CHECK_EVERY.as_secs() {
            return;
        }
    }
    if *lock(&shared.video.update) == UpdateStatus::Checking {
        return;
    }
    *lock(&shared.video.update) = UpdateStatus::Checking;
    let current = match ensure(&shared).await {
        Ok(t) => t.version.clone(),
        Err(e) => {
            *lock(&shared.video.update) = UpdateStatus::Failed(format!("{e:#}"));
            return;
        }
    };
    let result = install_latest(&shared, current.as_deref()).await;
    let _ = write_atomic(&stamp, crate::speed::unix_now().to_string().as_bytes());
    let status = match result {
        Ok(UpdateStatus::Updated(v)) => {
            shared.video.forget_tools();
            let _ = ensure(&shared).await;
            UpdateStatus::Updated(v)
        }
        Ok(s) => s,
        Err(e) => UpdateStatus::Failed(format!("{e:#}")),
    };
    *lock(&shared.video.update) = status;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn versions_compare_as_dates() {
        assert!(newer("2026.12.12", "2026.11.30"));
        assert!(newer("2026.12.12.1", "2026.12.12"));
        assert!(newer("2027.01.02", "2026.12.31"));
        assert!(!newer("2026.12.12", "2026.12.12"));
        assert!(!newer("2026.09.01", "2026.12.12"));
    }

    #[test]
    fn checksums_are_read_from_the_sums_file() {
        let sums = "5c7f6f4e4a3be743b9e3bbf13f46a281e8441b8d921a4c4a55d639c0849b4949  yt-dlp\n\
                    4ECF269CF8D492DF9A1E5C8B52658A2B531BB18CB7739045229707FA3D8C76B6  yt-dlp.exe\n\
                    1f5896e8d8f6a29c97ce1b9831923284cbe852d086a52b9d7286065e5bbed619 *yt-dlp_macos\n";
        assert_eq!(
            checksum_for(sums, "yt-dlp.exe").as_deref(),
            Some("4ecf269cf8d492df9a1e5c8b52658a2b531bb18cb7739045229707fa3d8c76b6")
        );
        assert_eq!(
            checksum_for(sums, "yt-dlp_macos").as_deref(),
            Some("1f5896e8d8f6a29c97ce1b9831923284cbe852d086a52b9d7286065e5bbed619")
        );
        assert_eq!(checksum_for(sums, "yt-dlp.ex"), None);
        assert_eq!(checksum_for("nothex  yt-dlp.exe", "yt-dlp.exe"), None);
    }
}
