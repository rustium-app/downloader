//! What kind of copy is running (installed, portable, Mac app), and installing a downloaded
//! update the next time the app starts.
//!
//! The update waits in `<data>/update/` with `pending.json`. At start, before any window,
//! `apply_pending` checks its SHA-256 again and then:
//! - Windows, installed: runs the setup silently; it replaces the app and opens it again.
//! - Windows, portable: unpacks the zip, swaps the exe (a running exe may be renamed) and
//!   starts the new one.
//! - Mac: copies the new app out of the .dmg in place of this one and opens it.
//!
//! Two failed tries and the update is dropped, so a broken update cannot stop the app starting.

use super::verify::{sha256_file, to_hex};
use super::Package;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::process::Command;

const MAX_ATTEMPTS: u32 = 2;
/// Set on a copy started by "Restart to update": wait for this process id to end first.
const WAIT_ENV: &str = "RUSTIUM_WAIT_FOR_PID";

impl Package {
    /// The copy running now, or None for builds the updater does not manage (cargo run, a
    /// bare binary).
    pub fn detect() -> Option<Package> {
        let exe = std::env::current_exe().ok()?;
        let dir = exe.parent()?;
        if cfg!(windows) {
            if dir.join("portable.txt").is_file() {
                return Some(Package::WindowsPortable);
            }
            if dir.join("unins000.exe").is_file() {
                return Some(Package::WindowsSetup);
            }
            None
        } else if cfg!(target_os = "macos") {
            mac_bundle(&exe).map(|_| Package::MacDmg)
        } else {
            None
        }
    }
}

/// A portable copy keeps its data in a "data" folder beside the exe, marked by portable.txt.
pub fn portable_data_dir() -> Option<PathBuf> {
    let exe = std::env::current_exe().ok()?;
    let dir = exe.parent()?;
    dir.join("portable.txt").is_file().then(|| dir.join("data"))
}

/// `/Applications/Rustium Downloader.app` for `.../Rustium Downloader.app/Contents/MacOS/exe`.
fn mac_bundle(exe: &Path) -> Option<PathBuf> {
    let macos = exe.parent()?;
    let contents = macos.parent()?;
    let bundle = contents.parent()?;
    (macos.file_name()? == "MacOS" && contents.file_name()? == "Contents" && bundle.extension()? == "app")
        .then(|| bundle.to_path_buf())
}

/// A verified update waiting to be installed.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub(crate) struct Pending {
    pub version: String,
    /// File name inside the update folder.
    pub file: String,
    pub sha256: String,
    pub package: Package,
    #[serde(default)]
    pub attempts: u32,
}

pub(crate) fn update_dir(data_dir: &Path) -> PathBuf {
    data_dir.join("update")
}

pub(crate) fn read_pending(dir: &Path) -> Option<Pending> {
    serde_json::from_slice(&std::fs::read(dir.join("pending.json")).ok()?).ok()
}

pub(crate) fn write_pending(dir: &Path, p: &Pending) -> std::io::Result<()> {
    std::fs::create_dir_all(dir)?;
    let tmp = dir.join("pending.json.tmp");
    std::fs::write(&tmp, serde_json::to_vec_pretty(p).map_err(std::io::Error::other)?)?;
    std::fs::rename(tmp, dir.join("pending.json"))
}

/// Removes the waiting update and its file.
pub(crate) fn drop_pending(dir: &Path) {
    if let Some(p) = read_pending(dir) {
        let _ = std::fs::remove_file(dir.join(&p.file));
    }
    let _ = std::fs::remove_file(dir.join("pending.json"));
}

/// The pending update is newer than `current` (so it is still to be installed).
pub(crate) fn is_newer(version: &str, current: &str) -> bool {
    match (semver::Version::parse(version), semver::Version::parse(current)) {
        (Ok(theirs), Ok(ours)) => theirs > ours,
        _ => false,
    }
}

/// Call first thing in `main`. When this copy was started by "Restart to update", waits
/// (up to 15 s) for the old copy to quit, so the two never run side by side.
pub fn wait_for_previous() {
    let Some(pid) = std::env::var(WAIT_ENV).ok().and_then(|v| v.parse::<u32>().ok()) else { return };
    // Called at the start of main, before any other thread exists.
    std::env::remove_var(WAIT_ENV);
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(15);
    while process_alive(pid) && std::time::Instant::now() < deadline {
        std::thread::sleep(std::time::Duration::from_millis(100));
    }
}

/// Starts a new copy of the app that installs the waiting update once this one has quit.
/// The caller quits right after.
pub fn restart_to_update() -> std::io::Result<()> {
    let exe = std::env::current_exe()?;
    Command::new(exe).env(WAIT_ENV, std::process::id().to_string()).spawn()?;
    Ok(())
}

/// Installs a waiting update. Returns true when the app must exit now (the installer or the
/// new copy takes over); false to start normally.
pub fn apply_pending(data_dir: &Path, current: &str) -> bool {
    let dir = update_dir(data_dir);
    clean_leftovers(&dir);
    let Some(mut p) = read_pending(&dir) else { return false };
    if !is_newer(&p.version, current) || p.attempts >= MAX_ATTEMPTS {
        // Installed (this copy is that version or newer), or tried enough.
        drop_pending(&dir);
        return false;
    }
    let file = dir.join(&p.file);
    // The file sat on disk since it was checked: check it again before running anything.
    match sha256_file(&file) {
        Ok(hash) if to_hex(&hash) == p.sha256 => {}
        _ => {
            drop_pending(&dir);
            return false;
        }
    }
    p.attempts += 1;
    if write_pending(&dir, &p).is_err() {
        return false;
    }
    let result = match p.package {
        Package::WindowsSetup => run_setup(&file),
        Package::WindowsPortable => swap_portable(&dir, &file),
        Package::MacDmg => swap_mac(&dir, &file),
    };
    match result {
        Ok(()) => true,
        Err(err) => {
            eprintln!("rustium-downloader: could not install update {}: {err:#}", p.version);
            false
        }
    }
}

/// Files an earlier update left behind: the old portable exe, the unpacked zip, a mount point.
fn clean_leftovers(dir: &Path) {
    if let Ok(exe) = std::env::current_exe() {
        let _ = std::fs::remove_file(old_exe_path(&exe));
    }
    let _ = std::fs::remove_dir_all(dir.join("stage"));
}

fn old_exe_path(exe: &Path) -> PathBuf {
    let mut name = exe.file_name().unwrap_or_default().to_os_string();
    name.push(".old");
    exe.with_file_name(name)
}

fn run_setup(setup: &Path) -> anyhow::Result<()> {
    // The installer closes nothing of ours (this copy has opened no window yet), replaces the
    // files and starts the app again (/RELAUNCH=1, see packaging/windows).
    Command::new(setup)
        .args(["/VERYSILENT", "/SUPPRESSMSGBOXES", "/NORESTART", "/RELAUNCH=1"])
        .spawn()?;
    Ok(())
}

fn swap_portable(dir: &Path, zip: &Path) -> anyhow::Result<()> {
    let exe = std::env::current_exe()?;
    let folder = exe.parent().ok_or_else(|| anyhow::anyhow!("no app folder"))?.to_path_buf();
    let stage = dir.join("stage");
    let _ = std::fs::remove_dir_all(&stage);
    std::fs::create_dir_all(&stage)?;
    // tar.exe ships with Windows 10 and later and reads zip files. Run it from System32 by its
    // full path, never from PATH.
    let system = std::env::var_os("SystemRoot").map(PathBuf::from).unwrap_or_else(|| PathBuf::from(r"C:\Windows"));
    let status = Command::new(system.join("System32").join("tar.exe"))
        .arg("-xf")
        .arg(zip)
        .arg("-C")
        .arg(&stage)
        .status()?;
    if !status.success() {
        anyhow::bail!("could not unpack the update ({status})");
    }
    let new_folder = stage.join("Rustium Downloader");
    let new_exe = new_folder.join("rustium-downloader.exe");
    if !new_exe.is_file() {
        anyhow::bail!("the update has no rustium-downloader.exe");
    }
    let old = old_exe_path(&exe);
    let _ = std::fs::remove_file(&old);
    std::fs::rename(&exe, &old)?;
    if let Err(err) = std::fs::copy(&new_exe, &exe) {
        let _ = std::fs::rename(&old, &exe);
        return Err(err.into());
    }
    // Licence files come along; portable.txt and the data folder stay as they are.
    for entry in std::fs::read_dir(&new_folder)?.flatten() {
        let name = entry.file_name();
        let skip = name == "rustium-downloader.exe" || name == "portable.txt";
        if !skip && entry.path().is_file() {
            let _ = std::fs::copy(entry.path(), folder.join(&name));
        }
    }
    // The new copy waits for this one to end, so it can delete the old exe at its start.
    Command::new(&exe).current_dir(&folder).env(WAIT_ENV, std::process::id().to_string()).spawn()?;
    Ok(())
}

fn swap_mac(dir: &Path, dmg: &Path) -> anyhow::Result<()> {
    let exe = std::env::current_exe()?;
    let bundle = mac_bundle(&exe).ok_or_else(|| anyhow::anyhow!("not inside an app bundle"))?;
    let parent = bundle.parent().ok_or_else(|| anyhow::anyhow!("no folder above the app"))?.to_path_buf();
    let name = bundle.file_name().unwrap_or_default().to_string_lossy().into_owned();
    let mount = dir.join("mnt");
    let _ = std::fs::create_dir_all(&mount);
    let attached = Command::new("/usr/bin/hdiutil")
        .args(["attach", "-nobrowse", "-readonly", "-noautoopen", "-mountpoint"])
        .arg(&mount)
        .arg(dmg)
        .status()?;
    if !attached.success() {
        anyhow::bail!("could not open the update ({attached})");
    }
    let staged = parent.join(format!(".{name}.new"));
    let copied = copy_mounted_app(&mount, &staged);
    let _ = Command::new("/usr/bin/hdiutil").args(["detach", "-quiet"]).arg(&mount).status();
    if let Err(err) = copied {
        let _ = std::fs::remove_dir_all(&staged);
        // No write access to the folder (an admin-only /Applications): show the .dmg instead,
        // so the new app can be dragged across by hand.
        let _ = Command::new("/usr/bin/open").arg(dmg).spawn();
        return Err(err);
    }
    let old = parent.join(format!(".{name}.old"));
    let _ = std::fs::remove_dir_all(&old);
    std::fs::rename(&bundle, &old)?;
    if let Err(err) = std::fs::rename(&staged, &bundle) {
        let _ = std::fs::rename(&old, &bundle);
        return Err(err.into());
    }
    let _ = std::fs::remove_dir_all(&old);
    Command::new("/usr/bin/open").arg("-n").arg(&bundle).spawn()?;
    Ok(())
}

/// Copies the app inside a mounted .dmg to `staged`.
fn copy_mounted_app(mount: &Path, staged: &Path) -> anyhow::Result<()> {
    let src = std::fs::read_dir(mount)?
        .flatten()
        .map(|e| e.path())
        .find(|p| p.extension().is_some_and(|x| x == "app"))
        .ok_or_else(|| anyhow::anyhow!("the update has no app"))?;
    let _ = std::fs::remove_dir_all(staged);
    // ditto keeps the signature and the bundle's attributes intact.
    let status = Command::new("/usr/bin/ditto").arg(&src).arg(staged).status()?;
    if !status.success() {
        anyhow::bail!("could not copy the new app ({status})");
    }
    Ok(())
}

#[cfg(windows)]
fn process_alive(pid: u32) -> bool {
    use windows_sys::Win32::Foundation::{CloseHandle, WAIT_TIMEOUT};
    use windows_sys::Win32::System::Threading::{OpenProcess, WaitForSingleObject, PROCESS_SYNCHRONIZE};
    // SAFETY: plain handle use; the handle is closed before returning.
    unsafe {
        let handle = OpenProcess(PROCESS_SYNCHRONIZE, 0, pid);
        if handle.is_null() {
            return false;
        }
        let alive = WaitForSingleObject(handle, 0) == WAIT_TIMEOUT;
        CloseHandle(handle);
        alive
    }
}

#[cfg(unix)]
fn process_alive(pid: u32) -> bool {
    // SAFETY: signal 0 only asks whether the process exists.
    unsafe { libc::kill(pid as libc::pid_t, 0) == 0 }
}

#[cfg(not(any(windows, unix)))]
fn process_alive(_pid: u32) -> bool {
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_the_mac_bundle() {
        let exe = Path::new("/Applications/Rustium Downloader.app/Contents/MacOS/rustium-downloader");
        assert_eq!(mac_bundle(exe).unwrap(), Path::new("/Applications/Rustium Downloader.app"));
        assert!(mac_bundle(Path::new("/Users/me/target/release/rustium-downloader")).is_none());
    }

    #[test]
    fn pending_updates_are_dropped_once_installed_or_after_two_tries() {
        let data = std::env::temp_dir().join(format!("rustium-apply-{}", std::process::id()));
        let dir = update_dir(&data);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("u.bin"), b"abc").unwrap();
        let p = Pending {
            version: "0.2.0".into(),
            file: "u.bin".into(),
            sha256: "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad".into(),
            package: Package::WindowsSetup,
            attempts: 0,
        };
        // Already on 0.2.0: nothing to do, and the leftovers go.
        write_pending(&dir, &p).unwrap();
        assert!(!apply_pending(&data, "0.2.0"));
        assert!(read_pending(&dir).is_none() && !dir.join("u.bin").exists());
        // Tried twice: dropped without running anything.
        std::fs::write(dir.join("u.bin"), b"abc").unwrap();
        write_pending(&dir, &Pending { attempts: 2, ..p.clone() }).unwrap();
        assert!(!apply_pending(&data, "0.1.0"));
        assert!(read_pending(&dir).is_none());
        // A file that changed on disk is never run.
        std::fs::write(dir.join("u.bin"), b"abd").unwrap();
        write_pending(&dir, &p).unwrap();
        assert!(!apply_pending(&data, "0.1.0"));
        assert!(read_pending(&dir).is_none());
        std::fs::remove_dir_all(&data).unwrap();
    }

    #[test]
    fn versions_compare() {
        assert!(is_newer("0.2.0", "0.1.9"));
        assert!(!is_newer("0.2.0", "0.2.0"));
        assert!(!is_newer("junk", "0.1.0"));
    }

    #[test]
    fn this_process_is_alive() {
        assert!(process_alive(std::process::id()));
    }
}
