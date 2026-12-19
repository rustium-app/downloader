//! What Settings saves: `settings.json` in the app's data folder, read once
//! at start and written on every change. Unknown or missing fields take their
//! defaults, so older and newer files both load.

use std::path::{Path, PathBuf};

use gpui_kit::*;
use serde::{Deserialize, Serialize};
use rustium_engine::{Engine, EngineConfig, FileKind, Folders};

pub const FILE_NAME: &str = "settings.json";

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Prefs {
    pub general: General,
    pub downloads: Downloads,
    pub networks: Networks,
    pub video: Video,
    pub torrents: Torrents,
    pub sharing: Sharing,
    pub updates: Updates,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct General {
    pub start_with_computer: bool,
    pub close_to_tray: bool,
    pub notifications: bool,
    /// "system", or a code from `language::available()`; applied at start and on change.
    pub language: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Downloads {
    /// None: the system's Downloads folder.
    pub folder: Option<PathBuf>,
    /// A folder of their own for these kinds; None: the main folder.
    pub videos: Option<PathBuf>,
    pub music: Option<PathBuf>,
    pub documents: Option<PathBuf>,
    pub programs: Option<PathBuf>,
    pub archives: Option<PathBuf>,
    pub max_active: usize,
    pub connections: usize,
    pub retries: u32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Networks {
    /// Split web downloads across every network that is on.
    pub combine: bool,
    /// With `combine` off: the one network to use (its id).
    pub only: Option<String>,
}

/// Downloads from video sites. Saved in every edition; shown and used only
/// with the `video-sites` feature.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Video {
    /// None: the Videos folder of Downloads, else the main folder.
    pub folder: Option<PathBuf>,
    pub quality: Quality,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum Quality {
    #[default]
    Best,
    P1080,
    P720,
    P480,
    AudioOnly,
}

// Only the Video sites page lists the qualities; store editions build without it.
#[cfg_attr(not(feature = "video-sites"), allow(dead_code))]
impl Quality {
    pub const ALL: [Quality; 5] = [Quality::Best, Quality::P1080, Quality::P720, Quality::P480, Quality::AudioOnly];

    pub fn label(self) -> String {
        match self {
            Quality::Best => t!("prefs-quality-best"),
            Quality::P1080 => "1080p".into(),
            Quality::P720 => "720p".into(),
            Quality::P480 => "480p".into(),
            Quality::AudioOnly => t!("prefs-quality-audio-only"),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Torrents {
    /// Let other peers connect in, on `port`.
    pub incoming: bool,
    pub port: u16,
    pub dht: bool,
    /// Keep sharing a finished torrent until this upload ratio (0: stop at once).
    pub seed_ratio: f32,
    /// ...or for this many minutes (0: no time limit).
    pub seed_minutes: u32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Sharing {
    /// The name TVs and phones see; empty: "Rustium on <this computer>".
    pub name: String,
    pub port: u16,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Updates {
    pub automatic: bool,
    /// Unix seconds of the last check (0: never).
    pub last_check: u64,
}

impl Default for General {
    fn default() -> Self {
        General { start_with_computer: false, close_to_tray: false, notifications: true, language: "system".into() }
    }
}

impl Default for Downloads {
    fn default() -> Self {
        let engine = EngineConfig::default();
        Downloads {
            folder: None,
            videos: None,
            music: None,
            documents: None,
            programs: None,
            archives: None,
            max_active: engine.max_active,
            connections: engine.connections_per_network,
            retries: rustium_engine::DEFAULT_RETRIES,
        }
    }
}

impl Default for Networks {
    fn default() -> Self {
        Networks { combine: true, only: None }
    }
}

impl Default for Video {
    fn default() -> Self {
        Video { folder: None, quality: Quality::Best }
    }
}

impl Default for Torrents {
    fn default() -> Self {
        Torrents { incoming: false, port: 6881, dht: true, seed_ratio: 0.0, seed_minutes: 0 }
    }
}

impl Default for Sharing {
    fn default() -> Self {
        Sharing { name: String::new(), port: 8200 }
    }
}

impl Default for Updates {
    fn default() -> Self {
        Updates { automatic: true, last_check: 0 }
    }
}

/// The kinds that can have a folder of their own, in the order Settings lists them.
pub const KIND_FOLDERS: [FileKind; 5] =
    [FileKind::Video, FileKind::Music, FileKind::Document, FileKind::Program, FileKind::Archive];

impl Downloads {
    pub fn kind_folder(&self, kind: FileKind) -> Option<&PathBuf> {
        match kind {
            FileKind::Video => self.videos.as_ref(),
            FileKind::Music => self.music.as_ref(),
            FileKind::Document => self.documents.as_ref(),
            FileKind::Program => self.programs.as_ref(),
            FileKind::Archive => self.archives.as_ref(),
            _ => None,
        }
    }

    pub fn set_kind_folder(&mut self, kind: FileKind, folder: Option<PathBuf>) {
        let slot = match kind {
            FileKind::Video => &mut self.videos,
            FileKind::Music => &mut self.music,
            FileKind::Document => &mut self.documents,
            FileKind::Program => &mut self.programs,
            FileKind::Archive => &mut self.archives,
            _ => return,
        };
        *slot = folder;
    }

    /// The main folder: the chosen one, else the system's Downloads folder.
    pub fn main_folder(&self) -> PathBuf {
        self.folder.clone().unwrap_or_else(|| EngineConfig::default().download_dir)
    }

    pub fn engine_folders(&self) -> Folders {
        Folders {
            default: self.main_folder(),
            by_kind: KIND_FOLDERS.iter().filter_map(|k| self.kind_folder(*k).map(|p| (*k, p.clone()))).collect(),
        }
    }
}

impl Prefs {
    /// Reads the saved settings; a missing or damaged file gives the defaults
    /// (a damaged one is kept beside it as settings.json.bad).
    pub fn load(data_dir: &Path) -> Prefs {
        let path = data_dir.join(FILE_NAME);
        let Ok(bytes) = std::fs::read(&path) else { return Prefs::default() };
        match serde_json::from_slice::<Prefs>(&bytes) {
            Ok(prefs) => prefs.normalized(),
            Err(err) => {
                eprintln!("rustium-downloader: {} could not be read ({err}); using the defaults", path.display());
                let _ = std::fs::rename(&path, path.with_extension("json.bad"));
                Prefs::default()
            }
        }
    }

    /// Writes the settings next to the download list (through a temporary
    /// file, so a crash never leaves half a file).
    pub fn save(&self, data_dir: &Path) -> std::io::Result<()> {
        let path = data_dir.join(FILE_NAME);
        let tmp = path.with_extension("json.tmp");
        let bytes = serde_json::to_vec_pretty(self).map_err(std::io::Error::other)?;
        std::fs::create_dir_all(data_dir)?;
        std::fs::write(&tmp, bytes)?;
        std::fs::rename(&tmp, &path)
    }

    /// Keeps numbers within what the engine accepts.
    pub fn normalized(mut self) -> Prefs {
        let d = &mut self.downloads;
        d.max_active = d.max_active.clamp(1, 10);
        d.connections = d.connections.clamp(1, 16);
        d.retries = d.retries.clamp(1, 20);
        if self.torrents.port < 1024 {
            self.torrents.port = Torrents::default().port;
        }
        if self.sharing.port < 1024 {
            self.sharing.port = Sharing::default().port;
        }
        self
    }

    /// The start values for the engine. A test run's own folder
    /// (RUSTIUM_DOWNLOAD_DIR) wins over the saved one.
    pub fn fill_config(&self, config: &mut EngineConfig) {
        if std::env::var_os("RUSTIUM_DOWNLOAD_DIR").is_none() {
            config.download_dir = self.downloads.main_folder();
        }
        config.max_active = self.downloads.max_active;
        config.connections_per_network = self.downloads.connections;
    }

    /// Hands the settings the engine uses to a running engine.
    pub fn apply(&self, engine: &Engine) {
        let mut folders = self.downloads.engine_folders();
        if let Some(dir) = std::env::var_os("RUSTIUM_DOWNLOAD_DIR") {
            folders.default = dir.into();
        }
        engine.set_folders(folders);
        engine.set_max_active(self.downloads.max_active);
        engine.set_connections_per_network(self.downloads.connections);
        engine.set_retries(self.downloads.retries);
    }
}

/// The settings while the app runs, shared by every window.
pub struct Store {
    pub prefs: Prefs,
    pub data_dir: PathBuf,
    pub engine: Engine,
}

impl Global for Store {}

/// Loads the settings, hands them to the engine and makes them available to
/// every window. Torrent network settings only apply before the first
/// torrent starts, so they are set here, once.
pub fn init(prefs: Prefs, data_dir: PathBuf, engine: Engine, cx: &mut App) {
    prefs.apply(&engine);
    let t = &prefs.torrents;
    engine.set_torrent_network(if t.incoming { t.port } else { 0 }, t.dht);
    remember_sharing(&prefs);
    cx.set_global(Store { prefs, data_dir, engine });
}

/// The home-sharing name and port, for the code that starts sharing (it
/// runs without the app context at hand).
static SHARING: std::sync::Mutex<Option<Sharing>> = std::sync::Mutex::new(None);

/// Puts the saved sharing name and port into a sharing server's settings.
pub fn fill_cast(config: &mut rustium_cast::CastConfig) {
    let Some(s) = SHARING.lock().ok().and_then(|s| s.clone()) else { return };
    if !s.name.trim().is_empty() {
        config.server_name = s.name.trim().to_string();
    }
    // A test run on this PC only keeps its own any-free port.
    if config.port != 0 {
        config.port = s.port;
    }
}

fn remember_sharing(prefs: &Prefs) {
    if let Ok(mut s) = SHARING.lock() {
        *s = Some(prefs.sharing.clone());
    }
}

pub fn get(cx: &App) -> &Prefs {
    &cx.global::<Store>().prefs
}

/// Changes the settings, saves them, applies them and redraws every window.
pub fn update(cx: &mut App, change: impl FnOnce(&mut Prefs)) {
    let store = cx.global_mut::<Store>();
    let before = store.prefs.clone();
    change(&mut store.prefs);
    store.prefs = store.prefs.clone().normalized();
    if store.prefs == before {
        return;
    }
    save_in_background(store.prefs.clone(), store.data_dir.clone());
    store.prefs.apply(&store.engine);
    remember_sharing(&store.prefs);
    let general_changed = store.prefs.general.start_with_computer != before.general.start_with_computer;
    if general_changed {
        // A registry write (Windows) or a login item (Mac): off the window's thread too.
        let on = store.prefs.general.start_with_computer;
        std::thread::spawn(move || super::system::set_start_with_computer(on));
    }
    // A new language shows at once: every window draws its words again.
    super::language::apply(&store.prefs.general.language);
    cx.refresh_windows();
}

/// Settings waiting to be written, and whether a write is under way.
static PENDING: std::sync::Mutex<(Option<(Prefs, PathBuf)>, bool)> = std::sync::Mutex::new((None, false));
static SAVED: std::sync::Condvar = std::sync::Condvar::new();

/// Writes the settings on a thread of its own, so a slow or busy drive (a portable copy on
/// a USB stick) never holds up the window. Changes in quick succession (typing a name) end
/// in one write of the newest.
fn save_in_background(prefs: Prefs, dir: PathBuf) {
    let mut p = PENDING.lock().unwrap_or_else(|e| e.into_inner());
    p.0 = Some((prefs, dir));
    if p.1 {
        return;
    }
    p.1 = true;
    drop(p);
    std::thread::spawn(|| loop {
        let job = {
            let mut p = PENDING.lock().unwrap_or_else(|e| e.into_inner());
            match p.0.take() {
                Some(job) => job,
                None => {
                    p.1 = false;
                    SAVED.notify_all();
                    return;
                }
            }
        };
        if let Err(err) = job.0.save(&job.1) {
            eprintln!("rustium-downloader: settings could not be saved: {err}");
            rustium_engine::log::line(&format!("settings could not be saved: {err}"));
        }
    });
}

/// Waits (up to 2 s) for settings still being written, before the app quits.
pub fn flush_saves() {
    let p = PENDING.lock().unwrap_or_else(|e| e.into_inner());
    let _ = SAVED.wait_timeout_while(p, std::time::Duration::from_secs(2), |p| p.1 || p.0.is_some());
}

#[cfg(test)]
mod tests {
    // Named imports: a glob would bring in gpui's own `test` macro.
    use super::{Downloads, Prefs, Quality};
    use std::path::{Path, PathBuf};
    use rustium_engine::FileKind;

    #[test]
    fn saves_and_loads_the_same() {
        let dir = std::env::temp_dir().join(format!("rustium-prefs-{}", std::process::id()));
        let mut prefs = Prefs::default();
        prefs.downloads.max_active = 5;
        prefs.downloads.videos = Some(PathBuf::from("D:/Videos"));
        prefs.video.quality = Quality::P720;
        prefs.general.close_to_tray = true;
        prefs.save(&dir).unwrap();
        assert_eq!(Prefs::load(&dir), prefs);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn missing_fields_take_defaults() {
        let prefs: Prefs = serde_json::from_str(r#"{"downloads":{"max_active":2}}"#).unwrap();
        assert_eq!(prefs.downloads.max_active, 2);
        assert_eq!(prefs.downloads.retries, rustium_engine::DEFAULT_RETRIES);
        assert!(prefs.networks.combine);
        assert_eq!(prefs.sharing.port, 8200);
    }

    #[test]
    fn numbers_stay_in_range() {
        let mut prefs = Prefs::default();
        prefs.downloads.max_active = 0;
        prefs.downloads.connections = 99;
        prefs.torrents.port = 80;
        let prefs = prefs.normalized();
        assert_eq!(prefs.downloads.max_active, 1);
        assert_eq!(prefs.downloads.connections, 16);
        assert_eq!(prefs.torrents.port, 6881);
    }

    #[test]
    fn kind_folders_reach_the_engine() {
        let mut d = Downloads { folder: Some(PathBuf::from("D:/dl")), ..Default::default() };
        d.set_kind_folder(FileKind::Music, Some(PathBuf::from("D:/music")));
        let f = d.engine_folders();
        assert_eq!(f.default, PathBuf::from("D:/dl"));
        assert_eq!(f.for_kind(FileKind::Music), Path::new("D:/music"));
        assert_eq!(f.for_kind(FileKind::Video), Path::new("D:/dl"));
    }
}
