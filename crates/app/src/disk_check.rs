//! File checks for code that draws the window, answered from memory and refreshed on a
//! thread of their own, so drawing never waits on a slow, sleeping or network drive. A path
//! seen for the first time counts as there until the check says otherwise (a moment later).

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{channel, Sender};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

/// How long an answer is used before the file is looked at again.
const FRESH: Duration = Duration::from_secs(5);
/// Paths remembered; past this the oldest answers are forgotten.
const KEEP: usize = 4096;

struct Known {
    there: bool,
    /// When the disk last answered (None: not yet).
    at: Option<Instant>,
    /// A check is queued.
    asked: bool,
}

static KNOWN: Mutex<Option<HashMap<PathBuf, Known>>> = Mutex::new(None);

fn checker() -> &'static Mutex<Sender<PathBuf>> {
    static TX: OnceLock<Mutex<Sender<PathBuf>>> = OnceLock::new();
    TX.get_or_init(|| {
        let (tx, rx) = channel::<PathBuf>();
        let _ = std::thread::Builder::new().name("rustium-disk-check".into()).spawn(move || {
            while let Ok(path) = rx.recv() {
                let there = path.exists();
                let mut known = KNOWN.lock().unwrap_or_else(|e| e.into_inner());
                let map = known.get_or_insert_with(HashMap::new);
                map.insert(path, Known { there, at: Some(Instant::now()), asked: false });
            }
        });
        Mutex::new(tx)
    })
}

/// Whether `path` exists, as last checked.
pub fn exists(path: &Path) -> bool {
    let mut known = KNOWN.lock().unwrap_or_else(|e| e.into_inner());
    let map = known.get_or_insert_with(HashMap::new);
    if map.len() > KEEP {
        map.clear();
    }
    let entry = map.entry(path.to_path_buf()).or_insert(Known { there: true, at: None, asked: false });
    if !entry.asked && entry.at.is_none_or(|at| at.elapsed() >= FRESH) {
        entry.asked = true;
        let _ = checker().lock().unwrap_or_else(|e| e.into_inner()).send(path.to_path_buf());
    }
    entry.there
}
