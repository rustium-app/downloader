//! Telling each browser where the helper is, checking it still points at
//! this copy of the app, and Repair.
//!
//! Browsers find a native messaging helper through a small JSON manifest:
//! on Windows a registry key per browser names the file, on Mac the file sits
//! in a NativeMessagingHosts folder per browser. The manifest names the app
//! itself: the browser starts `rustium-downloader` with its extension's
//! address, and the app runs as the helper (see `host`).

use std::io;
use std::path::{Path, PathBuf};
#[cfg(any(windows, target_os = "macos"))]
use std::process::Command;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

use crate::{CHROMIUM_IDS, FIREFOX_ID, HOST_NAME};

/// The browsers the extension supports.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Browser {
    Chrome,
    Edge,
    Brave,
    Opera,
    Vivaldi,
    Chromium,
    Firefox,
}

impl Browser {
    pub const ALL: [Browser; 7] = [
        Browser::Chrome,
        Browser::Edge,
        Browser::Brave,
        Browser::Opera,
        Browser::Vivaldi,
        Browser::Chromium,
        Browser::Firefox,
    ];

    pub fn id(self) -> &'static str {
        match self {
            Browser::Chrome => "chrome",
            Browser::Edge => "edge",
            Browser::Brave => "brave",
            Browser::Opera => "opera",
            Browser::Vivaldi => "vivaldi",
            Browser::Chromium => "chromium",
            Browser::Firefox => "firefox",
        }
    }

    pub fn from_id(id: &str) -> Option<Browser> {
        Browser::ALL.into_iter().find(|b| b.id().eq_ignore_ascii_case(id))
    }

    pub fn name(self) -> &'static str {
        match self {
            Browser::Chrome => "Google Chrome",
            Browser::Edge => "Microsoft Edge",
            Browser::Brave => "Brave",
            Browser::Opera => "Opera",
            Browser::Vivaldi => "Vivaldi",
            Browser::Chromium => "Chromium",
            Browser::Firefox => "Firefox",
        }
    }

    pub fn is_firefox(self) -> bool {
        self == Browser::Firefox
    }

    /// Where to get the extension for this browser.
    pub fn extension_page(self) -> &'static str {
        if self.is_firefox() {
            "https://rustium.app/downloader/extension#firefox"
        } else {
            "https://rustium.app/downloader/extension"
        }
    }

    /// The browser's own page for its extensions, where Developer mode and
    /// Load unpacked are.
    pub fn extensions_url(self) -> &'static str {
        match self {
            Browser::Chrome | Browser::Chromium => "chrome://extensions",
            Browser::Edge => "edge://extensions",
            Browser::Brave => "brave://extensions",
            Browser::Opera => "opera://extensions",
            Browser::Vivaldi => "vivaldi://extensions",
            Browser::Firefox => "about:addons",
        }
    }

    /// The extension's page in this browser's add-on store, once its listing
    /// is live. FILL IN at publishing: the Chrome Web Store page (it also
    /// serves Chrome, Brave, Vivaldi and Opera), Edge Add-ons and Firefox
    /// Add-ons, and add each store's extension id to `CHROMIUM_IDS`.
    pub fn store_page(self) -> Option<&'static str> {
        const CHROME_WEB_STORE: Option<&str> = None;
        const EDGE_ADD_ONS: Option<&str> = None;
        const FIREFOX_ADD_ONS: Option<&str> = None;
        match self {
            Browser::Edge => EDGE_ADD_ONS.or(CHROME_WEB_STORE),
            Browser::Firefox => FIREFOX_ADD_ONS,
            _ => CHROME_WEB_STORE,
        }
    }

    /// Opens `url` in this browser: its own program, found where the browser
    /// registered itself, so a page such as chrome://extensions opens there
    /// and not in the computer's default browser.
    pub fn open_in(self, url: &str) -> io::Result<()> {
        #[cfg(windows)]
        {
            let exe = self.program().ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "the browser's program wasn't found"))?;
            Command::new(exe).arg(url).spawn().map(|_| ())
        }
        #[cfg(target_os = "macos")]
        {
            Command::new("/usr/bin/open").arg("-a").arg(self.mac_app()).arg(url).spawn().map(|_| ())
        }
        #[cfg(not(any(windows, target_os = "macos")))]
        {
            let _ = url;
            Err(io::Error::new(io::ErrorKind::Unsupported, "not on this system"))
        }
    }

    /// The browser's entries under StartMenuInternet: (hive, key path).
    #[cfg(windows)]
    fn start_menu_entries(self) -> Vec<(crate::reg::Hive, String)> {
        use crate::reg::{self, Hive};
        const KEY: &str = r"Software\Clients\StartMenuInternet";
        const KEY32: &str = r"Software\WOW6432Node\Clients\StartMenuInternet";
        [(Hive::User, KEY), (Hive::Machine, KEY), (Hive::Machine, KEY32)]
            .into_iter()
            .flat_map(|(hive, key)| reg::subkeys(hive, key).into_iter().map(move |name| (hive, format!(r"{key}\{name}"), name)))
            .filter(|(_, _, name)| self.is_start_menu_name(name))
            .map(|(hive, path, _)| (hive, path))
            .collect()
    }

    #[cfg(windows)]
    fn is_start_menu_name(self, name: &str) -> bool {
        let n = name.to_lowercase();
        match self {
            Browser::Chrome => n.starts_with("google chrome"),
            Browser::Edge => n.starts_with("microsoft edge"),
            Browser::Brave => n.starts_with("brave"),
            Browser::Opera => n.starts_with("opera"),
            Browser::Vivaldi => n.starts_with("vivaldi"),
            Browser::Chromium => n.starts_with("chromium"),
            Browser::Firefox => n.starts_with("firefox"),
        }
    }

    /// The browser's program, from its StartMenuInternet open command.
    #[cfg(windows)]
    fn program(self) -> Option<PathBuf> {
        self.start_menu_entries().into_iter().find_map(|(hive, key)| {
            let command = crate::reg::get(hive, &format!(r"{key}\shell\open\command"), None)?;
            let exe = match command.trim().strip_prefix('"') {
                Some(rest) => rest.split('"').next()?.to_string(),
                None => command.split_whitespace().next()?.to_string(),
            };
            let exe = PathBuf::from(exe);
            exe.exists().then_some(exe)
        })
    }

    /// The browser from the name of its program (the window that started the helper).
    pub fn from_exe(name: &str) -> Option<Browser> {
        let name = name.to_ascii_lowercase();
        let name = name.trim_end_matches(".exe");
        Some(match name {
            "chrome" | "google chrome" => Browser::Chrome,
            "msedge" | "microsoft edge" => Browser::Edge,
            "brave" | "brave browser" => Browser::Brave,
            "opera" | "launcher" => Browser::Opera,
            "vivaldi" => Browser::Vivaldi,
            "chromium" => Browser::Chromium,
            "firefox" => Browser::Firefox,
            _ => return None,
        })
    }

    /// HKCU keys this browser reads helpers from (Chromium-based browsers
    /// other than Edge also read Chrome's).
    #[cfg(windows)]
    fn win_keys(self) -> &'static [&'static str] {
        const CHROME: &str = r"Software\Google\Chrome\NativeMessagingHosts";
        match self {
            Browser::Chrome | Browser::Opera => &[CHROME],
            Browser::Edge => &[r"Software\Microsoft\Edge\NativeMessagingHosts"],
            Browser::Brave => &[r"Software\BraveSoftware\Brave-Browser\NativeMessagingHosts", CHROME],
            Browser::Vivaldi => &[r"Software\Vivaldi\NativeMessagingHosts", CHROME],
            Browser::Chromium => &[r"Software\Chromium\NativeMessagingHosts", CHROME],
            Browser::Firefox => &[r"Software\Mozilla\NativeMessagingHosts"],
        }
    }

    /// Folders under ~/Library/Application Support this browser reads helpers from.
    #[cfg(target_os = "macos")]
    fn mac_dirs(self) -> &'static [&'static str] {
        match self {
            Browser::Chrome => &["Google/Chrome/NativeMessagingHosts"],
            Browser::Edge => &["Microsoft Edge/NativeMessagingHosts"],
            Browser::Brave => &["BraveSoftware/Brave-Browser/NativeMessagingHosts"],
            Browser::Opera => &["com.operasoftware.Opera/NativeMessagingHosts", "Google/Chrome/NativeMessagingHosts"],
            Browser::Vivaldi => &["Vivaldi/NativeMessagingHosts"],
            Browser::Chromium => &["Chromium/NativeMessagingHosts"],
            Browser::Firefox => &["Mozilla/NativeMessagingHosts"],
        }
    }

    #[cfg(target_os = "macos")]
    fn mac_app(self) -> &'static str {
        match self {
            Browser::Chrome => "Google Chrome.app",
            Browser::Edge => "Microsoft Edge.app",
            Browser::Brave => "Brave Browser.app",
            Browser::Opera => "Opera.app",
            Browser::Vivaldi => "Vivaldi.app",
            Browser::Chromium => "Chromium.app",
            Browser::Firefox => "Firefox.app",
        }
    }

    /// Whether the browser is on this computer.
    pub fn installed(self) -> bool {
        #[cfg(windows)]
        {
            !self.start_menu_entries().is_empty()
        }
        #[cfg(target_os = "macos")]
        {
            let home = std::env::var_os("HOME").map(PathBuf::from).unwrap_or_default();
            [PathBuf::from("/Applications"), home.join("Applications")]
                .iter()
                .any(|dir| dir.join(self.mac_app()).exists())
        }
        #[cfg(not(any(windows, target_os = "macos")))]
        {
            false
        }
    }
}

/// How a browser's connection stands, in the order the app shows them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    /// The extension has talked to the app.
    Connected,
    /// The browser is set up; the extension hasn't been added (or not lately).
    AddExtension,
    /// The browser can't reach this copy of the app: Repair fixes it.
    NeedsRepair,
}

/// One browser's connection, for the app's Browsers list.
#[derive(Clone, Debug)]
pub struct BrowserStatus {
    pub browser: Browser,
    pub installed: bool,
    /// Ok when the browser's registration points at this copy of the app.
    pub setup: Result<(), String>,
    /// When the extension last said hello (browser start, or a download).
    pub last_seen: Option<SystemTime>,
    pub extension_version: Option<String>,
}

/// Not seen for this long, the extension may have been removed.
const STALE: Duration = Duration::from_secs(14 * 24 * 3600);

impl BrowserStatus {
    pub fn state(&self) -> State {
        if self.setup.is_err() {
            return State::NeedsRepair;
        }
        match self.last_seen.and_then(|t| t.elapsed().ok()) {
            Some(age) if age < STALE => State::Connected,
            _ => State::AddExtension,
        }
    }

    /// A short label: "Connected", "Add the extension", "Needs repair".
    pub fn label(&self) -> &'static str {
        match self.state() {
            State::Connected => "Connected",
            State::AddExtension => "Add the extension",
            State::NeedsRepair => "Needs repair",
        }
    }

    /// One plain sentence under the label.
    pub fn detail(&self) -> String {
        let name = self.browser.name();
        match (self.state(), &self.setup) {
            (State::NeedsRepair, Err(why)) => format!("{name} can't reach Rustium Downloader: {why}."),
            (State::Connected, _) => {
                let ago = self.last_seen.map(ago).unwrap_or_default();
                match &self.extension_version {
                    Some(v) if !v.is_empty() => format!("Extension {v}, last heard from {ago}."),
                    _ => format!("Last heard from {ago}."),
                }
            }
            _ => match self.last_seen {
                Some(t) => format!("Last heard from {}. Is the extension still added to {name}?", ago(t)),
                None => format!("Rustium Downloader is ready for {name}. Add the extension to finish."),
            },
        }
    }
}

fn ago(time: SystemTime) -> String {
    let secs = time.elapsed().map(|d| d.as_secs()).unwrap_or(0);
    let (n, unit) = match secs {
        0..60 => return "just now".into(),
        60..3600 => (secs / 60, "minute"),
        3600..86400 => (secs / 3600, "hour"),
        _ => (secs / 86400, "day"),
    };
    format!("{n} {unit}{} ago", if n == 1 { "" } else { "s" })
}

/// What the extension last told the helper, kept per browser.
#[derive(Debug, Default, Serialize, Deserialize)]
struct Seen {
    last_seen: u64,
    #[serde(default)]
    extension_version: String,
}

/// This copy of the app: where it is and where it keeps its data.
#[derive(Clone, Debug)]
pub struct Setup {
    pub exe: PathBuf,
    pub data_dir: PathBuf,
}

impl Setup {
    pub fn new(exe: PathBuf, data_dir: PathBuf) -> Self {
        Self { exe, data_dir }
    }

    /// This running program and the given data folder.
    pub fn current(data_dir: &Path) -> io::Result<Self> {
        Ok(Self::new(std::env::current_exe()?, data_dir.to_path_buf()))
    }

    fn manifest_text(&self, browser: Browser) -> String {
        let mut manifest = serde_json::json!({
            "name": HOST_NAME,
            "description": "Rustium Downloader",
            "path": self.exe,
            "type": "stdio",
        });
        if browser.is_firefox() {
            manifest["allowed_extensions"] = serde_json::json!([FIREFOX_ID]);
        } else {
            let origins: Vec<String> = CHROMIUM_IDS.iter().map(|id| format!("chrome-extension://{id}/")).collect();
            manifest["allowed_origins"] = serde_json::json!(origins);
        }
        serde_json::to_string_pretty(&manifest).unwrap_or_default()
    }

    /// Every manifest file this browser reads.
    pub fn manifest_paths(&self, browser: Browser) -> Vec<PathBuf> {
        #[cfg(windows)]
        {
            let file = if browser.is_firefox() { "firefox.json" } else { "chromium.json" };
            vec![self.data_dir.join("native-messaging").join(file)]
        }
        #[cfg(target_os = "macos")]
        {
            let home = std::env::var_os("HOME").map(PathBuf::from).unwrap_or_default();
            let support = home.join("Library/Application Support");
            browser.mac_dirs().iter().map(|d| support.join(d).join(format!("{HOST_NAME}.json"))).collect()
        }
        #[cfg(not(any(windows, target_os = "macos")))]
        {
            let _ = browser;
            Vec::new()
        }
    }

    /// Whether the browser's registration points at this copy of the app.
    pub fn check(&self, browser: Browser) -> Result<(), String> {
        #[cfg(windows)]
        for key in browser.win_keys() {
            let key = format!(r"{key}\{HOST_NAME}");
            let Some(path) = crate::reg::get(crate::reg::Hive::User, &key, None) else {
                return Err("it isn't set up yet".into());
            };
            self.check_manifest(browser, Path::new(&path))?;
        }
        #[cfg(not(windows))]
        for path in self.manifest_paths(browser) {
            if !path.exists() {
                return Err("it isn't set up yet".into());
            }
            self.check_manifest(browser, &path)?;
        }
        Ok(())
    }

    fn check_manifest(&self, browser: Browser, path: &Path) -> Result<(), String> {
        let text = std::fs::read_to_string(path).map_err(|_| "its settings file is missing".to_string())?;
        let manifest: serde_json::Value =
            serde_json::from_str(&text).map_err(|_| "its settings file is damaged".to_string())?;
        if manifest["name"] != HOST_NAME || manifest["type"] != "stdio" {
            return Err("its settings file is damaged".into());
        }
        let points_here = manifest["path"]
            .as_str()
            .is_some_and(|p| same_file(Path::new(p), &self.exe));
        if !points_here {
            return Err("it is set up for a copy of the app that has moved or been removed".into());
        }
        let allowed = if browser.is_firefox() {
            manifest["allowed_extensions"].as_array().is_some_and(|a| a.iter().any(|v| v == FIREFOX_ID))
        } else {
            let list = manifest["allowed_origins"].as_array().cloned().unwrap_or_default();
            CHROMIUM_IDS.iter().all(|id| {
                let origin = format!("chrome-extension://{id}/");
                list.iter().any(|v| v.as_str() == Some(origin.as_str()))
            })
        };
        if !allowed {
            return Err("it is set up for an older extension".into());
        }
        Ok(())
    }

    /// Writes the manifest and tells the browser where it is.
    pub fn register(&self, browser: Browser) -> io::Result<()> {
        let text = self.manifest_text(browser);
        for path in self.manifest_paths(browser) {
            if let Some(dir) = path.parent() {
                std::fs::create_dir_all(dir)?;
            }
            if std::fs::read_to_string(&path).ok().as_deref() != Some(text.as_str()) {
                std::fs::write(&path, &text)?;
            }
            #[cfg(windows)]
            for key in browser.win_keys() {
                crate::reg::set(&format!(r"{key}\{HOST_NAME}"), None, &path.to_string_lossy())?;
            }
        }
        Ok(())
    }

    /// Removes this browser's registration (for uninstalling).
    pub fn unregister(&self, browser: Browser) -> io::Result<()> {
        #[cfg(windows)]
        for key in browser.win_keys() {
            crate::reg::delete_tree(&format!(r"{key}\{HOST_NAME}"))?;
        }
        for path in self.manifest_paths(browser) {
            match std::fs::remove_file(&path) {
                Err(err) if err.kind() != io::ErrorKind::NotFound => return Err(err),
                _ => {}
            }
        }
        Ok(())
    }

    /// Sets the browser up again and proves the helper answers. The error
    /// is a sentence to show the user.
    pub fn repair(&self, browser: Browser) -> Result<(), String> {
        self.register(browser)
            .map_err(|err| format!("Rustium Downloader couldn't save the browser settings ({err})"))?;
        self.check(browser).map_err(|why| format!("{} still can't reach the app: {why}", browser.name()))?;
        crate::host::self_test(self, browser)
    }

    /// The browsers on this computer (and any the extension has talked from),
    /// with their connection.
    pub fn status_all(&self) -> Vec<BrowserStatus> {
        Browser::ALL
            .into_iter()
            .map(|b| self.status(b))
            .filter(|s| s.installed || s.last_seen.is_some())
            .collect()
    }

    pub fn status(&self, browser: Browser) -> BrowserStatus {
        let seen = self.seen(browser);
        BrowserStatus {
            browser,
            installed: browser.installed(),
            setup: self.check(browser),
            last_seen: seen.as_ref().map(|s| UNIX_EPOCH + Duration::from_secs(s.last_seen)),
            extension_version: seen.map(|s| s.extension_version).filter(|v| !v.is_empty()),
        }
    }

    /// Sets up every installed browser that isn't set up for this copy.
    /// Returns the browsers that changed.
    pub fn ensure_installed(&self) -> Vec<(Browser, io::Result<()>)> {
        Browser::ALL
            .into_iter()
            .filter(|b| b.installed() && self.check(*b).is_err())
            .map(|b| (b, self.register(b)))
            .collect()
    }

    /// Sets up every supported browser, installed or not (installer step).
    pub fn register_all(&self) -> io::Result<()> {
        Browser::ALL.into_iter().try_for_each(|b| self.register(b))
    }

    pub fn unregister_all(&self) -> io::Result<()> {
        Browser::ALL.into_iter().try_for_each(|b| self.unregister(b))
    }

    fn seen_path(&self, browser: Browser) -> PathBuf {
        self.data_dir.join("browsers").join(format!("{}.json", browser.id()))
    }

    fn seen(&self, browser: Browser) -> Option<Seen> {
        let text = std::fs::read_to_string(self.seen_path(browser)).ok()?;
        serde_json::from_str(&text).ok()
    }

    /// Notes that the extension in `browser` just talked to the helper.
    pub fn record_seen(&self, browser: Browser, extension_version: &str) -> io::Result<()> {
        let path = self.seen_path(browser);
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir)?;
        }
        let now = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
        let text = serde_json::to_string(&Seen { last_seen: now, extension_version: extension_version.to_string() })?;
        // Write then rename, so two helpers at once never leave half a file.
        let tmp = path.with_extension(format!("{}.tmp", std::process::id()));
        std::fs::write(&tmp, text)?;
        std::fs::rename(&tmp, &path)
    }
}

/// Compares paths the way the file system does (Windows ignores case).
fn same_file(a: &Path, b: &Path) -> bool {
    let same = if cfg!(windows) { a.to_string_lossy().eq_ignore_ascii_case(&b.to_string_lossy()) } else { a == b };
    same && a.exists()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_setup(name: &str) -> Setup {
        let dir = std::env::temp_dir().join(format!("rustium-browsers-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        Setup::new(std::env::current_exe().unwrap(), dir)
    }

    #[test]
    fn manifests_name_the_app_and_the_extension() {
        let setup = temp_setup("manifest");
        let chrome: serde_json::Value = serde_json::from_str(&setup.manifest_text(Browser::Chrome)).unwrap();
        assert_eq!(chrome["name"], HOST_NAME);
        assert_eq!(chrome["allowed_origins"][0], format!("chrome-extension://{}/", CHROMIUM_IDS[0]));
        let firefox: serde_json::Value = serde_json::from_str(&setup.manifest_text(Browser::Firefox)).unwrap();
        assert_eq!(firefox["allowed_extensions"][0], FIREFOX_ID);
        assert!(firefox.get("allowed_origins").is_none());
    }

    #[test]
    fn a_manifest_for_another_copy_needs_repair() {
        let setup = temp_setup("moved");
        let path = setup.data_dir.join("m.json");
        std::fs::create_dir_all(&setup.data_dir).unwrap();
        let other = Setup::new(setup.data_dir.join("old").join("rustium-downloader.exe"), setup.data_dir.clone());
        std::fs::write(&path, other.manifest_text(Browser::Chrome)).unwrap();
        let err = setup.check_manifest(Browser::Chrome, &path).unwrap_err();
        assert!(err.contains("moved"), "{err}");
        std::fs::write(&path, setup.manifest_text(Browser::Chrome)).unwrap();
        assert_eq!(setup.check_manifest(Browser::Chrome, &path), Ok(()));
        std::fs::write(&path, "{").unwrap();
        assert!(setup.check_manifest(Browser::Chrome, &path).unwrap_err().contains("damaged"));
        let _ = std::fs::remove_dir_all(&setup.data_dir);
    }

    #[test]
    fn seen_records_drive_the_state() {
        let setup = temp_setup("seen");
        let ok = |seen: Option<SystemTime>| BrowserStatus {
            browser: Browser::Edge,
            installed: true,
            setup: Ok(()),
            last_seen: seen,
            extension_version: Some("0.1.0".into()),
        };
        assert_eq!(ok(None).state(), State::AddExtension);
        assert_eq!(ok(Some(SystemTime::now())).state(), State::Connected);
        assert_eq!(ok(Some(SystemTime::now() - STALE * 2)).state(), State::AddExtension);
        let broken = BrowserStatus { setup: Err("it isn't set up yet".into()), ..ok(Some(SystemTime::now())) };
        assert_eq!(broken.state(), State::NeedsRepair);
        assert!(broken.detail().contains("Microsoft Edge can't reach"));
        setup.record_seen(Browser::Edge, "0.1.0").unwrap();
        assert_eq!(setup.seen(Browser::Edge).unwrap().extension_version, "0.1.0");
        let _ = std::fs::remove_dir_all(&setup.data_dir);
    }

    #[test]
    fn helper_names_map_to_browsers() {
        assert_eq!(Browser::from_exe("MSEDGE.EXE"), Some(Browser::Edge));
        assert_eq!(Browser::from_exe("brave.exe"), Some(Browser::Brave));
        assert_eq!(Browser::from_exe("explorer.exe"), None);
        assert_eq!(Browser::from_id("firefox"), Some(Browser::Firefox));
    }
}
