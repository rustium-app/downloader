//! The one-time video setup: yt-dlp, an LGPL ffmpeg and Deno, fetched into
//! `<data_dir>/video/bin` the first time someone adds a video, so the installer itself stays
//! small. Every file is used only after its SHA-256 matches: yt-dlp against its release's
//! checksum file (see `tools`), ffmpeg and Deno against the values pinned here.
//!
//! The addresses live in this file only. Each piece lists our own release page first (a
//! mirror of the very same file, so the checksum does not change) and the publisher second;
//! FFmpeg-Builds removes old autobuilds, so the mirror is what keeps the pinned ffmpeg
//! reachable. A missing mirror file simply falls through to the next address.
//!
//! ffmpeg is the LGPL build (no GPL parts), run as a separate program, so the app's own
//! Apache-2.0 licence is unaffected. Its licence and a notice saying where its source is go
//! into `<data_dir>/video/bin/licences`.

use super::tools::{self, bin_dir, exe};
use super::VideoSetup;
use crate::lock;
use crate::state::Shared;
use crate::store::write_atomic;
use anyhow::{anyhow, bail, Context};
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};
use std::sync::Arc;

/// Our own copies of the pieces below, by file name (the launch session uploads them).
pub(crate) const MIRROR: &str = "https://github.com/rustium-app/downloader/releases/download/video-kit-1/";

/// How a piece's archive is laid out.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Layout {
    /// One top folder holding `bin/` and `LICENSE.txt` (FFmpeg-Builds).
    FfmpegBuilds,
    /// The program sits at the archive's root (Deno).
    Root,
}

/// One pinned download.
#[derive(Debug)]
pub(crate) struct Piece {
    pub name: &'static str,
    pub version: &'static str,
    pub licence: &'static str,
    /// The file's name on our mirror.
    pub mirror_name: &'static str,
    /// The publisher's own address for the same file.
    pub upstream: &'static str,
    pub sha256: &'static str,
    pub size: u64,
    pub layout: Layout,
    /// The program this piece gives (what tells that it is already here).
    pub program: &'static str,
}

impl Piece {
    fn urls(&self) -> [String; 2] {
        [format!("{MIRROR}{}", self.mirror_name), self.upstream.to_string()]
    }
}

/// FFmpeg 8.1.4, LGPL-3.0-or-later, shared build (its libraries are separate DLLs anyone can
/// swap), FFmpeg-Builds autobuild 2026-12-18-12-47. Same file as packaging/video-tools.
pub(crate) const FFMPEG_WIN64: Piece = Piece {
    name: "FFmpeg",
    version: "8.1.4 (n8.1.4-43-gfc652537fd), LGPL shared build",
    licence: "GNU LGPL 3 or later",
    mirror_name: "ffmpeg-n8.1.4-43-gfc652537fd-win64-lgpl-shared-8.1.zip",
    upstream: "https://github.com/FFmpeg-Builds/FFmpeg-Builds/releases/download/autobuild-2026-12-18-12-47/ffmpeg-n8.1.4-43-gfc652537fd-win64-lgpl-shared-8.1.zip",
    sha256: "275ecd881e628915b1f3d523d2bff857139cd63de43ff7c1d97b43ea62732f50",
    size: 81_419_728,
    layout: Layout::FfmpegBuilds,
    program: "ffmpeg",
};

pub(crate) const DENO_WIN64: Piece = Piece {
    name: "Deno",
    version: "2.9.9",
    licence: "MIT",
    mirror_name: "deno-2.9.9-x86_64-pc-windows-msvc.zip",
    upstream: "https://github.com/denoland/deno/releases/download/v2.9.9/deno-x86_64-pc-windows-msvc.zip",
    sha256: "efdeb5d780faba02b4af2dddaaae6b360c188f97f0e43774df56e0240b7aeade",
    size: 44_360_302,
    layout: Layout::Root,
    program: "deno",
};

pub(crate) const DENO_MAC_ARM: Piece = Piece {
    name: "Deno",
    version: "2.9.9",
    licence: "MIT",
    mirror_name: "deno-2.9.9-aarch64-apple-darwin.zip",
    upstream: "https://github.com/denoland/deno/releases/download/v2.9.9/deno-aarch64-apple-darwin.zip",
    sha256: "09a92f9c78ae8f6215631156dd5585f038aa81f9e20d185d6f8a7dcfe925e17f",
    size: 39_730_351,
    layout: Layout::Root,
    program: "deno",
};

pub(crate) const DENO_MAC_X64: Piece = Piece {
    name: "Deno",
    version: "2.9.9",
    licence: "MIT",
    mirror_name: "deno-2.9.9-x86_64-apple-darwin.zip",
    upstream: "https://github.com/denoland/deno/releases/download/v2.9.9/deno-x86_64-apple-darwin.zip",
    sha256: "a9b39ef1fb1839eb3a5c37573f3967ce43be4ea0cc0592cacec7a924b2f9e6cb",
    size: 44_261_942,
    layout: Layout::Root,
    program: "deno",
};

/// The pinned pieces for this system. Windows on Arm runs the x64 ones. macOS has no
/// trustworthy ready-made LGPL ffmpeg yet: until the Mac CI builds one and it is pinned here,
/// a Mac uses an ffmpeg it already has (Homebrew) or does without (see `NOTICES.md`).
pub(crate) fn pieces() -> Vec<&'static Piece> {
    if cfg!(windows) {
        vec![&FFMPEG_WIN64, &DENO_WIN64]
    } else if cfg!(all(target_os = "macos", target_arch = "aarch64")) {
        vec![&DENO_MAC_ARM]
    } else if cfg!(target_os = "macos") {
        vec![&DENO_MAC_X64]
    } else {
        Vec::new()
    }
}

/// yt-dlp's size before its release has been asked (the Windows build is about 24 MB, the
/// Mac one about 38 MB); the real size is used once the setup starts.
fn ytdlp_guess() -> u64 {
    if cfg!(target_os = "macos") { 38_000_000 } else { 24_000_000 }
}

/// The pieces of this system that are not here yet.
fn missing(data_dir: &Path) -> Vec<&'static Piece> {
    pieces()
        .into_iter()
        .filter(|p| match p.program {
            "ffmpeg" => tools::find_ffmpeg(data_dir).is_none(),
            "deno" => tools::find_js(data_dir).is_none(),
            _ => false,
        })
        .collect()
}

/// What the setup looks like now: ready, needed (and how much), running or failed.
pub(crate) fn state(shared: &Shared) -> VideoSetup {
    if let Some(s) = lock(&shared.video.setup).clone() {
        return s;
    }
    let data_dir = &shared.config.data_dir;
    let mut bytes: u64 = missing(data_dir).iter().map(|p| p.size).sum();
    if !tools::have_ytdlp(data_dir) {
        bytes += ytdlp_guess();
    }
    if bytes == 0 { VideoSetup::Ready } else { VideoSetup::Needed { bytes } }
}

/// Runs the setup (once at a time); its progress and outcome show through `state`.
pub(crate) async fn install(shared: Arc<Shared>) {
    {
        let mut s = lock(&shared.video.setup);
        if matches!(*s, Some(VideoSetup::Running { .. })) {
            return;
        }
        *s = Some(VideoSetup::Running { done: 0, total: 0 });
    }
    let outcome = run(&shared).await;
    shared.video.forget_tools();
    *lock(&shared.video.setup) = match outcome {
        Ok(()) => None,
        Err(e) => Some(VideoSetup::Failed(plain(&format!("{e:#}")))),
    };
}

/// A short reason for the Add dialog.
fn plain(error: &str) -> String {
    let e = error.to_ascii_lowercase();
    if e.contains("checksum") {
        "A downloaded file did not match its checksum, so it was thrown away. Try again later.".into()
    } else if e.contains("dns") || e.contains("connect") || e.contains("timed out") || e.contains("error sending request") {
        "The download could not reach GitHub. Check the connection and try again.".into()
    } else if e.contains("space") || e.contains("os error 112") {
        "There is not enough disk space for the video tools.".into()
    } else {
        error.chars().take(160).collect()
    }
}

async fn run(shared: &Arc<Shared>) -> anyhow::Result<()> {
    let _one = shared.video.gate.lock().await;
    let data_dir = shared.config.data_dir.clone();
    let bin = bin_dir(&data_dir);
    tokio::fs::create_dir_all(&bin).await.with_context(|| format!("Cannot write to {}", bin.display()))?;
    let client = tools::http()?;
    let release = if tools::have_ytdlp(&data_dir) { None } else { Some(tools::latest(&client).await?) };
    let todo = missing(&data_dir);
    let total = release.as_ref().map_or(0, |r| r.size) + todo.iter().map(|p| p.size).sum::<u64>();
    let mut done = 0u64;
    let mut arrived = |n: u64| {
        done += n;
        *lock(&shared.video.setup) = Some(VideoSetup::Running { done: done.min(total), total });
    };
    arrived(0);
    if let Some(release) = &release {
        let path = tools::fetch(&client, release, &bin, &mut arrived).await?;
        if tools::version_of(&path, &bin.join("version.txt")).await.is_none() {
            let _ = tokio::fs::remove_file(&path).await;
            bail!("The downloaded yt-dlp would not start");
        }
    }
    for piece in todo {
        get(&client, piece, &bin, &mut arrived).await.with_context(|| format!("{} could not be set up", piece.name))?;
    }
    write_notices(&bin)?;
    Ok(())
}

/// Downloads one piece (trying each address), checks it, unpacks it into `bin`.
async fn get(client: &reqwest::Client, piece: &Piece, bin: &Path, arrived: &mut (dyn FnMut(u64) + Send)) -> anyhow::Result<()> {
    let work = bin.join(".kit");
    let _ = tokio::fs::remove_dir_all(&work).await;
    tokio::fs::create_dir_all(&work).await?;
    let archive = work.join(piece.mirror_name);
    let mut last = anyhow!("no address answered");
    let mut ok = false;
    for url in piece.urls() {
        match download(client, &url, &archive, arrived).await {
            Ok(hash) if hash == piece.sha256 => {
                ok = true;
                break;
            }
            Ok(_) => last = anyhow!("{} did not match its checksum", piece.name),
            Err(e) => last = e,
        }
        let _ = tokio::fs::remove_file(&archive).await;
    }
    if !ok {
        let _ = tokio::fs::remove_dir_all(&work).await;
        return Err(last);
    }
    let unpacked = work.join("x");
    tokio::fs::create_dir_all(&unpacked).await?;
    unzip(&archive, &unpacked).await?;
    let from = match piece.layout {
        Layout::Root => unpacked.clone(),
        Layout::FfmpegBuilds => {
            let top = first_folder(&unpacked)?;
            let licences = bin.join("licences");
            tokio::fs::create_dir_all(&licences).await?;
            let _ = tokio::fs::copy(top.join("LICENSE.txt"), licences.join("FFmpeg-LICENSE.txt")).await;
            top.join("bin")
        }
    };
    let mut entries = tokio::fs::read_dir(&from).await?;
    while let Some(entry) = entries.next_entry().await? {
        let name = entry.file_name().to_string_lossy().into_owned();
        // ffplay is a player nobody here needs.
        if !entry.path().is_file() || name.to_ascii_lowercase().starts_with("ffplay") {
            continue;
        }
        let target = bin.join(&name);
        tokio::fs::copy(entry.path(), &target).await?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt as _;
            tokio::fs::set_permissions(&target, std::fs::Permissions::from_mode(0o755)).await?;
        }
    }
    let _ = tokio::fs::remove_dir_all(&work).await;
    if !bin.join(exe(piece.program)).is_file() {
        bail!("{} was not in its download", piece.program);
    }
    Ok(())
}

/// Streams `url` into `path`; returns the file's SHA-256 (lowercase hex).
async fn download(client: &reqwest::Client, url: &str, path: &Path, arrived: &mut (dyn FnMut(u64) + Send)) -> anyhow::Result<String> {
    use tokio::io::AsyncWriteExt as _;
    let mut response = client.get(url).send().await?.error_for_status()?;
    let mut hasher = Sha256::new();
    let mut file = tokio::fs::File::create(path).await?;
    // A mirror that breaks off part way makes the progress run ahead; it stops at the total.
    while let Some(chunk) = response.chunk().await? {
        hasher.update(&chunk);
        file.write_all(&chunk).await?;
        arrived(chunk.len() as u64);
    }
    file.flush().await?;
    Ok(hasher.finalize().iter().map(|b| format!("{b:02x}")).collect())
}

/// Unpacks a zip with the system's own tool: Windows' tar (part of Windows 10 and later) or
/// macOS's ditto. The archive's checksum was checked first.
async fn unzip(archive: &Path, into: &Path) -> anyhow::Result<()> {
    let (program, args): (PathBuf, Vec<std::ffi::OsString>) = if cfg!(windows) {
        let root = std::env::var_os("SystemRoot").map(PathBuf::from).unwrap_or_else(|| PathBuf::from(r"C:\Windows"));
        (root.join("System32").join("tar.exe"), vec!["-x".into(), "-f".into(), archive.into(), "-C".into(), into.into()])
    } else if cfg!(target_os = "macos") {
        (PathBuf::from("/usr/bin/ditto"), vec!["-x".into(), "-k".into(), archive.into(), into.into()])
    } else {
        (PathBuf::from("unzip"), vec!["-q".into(), archive.into(), "-d".into(), into.into()])
    };
    let mut p = super::proc::spawn(&program, &args).context("Cannot unpack the download")?;
    let status = p.child.wait().await?;
    if !status.success() {
        bail!("Unpacking failed ({status})");
    }
    Ok(())
}

fn first_folder(dir: &Path) -> anyhow::Result<PathBuf> {
    std::fs::read_dir(dir)?
        .flatten()
        .map(|e| e.path())
        .find(|p| p.is_dir())
        .ok_or_else(|| anyhow!("The download had an unexpected layout"))
}

const DENO_LICENSE: &str = include_str!("licences/deno-LICENSE.md");
const YTDLP_LICENSE: &str = include_str!("licences/yt-dlp-LICENSE.txt");

/// The notice beside the tools: what each is, its licence, and where FFmpeg's source is.
fn notice() -> String {
    let mut s = String::from(
        "Video tools used by Rustium Downloader\n\
         ======================================\n\n\
         These programs were downloaded once by Rustium Downloader into this folder. Rustium runs\n\
         each one as a separate program; none is part of Rustium itself.\n\n\
         yt-dlp: The Unlicense (public domain). https://github.com/yt-dlp/yt-dlp\n",
    );
    for p in pieces() {
        s.push_str(&format!("{} {}: {}. {}\n", p.name, p.version, p.licence, p.upstream));
    }
    if pieces().iter().any(|p| p.program == "ffmpeg") {
        s.push_str(
            "\nFFmpeg is built without GPL or non-free parts (configured with --enable-version3, so\n\
             LGPL version 3 or later); its libraries are separate DLLs that can be replaced with\n\
             another build. Its licence is in licences/FFmpeg-LICENSE.txt. The source of this build\n\
             is FFmpeg's tag n8.1.4 (https://git.ffmpeg.org/ffmpeg.git, https://ffmpeg.org/releases/),\n\
             built with the scripts at https://github.com/FFmpeg-Builds/FFmpeg-Builds; Rustium keeps\n\
             copies of both on its release page and sends them on request.\n",
        );
    }
    s.push_str("\n--- Deno licence ---\n\n");
    s.push_str(DENO_LICENSE);
    s.push_str("\n\n--- yt-dlp licence ---\n\n");
    s.push_str(YTDLP_LICENSE);
    s
}

fn write_notices(bin: &Path) -> anyhow::Result<()> {
    let licences = bin.join("licences");
    std::fs::create_dir_all(&licences)?;
    write_atomic(&licences.join("VIDEO-TOOLS-NOTICES.txt"), notice().as_bytes())?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_piece_is_pinned_properly() {
        for p in [&FFMPEG_WIN64, &DENO_WIN64, &DENO_MAC_ARM, &DENO_MAC_X64] {
            assert_eq!(p.sha256.len(), 64, "{}", p.mirror_name);
            assert!(p.sha256.chars().all(|c| c.is_ascii_hexdigit() && !c.is_ascii_uppercase()));
            assert!(p.size > 1_000_000);
            assert!(p.upstream.starts_with("https://github.com/"));
            let [mirror, upstream] = p.urls();
            assert!(mirror.starts_with(MIRROR) && mirror.ends_with(".zip"));
            assert_eq!(upstream, p.upstream);
        }
    }

    #[test]
    fn this_system_gets_its_pieces() {
        let names: Vec<&str> = pieces().iter().map(|p| p.program).collect();
        if cfg!(windows) {
            assert_eq!(names, ["ffmpeg", "deno"]);
        } else if cfg!(target_os = "macos") {
            assert_eq!(names, ["deno"]);
        }
    }

    #[test]
    fn the_notice_names_every_licence() {
        let n = notice();
        assert!(n.contains("The Unlicense") && n.contains("Deno") && n.contains("MIT License"));
        if cfg!(windows) {
            assert!(n.contains("LGPL") && n.contains("n8.1.4"));
        }
    }

    #[test]
    fn failures_read_plainly() {
        assert!(plain("FFmpeg could not be set up: FFmpeg did not match its checksum").contains("checksum"));
        assert!(plain("error sending request for url (https://github.com/...)").contains("could not reach"));
    }
}
