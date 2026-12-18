//! "Stream with Rustium Downloader" on video and audio files, and opening
//! .torrent files and magnet links with the app.
//!
//! Windows: a classic Explorer entry (Windows 11 lists it under "Show more
//! options"), "Open with" entries, and the app listed under Default apps.
//! It only takes over .torrent files and magnet links nobody else handles.
//! Mac: a Finder Quick Action; Open With and magnet links come from the
//! app's Info.plist.

use std::io;
use std::path::Path;

/// What the Explorer and Finder entries say.
pub const STREAM_LABEL: &str = "Stream with Rustium Downloader";

/// Registers everything for this copy of the app. Returns whether anything
/// changed (Explorer is told to look again only then).
pub fn register(exe: &Path) -> io::Result<bool> {
    imp::register(exe)
}

/// Removes everything `register` added (for uninstalling).
pub fn unregister(exe: &Path) -> io::Result<()> {
    imp::unregister(exe)
}

/// Whether the Stream entry points at this copy.
pub fn stream_entry_ready(exe: &Path) -> bool {
    imp::stream_entry_ready(exe)
}

/// Opens the system's default apps page for Rustium Downloader, where the
/// user can make it the app for .torrent files and magnet links.
pub fn open_default_apps() -> io::Result<()> {
    imp::open_default_apps()
}

#[cfg(windows)]
mod imp {
    use std::io;
    use std::path::Path;

    use crate::protocol::media_extensions;
    use crate::reg::{self, Hive};

    const VERB: &str = "RustiumDownloader.Stream";
    const TORRENT: &str = "RustiumDownloader.Torrent";
    const MAGNET: &str = "RustiumDownloader.Magnet";
    const CLASSES: &str = r"Software\Classes";
    const CAPS: &str = r"Software\Rustium\Downloader\Capabilities";
    const APP: &str = "Rustium Downloader";

    struct Commands {
        stream: String,
        open: String,
        icon: String,
    }

    fn commands(exe: &Path) -> Commands {
        let exe = format!("\"{}\"", exe.display());
        Commands { stream: format!("{exe} --stream \"%1\""), open: format!("{exe} \"%1\""), icon: format!("{exe},0") }
    }

    /// Keys under SystemFileAssociations that carry the Stream entry: video
    /// and audio as a whole, plus each media extension Windows doesn't count
    /// as either (so no file shows the entry twice).
    fn stream_keys() -> (Vec<String>, Vec<String>) {
        let mut on = vec!["video".to_string(), "audio".to_string()];
        let mut off = Vec::new();
        for ext in media_extensions() {
            let perceived = reg::get(Hive::Classes, &format!(".{ext}"), Some("PerceivedType")).unwrap_or_default();
            let key = format!(".{ext}");
            if matches!(perceived.to_ascii_lowercase().as_str(), "video" | "audio") {
                off.push(key);
            } else {
                on.push(key);
            }
        }
        let path = |k: &String| format!(r"{CLASSES}\SystemFileAssociations\{k}\shell\{VERB}");
        (on.iter().map(path).collect(), off.iter().map(path).collect())
    }

    pub fn register(exe: &Path) -> io::Result<bool> {
        let c = commands(exe);
        let mut changed = false;
        let (on, off) = stream_keys();
        for key in &on {
            changed |= reg::set(key, Some("MUIVerb"), super::STREAM_LABEL)?;
            changed |= reg::set(key, Some("Icon"), &c.icon)?;
            changed |= reg::set(&format!(r"{key}\command"), None, &c.stream)?;
        }
        for key in &off {
            if reg::exists(Hive::User, key) {
                reg::delete_tree(key)?;
                changed = true;
            }
        }

        // .torrent files: our own type, offered under "Open with"; the
        // default only when no other app has claimed .torrent.
        let progid = format!(r"{CLASSES}\{TORRENT}");
        changed |= reg::set(&progid, None, "Torrent file")?;
        changed |= reg::set(&format!(r"{progid}\DefaultIcon"), None, &c.icon)?;
        changed |= reg::set(&format!(r"{progid}\shell\open\command"), None, &c.open)?;
        reg::set_marker(&format!(r"{CLASSES}\.torrent\OpenWithProgids"), TORRENT)?;
        let current = reg::get(Hive::Classes, ".torrent", None).unwrap_or_default();
        if current.is_empty() || current == TORRENT {
            changed |= reg::set(&format!(r"{CLASSES}\.torrent"), None, TORRENT)?;
            changed |= reg::set(&format!(r"{CLASSES}\.torrent"), Some("Content Type"), "application/x-bittorrent")?;
        }

        // Magnet links: the same, as a link type.
        let magnet = format!(r"{CLASSES}\{MAGNET}");
        changed |= reg::set(&magnet, None, "URL:Magnet link")?;
        changed |= reg::set(&magnet, Some("URL Protocol"), "")?;
        changed |= reg::set(&format!(r"{magnet}\DefaultIcon"), None, &c.icon)?;
        changed |= reg::set(&format!(r"{magnet}\shell\open\command"), None, &c.open)?;
        let scheme = format!(r"{CLASSES}\magnet");
        let owner = reg::get(Hive::Classes, r"magnet\shell\open\command", None).unwrap_or_default();
        if owner.is_empty() || owns(&owner, exe) {
            changed |= reg::set(&scheme, None, "URL:Magnet link")?;
            changed |= reg::set(&scheme, Some("URL Protocol"), "")?;
            changed |= reg::set(&format!(r"{scheme}\DefaultIcon"), None, &c.icon)?;
            changed |= reg::set(&format!(r"{scheme}\shell\open\command"), None, &c.open)?;
        }

        // "Open with" lists the app for torrents, videos and songs.
        if let Some(name) = exe.file_name() {
            let app = format!(r"{CLASSES}\Applications\{}", name.to_string_lossy());
            changed |= reg::set(&app, Some("FriendlyAppName"), APP)?;
            changed |= reg::set(&format!(r"{app}\shell\open\command"), None, &c.open)?;
            for ext in std::iter::once("torrent").chain(media_extensions()) {
                reg::set_marker(&format!(r"{app}\SupportedTypes"), &format!(".{ext}"))?;
            }
        }

        // Settings, Default apps: the user can make it the app for both.
        changed |= reg::set(CAPS, Some("ApplicationName"), APP)?;
        changed |= reg::set(CAPS, Some("ApplicationDescription"), "Downloads, torrents, and play on your TV")?;
        changed |= reg::set(CAPS, Some("ApplicationIcon"), &c.icon)?;
        changed |= reg::set(&format!(r"{CAPS}\FileAssociations"), Some(".torrent"), TORRENT)?;
        changed |= reg::set(&format!(r"{CAPS}\URLAssociations"), Some("magnet"), MAGNET)?;
        changed |= reg::set(r"Software\RegisteredApplications", Some(APP), CAPS)?;

        if changed {
            notify();
        }
        Ok(changed)
    }

    fn owns(command: &str, exe: &Path) -> bool {
        command.to_ascii_lowercase().contains(&exe.to_string_lossy().to_ascii_lowercase())
    }

    pub fn unregister(exe: &Path) -> io::Result<()> {
        let (on, off) = stream_keys();
        for key in on.iter().chain(&off) {
            reg::delete_tree(key)?;
        }
        reg::delete_tree(&format!(r"{CLASSES}\{TORRENT}"))?;
        reg::delete_tree(&format!(r"{CLASSES}\{MAGNET}"))?;
        reg::delete_value(&format!(r"{CLASSES}\.torrent\OpenWithProgids"), TORRENT)?;
        if reg::get(Hive::User, &format!(r"{CLASSES}\.torrent"), None).as_deref() == Some(TORRENT) {
            reg::delete_value(&format!(r"{CLASSES}\.torrent"), "")?;
        }
        let magnet = reg::get(Hive::User, &format!(r"{CLASSES}\magnet\shell\open\command"), None).unwrap_or_default();
        if owns(&magnet, exe) {
            reg::delete_tree(&format!(r"{CLASSES}\magnet"))?;
        }
        if let Some(name) = exe.file_name() {
            reg::delete_tree(&format!(r"{CLASSES}\Applications\{}", name.to_string_lossy()))?;
        }
        reg::delete_tree(r"Software\Rustium\Downloader\Capabilities")?;
        reg::delete_value(r"Software\RegisteredApplications", APP)?;
        notify();
        Ok(())
    }

    pub fn stream_entry_ready(exe: &Path) -> bool {
        let want = commands(exe).stream;
        let key = format!(r"{CLASSES}\SystemFileAssociations\video\shell\{VERB}\command");
        reg::get(Hive::User, &key, None).is_some_and(|c| c.eq_ignore_ascii_case(&want))
    }

    pub fn open_default_apps() -> io::Result<()> {
        std::process::Command::new("explorer.exe")
            .arg("ms-settings:defaultapps?registeredAppUser=Rustium%20Downloader")
            .spawn()
            .map(|_| ())
    }

    fn notify() {
        use windows_sys::Win32::UI::Shell::{SHCNE_ASSOCCHANGED, SHCNF_IDLIST, SHChangeNotify};
        unsafe { SHChangeNotify(SHCNE_ASSOCCHANGED as i32, SHCNF_IDLIST, std::ptr::null(), std::ptr::null()) };
    }
}

#[cfg(target_os = "macos")]
mod imp {
    use std::io;
    use std::path::{Path, PathBuf};

    const INFO: &str = include_str!("mac/Info.plist");
    const WORKFLOW: &str = include_str!("mac/document.wflow");

    fn workflow_dir() -> PathBuf {
        let home = std::env::var_os("HOME").map(PathBuf::from).unwrap_or_default();
        home.join("Library/Services").join(format!("{}.workflow", super::STREAM_LABEL))
    }

    fn xml_escape(text: &str) -> String {
        text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
    }

    /// The Quick Action's shell script names this copy of the app.
    fn document(exe: &Path) -> String {
        let quoted = exe.to_string_lossy().replace('\'', r"'\''");
        WORKFLOW.replace("@EXE@", &xml_escape(&quoted))
    }

    pub fn register(exe: &Path) -> io::Result<bool> {
        let contents = workflow_dir().join("Contents");
        let doc = document(exe);
        let doc_path = contents.join("document.wflow");
        if std::fs::read_to_string(&doc_path).ok().as_deref() == Some(doc.as_str()) {
            return Ok(false);
        }
        std::fs::create_dir_all(&contents)?;
        std::fs::write(contents.join("Info.plist"), INFO)?;
        std::fs::write(&doc_path, doc)?;
        // Ask the Services menu to read the new Quick Action now.
        let _ = std::process::Command::new("/System/Library/CoreServices/pbs").arg("-update").status();
        Ok(true)
    }

    pub fn unregister(_exe: &Path) -> io::Result<()> {
        match std::fs::remove_dir_all(workflow_dir()) {
            Err(err) if err.kind() != io::ErrorKind::NotFound => Err(err),
            _ => Ok(()),
        }
    }

    pub fn stream_entry_ready(exe: &Path) -> bool {
        std::fs::read_to_string(workflow_dir().join("Contents/document.wflow")).ok().as_deref() == Some(document(exe).as_str())
    }

    pub fn open_default_apps() -> io::Result<()> {
        Err(io::Error::new(io::ErrorKind::Unsupported, "On a Mac, choose the app in a file's Get Info window"))
    }
}

#[cfg(not(any(windows, target_os = "macos")))]
mod imp {
    use std::io;
    use std::path::Path;

    pub fn register(_exe: &Path) -> io::Result<bool> {
        Ok(false)
    }

    pub fn unregister(_exe: &Path) -> io::Result<()> {
        Ok(())
    }

    pub fn stream_entry_ready(_exe: &Path) -> bool {
        false
    }

    pub fn open_default_apps() -> io::Result<()> {
        Err(io::Error::from(io::ErrorKind::Unsupported))
    }
}
