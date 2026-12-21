//! Settings the app can change while the engine runs: where finished files go
//! (one folder for everything, or one per kind of file), how many downloads run
//! at once, how many connections each network opens and how often a failing
//! connection is retried. `EngineConfig` gives the values at start.

use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::atomic::{AtomicU16, AtomicU32, AtomicUsize, Ordering};

use crate::config::{EngineConfig, MAX_TOTAL_CONNECTIONS};
use crate::lock;
use crate::types::FileKind;

/// Failed tries in a row after which one connection gives up (the download
/// carries on over its other connections). One value for the whole process.
static RETRIES: AtomicU32 = AtomicU32::new(DEFAULT_RETRIES);

/// How often a connection retries when nothing else was chosen.
pub const DEFAULT_RETRIES: u32 = 8;

/// The retry count, at least 1.
pub(crate) fn retries() -> u32 {
    RETRIES.load(Ordering::Relaxed).max(1)
}

pub(crate) fn set_retries(n: u32) {
    RETRIES.store(n.clamp(1, 50), Ordering::Relaxed);
}

/// Where finished files are saved: one folder, and optionally a folder of
/// its own for some kinds of file (videos, music, documents...).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Folders {
    pub default: PathBuf,
    pub by_kind: Vec<(FileKind, PathBuf)>,
}

impl Folders {
    /// The folder a file of this kind goes to.
    pub fn for_kind(&self, kind: FileKind) -> &Path {
        self.by_kind
            .iter()
            .find(|(k, p)| *k == kind && !p.as_os_str().is_empty())
            .map(|(_, p)| p.as_path())
            .unwrap_or(&self.default)
    }
}

pub(crate) struct Live {
    /// Port for incoming torrent peers; 0: none (the default).
    pub(crate) torrent_port: AtomicU16,
    max_active: AtomicUsize,
    connections: AtomicUsize,
    folders: Mutex<Folders>,
}

impl Live {
    pub(crate) fn new(config: &EngineConfig) -> Self {
        Live {
            torrent_port: AtomicU16::new(0),
            max_active: AtomicUsize::new(config.max_active.max(1)),
            connections: AtomicUsize::new(config.connections_per_network.clamp(1, MAX_TOTAL_CONNECTIONS)),
            folders: Mutex::new(Folders { default: config.download_dir.clone(), by_kind: Vec::new() }),
        }
    }

    pub(crate) fn max_active(&self) -> usize {
        self.max_active.load(Ordering::Relaxed)
    }

    pub(crate) fn set_max_active(&self, n: usize) {
        self.max_active.store(n.max(1), Ordering::Relaxed);
    }

    pub(crate) fn connections(&self) -> usize {
        self.connections.load(Ordering::Relaxed)
    }

    pub(crate) fn set_connections(&self, n: usize) {
        self.connections.store(n.clamp(1, MAX_TOTAL_CONNECTIONS), Ordering::Relaxed);
    }

    pub(crate) fn folders(&self) -> Folders {
        lock(&self.folders).clone()
    }

    pub(crate) fn set_folders(&self, folders: Folders) {
        *lock(&self.folders) = folders;
    }

    /// The folder a file with this name goes to, without touching the disk (for a first
    /// guess on the caller's thread; `folder_for` makes it when the download starts).
    pub(crate) fn folder_guess(&self, file_name: &str) -> PathBuf {
        lock(&self.folders).for_kind(crate::download::naming::file_kind(file_name)).to_path_buf()
    }

    /// The folder for a file with this name, created if it is missing (a
    /// folder that cannot be made falls back to the main one). Touches the disk: never call
    /// it on the app's window thread or while holding the download list.
    pub(crate) fn folder_for(&self, file_name: &str) -> PathBuf {
        let folders = lock(&self.folders);
        let dir = folders.for_kind(crate::download::naming::file_kind(file_name)).to_path_buf();
        if dir != folders.default && std::fs::create_dir_all(&dir).is_err() {
            return folders.default.clone();
        }
        dir
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kinds_without_a_folder_use_the_main_one() {
        let folders = Folders {
            default: PathBuf::from("D:/dl"),
            by_kind: vec![(FileKind::Video, PathBuf::from("D:/videos")), (FileKind::Music, PathBuf::new())],
        };
        assert_eq!(folders.for_kind(FileKind::Video), Path::new("D:/videos"));
        assert_eq!(folders.for_kind(FileKind::Music), Path::new("D:/dl"), "an empty folder means the main one");
        assert_eq!(folders.for_kind(FileKind::Archive), Path::new("D:/dl"));
    }

    #[test]
    fn values_stay_in_range() {
        let live = Live::new(&EngineConfig::default());
        live.set_max_active(0);
        assert_eq!(live.max_active(), 1);
        live.set_connections(99);
        assert_eq!(live.connections(), MAX_TOTAL_CONNECTIONS);
    }
}
