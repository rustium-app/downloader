//! `downloads.json`: the download list, written atomically, read back at startup.

use crate::download::naming;
use crate::download::ranges::RangeSet;
use crate::download::sidecar;
use crate::state::{Entry, List};
use crate::torrent;
use crate::limit::Tuning;
use crate::types::{DownloadId, DownloadState, NetworkId, NetworkShare, Source, SpeedLimits};
use serde::{Deserialize, Serialize};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::time::Duration;

pub(crate) const FILE_NAME: &str = "downloads.json";
const VERSION: u32 = 1;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum StoredState {
    Queued,
    Connecting,
    Downloading,
    Paused,
    Completed,
    Failed,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum StoredSource {
    #[default]
    Http,
    Torrent,
    #[cfg(feature = "video-sites")]
    Video,
    /// A kind this build doesn't have (a video download in a store edition, say): the entry
    /// is left out instead of the whole list being thrown away.
    #[serde(other)]
    Unknown,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub(crate) struct StoredDownload {
    pub id: u64,
    pub url: String,
    #[serde(default)]
    pub final_url: Option<String>,
    pub file_name: String,
    pub path: PathBuf,
    #[serde(default)]
    pub name_decided: bool,
    #[serde(default)]
    pub total: Option<u64>,
    #[serde(default)]
    pub downloaded: u64,
    #[serde(default)]
    pub resumable: bool,
    pub state: StoredState,
    #[serde(default)]
    pub error: Option<String>,
    #[serde(default)]
    pub added_at: u64,
    #[serde(default)]
    pub etag: Option<String>,
    #[serde(default)]
    pub last_modified: Option<String>,
    /// Bytes each network carried, by network id.
    #[serde(default)]
    pub shares: Vec<(String, u64)>,
    #[serde(default)]
    pub source: StoredSource,
    /// Torrents: v1 info hash, hex.
    #[serde(default)]
    pub info_hash: Option<String>,
    /// Torrents: saved metainfo under data_dir.
    #[serde(default)]
    pub metainfo: Option<PathBuf>,
    /// This download's own limits, bytes per second (0: none).
    #[serde(default)]
    pub down_limit: u64,
    #[serde(default)]
    pub up_limit: u64,
    /// Connections chosen for this web download (0: the default).
    #[serde(default)]
    pub connections: u8,
    /// Torrents: peers that were connected recently, tried first on the next start.
    #[serde(default)]
    pub peers: Vec<String>,
    /// Video downloads: options, title and file name.
    #[cfg(feature = "video-sites")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub video: Option<crate::video::entries::StoredVideo>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub(crate) struct StoreFile {
    pub version: u32,
    pub next_id: u64,
    #[serde(default)]
    pub disabled_networks: Vec<String>,
    /// Overall speed limits, bytes per second (0: none).
    #[serde(default)]
    pub down_limit: u64,
    #[serde(default)]
    pub up_limit: u64,
    #[serde(default)]
    pub downloads: Vec<StoredDownload>,
    /// Video downloads: the browser whose sign-in yt-dlp may use (None: off).
    #[cfg(feature = "video-sites")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub video_cookies: Option<String>,
}

/// Writes `bytes` to `path` via a temporary file and a rename, so a crash never leaves a
/// half-written file behind.
pub(crate) fn write_atomic(path: &Path, bytes: &[u8]) -> io::Result<()> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let mut tmp = path.as_os_str().to_owned();
    tmp.push(".tmp");
    let tmp = PathBuf::from(tmp);
    {
        let mut f = std::fs::File::create(&tmp)?;
        f.write_all(bytes)?;
        f.sync_all()?;
    }
    let mut last = None;
    // Another process (an antivirus, a backup tool) may hold the target open for a moment.
    for attempt in 0..5u64 {
        match std::fs::rename(&tmp, path) {
            Ok(()) => return Ok(()),
            Err(e) => {
                last = Some(e);
                std::thread::sleep(Duration::from_millis(50 * (attempt + 1)));
            }
        }
    }
    let _ = std::fs::remove_file(&tmp);
    Err(last.unwrap_or_else(|| io::Error::other("rename failed")))
}

/// Reads the list. A missing file is an empty list; a corrupt one is moved aside so the app
/// still starts.
pub(crate) fn load(path: &Path) -> StoreFile {
    let empty = StoreFile {
        version: VERSION,
        next_id: 1,
        disabled_networks: Vec::new(),
        down_limit: 0,
        up_limit: 0,
        downloads: Vec::new(),
        #[cfg(feature = "video-sites")]
        video_cookies: None,
    };
    let Ok(bytes) = std::fs::read(path) else { return empty };
    match serde_json::from_slice::<StoreFile>(&bytes) {
        Ok(file) => file,
        Err(_) => {
            let mut aside = path.as_os_str().to_owned();
            aside.push(".corrupt");
            let _ = std::fs::rename(path, PathBuf::from(aside));
            empty
        }
    }
}

pub(crate) fn to_stored(e: &Entry) -> StoredDownload {
    let (state, error) = match &e.state {
        DownloadState::Queued => (StoredState::Queued, None),
        DownloadState::Connecting => (StoredState::Connecting, None),
        DownloadState::Downloading => (StoredState::Downloading, None),
        DownloadState::Paused => (StoredState::Paused, None),
        DownloadState::Completed => (StoredState::Completed, None),
        DownloadState::Failed(m) => (StoredState::Failed, Some(m.clone())),
    };
    StoredDownload {
        id: e.id.0,
        url: e.url.clone(),
        final_url: e.final_url.clone(),
        file_name: e.file_name.clone(),
        path: e.path.clone(),
        name_decided: e.name_decided,
        total: e.total,
        downloaded: e.current_downloaded(),
        resumable: e.resumable,
        state,
        error,
        added_at: e.added_at,
        etag: e.etag.clone(),
        last_modified: e.last_modified.clone(),
        shares: e.shares.iter().map(|s| (s.network.0.clone(), s.bytes)).collect(),
        source: match e.source {
            Source::Http => StoredSource::Http,
            Source::Torrent => StoredSource::Torrent,
            #[cfg(feature = "video-sites")]
            Source::Video => StoredSource::Video,
        },
        info_hash: e.info_hash.clone(),
        metainfo: e.metainfo.clone(),
        down_limit: e.tuning.down.get(),
        up_limit: e.tuning.up(),
        connections: e.tuning.connections().unwrap_or(0),
        peers: e.current_peers().iter().map(|p| p.to_string()).collect(),
        #[cfg(feature = "video-sites")]
        video: e.video.as_ref().map(crate::video::entries::to_stored),
    }
}

/// Rebuilds the list at startup. Unfinished downloads come back Paused, their progress read
/// from their sidecar files.
pub(crate) fn restore(file: &StoreFile) -> List {
    let mut entries = Vec::new();
    for d in &file.downloads {
        if d.source == StoredSource::Unknown {
            continue;
        }
        let mut e = Entry::new(DownloadId(d.id), d.url.clone(), d.file_name.clone(), d.path.clone());
        e.final_url = d.final_url.clone();
        e.name_decided = d.name_decided;
        e.total = d.total;
        e.resumable = d.resumable;
        e.added_at = d.added_at;
        e.tuning = std::sync::Arc::new(Tuning::new(d.down_limit, d.up_limit, d.connections));
        e.peers = d.peers.iter().filter_map(|p| p.parse().ok()).collect();
        e.etag = d.etag.clone();
        e.last_modified = d.last_modified.clone();
        e.shares = d
            .shares
            .iter()
            .map(|(id, bytes)| NetworkShare { network: NetworkId(id.clone()), bytes: *bytes, speed_bps: 0 })
            .collect();
        e.state = match d.state {
            StoredState::Completed => DownloadState::Completed,
            StoredState::Failed => {
                DownloadState::Failed(d.error.clone().unwrap_or_else(|| "Download failed".into()))
            }
            _ => DownloadState::Paused,
        };
        if d.source == StoredSource::Torrent {
            e.source = Source::Torrent;
            e.info_hash = d.info_hash.clone();
            e.metainfo = d.metainfo.clone();
            // Kind follows the largest file, which only the metainfo knows.
            let meta = d.metainfo.as_ref().and_then(|p| std::fs::read(p).ok());
            if let Some(meta) = meta.and_then(|b| torrent::parse_torrent(&b).ok()) {
                e.kind = crate::download::naming::file_kind(&meta.largest);
            }
        }
        #[cfg(feature = "video-sites")]
        if d.source == StoredSource::Video {
            let Some(v) = &d.video else { continue };
            e.source = Source::Video;
            e.video = Some(crate::video::entries::from_stored(v));
        }
        e.downloaded = match e.state {
            DownloadState::Completed => d.downloaded,
            // librqbit re-checks a torrent's data when it resumes; until then, the last count.
            _ if e.source != Source::Http => d.downloaded,
            _ if !e.resumable => 0,
            _ => sidecar::load(&naming::sidecar_path(&d.path))
                .map(|s| RangeSet::from_ranges(&s.done, s.total).len())
                .unwrap_or(0),
        };
        entries.push(e);
    }
    entries.sort_by_key(|e| e.id);
    let max_id = entries.iter().map(|e| e.id.0).max().unwrap_or(0);
    List { next_id: file.next_id.max(max_id + 1), entries }
}

pub(crate) fn to_file(list: &List, disabled_networks: Vec<String>, limits: SpeedLimits) -> StoreFile {
    StoreFile {
        version: VERSION,
        next_id: list.next_id,
        disabled_networks,
        down_limit: limits.down_bps,
        up_limit: limits.up_bps,
        downloads: list.entries.iter().map(to_stored).collect(),
        #[cfg(feature = "video-sites")]
        video_cookies: None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sources_this_build_lacks_are_left_out_not_fatal() {
        let json = r#"{"version":1,"next_id":9,"downloads":[
            {"id":1,"url":"https://e.com/a.zip","file_name":"a.zip","path":"a.zip","state":"paused","source":"http"},
            {"id":2,"url":"https://e.com/v","file_name":"v.mp4","path":"v.mp4","state":"paused","source":"from_the_future"}
        ]}"#;
        let file: StoreFile = serde_json::from_str(json).expect("the list still loads");
        assert_eq!(file.downloads[1].source, StoredSource::Unknown);
        let list = restore(&file);
        assert_eq!(list.entries.len(), 1);
        assert_eq!(list.next_id, 9);
    }
}
