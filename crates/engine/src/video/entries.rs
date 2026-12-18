//! Video entries in the download list: adding them, what they show, saving them and the
//! files they leave.

use super::progress::Tally;
use super::{Subtitles, VideoOptions, VideoQuality, VideoRequest};
use crate::download::naming;
use crate::limit::Tuning;
use crate::lock;
use crate::state::{Entry, Shared};
use crate::types::{DownloadId, DownloadState, FileKind, NetworkId, NetworkShare, Source};
use anyhow::{bail, Context};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use url::Url;

/// Longest file name stem made from a video's title.
const MAX_STEM: usize = 150;

/// What a video entry knows beyond any other download.
#[derive(Debug, Clone)]
pub(crate) struct VideoEntry {
    pub options: VideoOptions,
    pub title: String,
    /// Where the finished file goes.
    pub folder: PathBuf,
    /// The file name without its ending, chosen when it was added.
    pub stem: String,
    /// The site's picture of it, saved under data_dir.
    pub preview: Option<PathBuf>,
    /// The network the last run used.
    pub network: Option<NetworkId>,
    /// Live numbers while it runs.
    pub live: Option<Arc<Mutex<VideoLive>>>,
}

/// What a running video download shows.
#[derive(Debug, Clone, Default)]
pub(crate) struct VideoLive {
    pub tally: Tally,
    pub speed: u64,
    /// Joining picture and sound, converting or embedding subtitles.
    pub finishing: bool,
    pub network: Option<NetworkId>,
    /// The finished file's size.
    pub final_size: Option<u64>,
}

/// Partial files of one video while it downloads, inside its download folder (so the
/// finished file is moved, not copied, into place).
pub(crate) fn work_dir(folder: &Path, id: DownloadId) -> PathBuf {
    folder.join(format!(".rustium-video-{}", id.0))
}

/// A file name stem from the title that no file in `folder` and no other download uses.
fn unique_stem(folder: &Path, title: &str, taken: &HashSet<String>) -> String {
    let clean = naming::sanitize(title);
    let clean = if clean == naming::FALLBACK_NAME { "Video".to_string() } else { clean };
    let base: String = clean.chars().take(MAX_STEM).collect::<String>().trim_end_matches(['.', ' ']).to_string();
    let base = if base.is_empty() { "Video".to_string() } else { base };
    let on_disk: HashSet<String> = std::fs::read_dir(folder)
        .map(|entries| {
            entries
                .flatten()
                .filter_map(|e| Path::new(&e.file_name()).file_stem().map(|s| s.to_string_lossy().to_lowercase()))
                .collect()
        })
        .unwrap_or_default();
    for n in 0..10_000u32 {
        let candidate = if n == 0 { base.clone() } else { format!("{base} ({n})") };
        let key = candidate.to_lowercase();
        if !on_disk.contains(&key) && !taken.contains(&key) {
            return candidate;
        }
    }
    format!("{base} ({})", crate::speed::unix_now())
}

/// What one run needs from its entry.
pub(crate) struct VideoJob {
    pub url: String,
    pub options: VideoOptions,
    pub folder: PathBuf,
    pub stem: String,
    pub work: PathBuf,
    pub tuning: Arc<Tuning>,
}

impl Shared {
    pub(crate) fn add_video(self: &Arc<Self>, req: VideoRequest) -> anyhow::Result<DownloadId> {
        let url = Url::parse(req.url.trim()).context("Links start with http:// or https://")?;
        if !matches!(url.scheme(), "http" | "https") || url.host_str().is_none_or(str::is_empty) {
            bail!("Only web links can be video downloads");
        }
        let folder = req.folder.clone().unwrap_or_else(|| self.config.download_dir.clone());
        std::fs::create_dir_all(&folder).with_context(|| format!("Cannot create {}", folder.display()))?;
        let id = {
            let mut list = lock(&self.list);
            let taken: HashSet<String> = list
                .entries
                .iter()
                .filter_map(|e| e.video.as_ref().filter(|v| v.folder == folder).map(|v| v.stem.to_lowercase()))
                .collect();
            let stem = unique_stem(&folder, &req.title, &taken);
            let id = DownloadId(list.next_id);
            let file_name = format!("{stem}.{}", req.options.quality.likely_ext());
            let mut e = Entry::new(id, url.to_string(), file_name.clone(), folder.join(&file_name));
            e.source = Source::Video;
            e.kind = if req.options.quality.audio_only() { FileKind::Music } else { FileKind::Video };
            e.resumable = true;
            let preview = req.thumbnail.as_ref().and_then(|p| {
                // Each entry owns its copy, so removing one never takes another's picture.
                let dir = super::probe::thumbs_dir(&self.config.data_dir);
                let _ = std::fs::create_dir_all(&dir);
                let own = dir.join(format!("{}.jpg", id.0));
                std::fs::copy(p, &own).ok().map(|_| own)
            });
            e.video = Some(VideoEntry {
                options: req.options.clone(),
                title: req.title.clone(),
                folder,
                stem,
                preview,
                network: None,
                live: None,
            });
            list.next_id += 1;
            list.entries.push(e);
            id
        };
        if let (None, Some(url)) = (&req.thumbnail, req.thumbnail_url.clone()) {
            let shared = self.clone();
            self.rt.spawn(async move {
                let path = super::probe::thumbs_dir(&shared.config.data_dir).join(format!("{}.jpg", id.0));
                if super::probe::save_picture(&url, &path).await.is_ok() {
                    shared.set_video_preview(id, path);
                }
            });
        }
        self.pump();
        self.request_save();
        Ok(id)
    }

    fn set_video_preview(&self, id: DownloadId, path: PathBuf) {
        let mut list = lock(&self.list);
        if let Some(v) = list.entries.iter_mut().find(|e| e.id == id).and_then(|e| e.video.as_mut()) {
            v.preview = Some(path);
        }
        drop(list);
        self.request_save();
    }

    pub(crate) fn video_job(&self, id: DownloadId, gen: u64) -> Option<VideoJob> {
        let list = lock(&self.list);
        let e = list.entries.iter().find(|e| e.id == id && e.gen == gen)?;
        let v = e.video.as_ref()?;
        (e.state != DownloadState::Completed).then(|| VideoJob {
            url: e.url.clone(),
            options: v.options.clone(),
            folder: v.folder.clone(),
            stem: v.stem.clone(),
            work: work_dir(&v.folder, e.id),
            tuning: e.tuning.clone(),
        })
    }

    pub(crate) fn attach_video_live(&self, id: DownloadId, gen: u64, live: Arc<Mutex<VideoLive>>) {
        let mut list = lock(&self.list);
        if let Some(e) = list.entries.iter_mut().find(|e| e.id == id && e.gen == gen) {
            if let Some(v) = e.video.as_mut() {
                v.network = lock(&live).network.clone();
                v.live = Some(live);
            }
        }
    }
}

impl Entry {
    /// Video entries: (downloaded, total, speed, the one network's share), from the live
    /// numbers while it runs.
    pub(crate) fn video_numbers(&self) -> Option<(u64, Option<u64>, u64, Vec<NetworkShare>)> {
        let v = self.video.as_ref()?;
        let Some(live) = &v.live else {
            return Some((self.downloaded, self.total, 0, self.shares.clone()));
        };
        let l = lock(live);
        let downloaded = l.tally.downloaded().max(if l.finishing { l.tally.total().unwrap_or(0) } else { 0 });
        let total = l.tally.total().or(self.total);
        let share = l.network.clone().map(|network| NetworkShare { network, bytes: downloaded, speed_bps: l.speed });
        Some((downloaded, total, l.speed, share.into_iter().collect()))
    }

    pub(crate) fn video_preview(&self) -> Option<PathBuf> {
        self.video.as_ref().and_then(|v| v.preview.clone())
    }

    /// When a run ends: keeps its numbers in the entry.
    pub(crate) fn settle_video(&mut self) {
        let Some(v) = self.video.as_mut() else { return };
        let Some(live) = v.live.take() else { return };
        let l = lock(&live);
        self.downloaded = l.final_size.unwrap_or_else(|| l.tally.downloaded());
        if let Some(size) = l.final_size {
            self.total = Some(size);
        } else if let Some(t) = l.tally.total() {
            self.total = Some(t);
        }
        if let Some(network) = l.network.clone() {
            self.shares = vec![NetworkShare { network, bytes: self.downloaded, speed_bps: 0 }];
        }
    }

    /// Files to clear away when the entry is removed: its partial files, and its picture.
    pub(crate) fn video_leftovers(&self) -> (Option<PathBuf>, Option<PathBuf>) {
        match &self.video {
            Some(v) => (Some(work_dir(&v.folder, self.id)), v.preview.clone()),
            None => (None, None),
        }
    }
}

/// downloads.json: what a video entry keeps.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub(crate) struct StoredVideo {
    pub quality: String,
    #[serde(default)]
    pub subtitles: Option<String>,
    #[serde(default)]
    pub auto_subtitles: bool,
    pub title: String,
    pub folder: PathBuf,
    pub stem: String,
    #[serde(default)]
    pub preview: Option<PathBuf>,
    #[serde(default)]
    pub network: Option<String>,
}

pub(crate) fn to_stored(v: &VideoEntry) -> StoredVideo {
    StoredVideo {
        quality: v.options.quality.key().to_string(),
        subtitles: v.options.subtitles.as_ref().map(|s| s.lang.clone()),
        auto_subtitles: v.options.subtitles.as_ref().is_some_and(|s| s.auto),
        title: v.title.clone(),
        folder: v.folder.clone(),
        stem: v.stem.clone(),
        preview: v.preview.clone(),
        network: v.network.as_ref().map(|n| n.0.clone()),
    }
}

pub(crate) fn from_stored(s: &StoredVideo) -> VideoEntry {
    VideoEntry {
        options: VideoOptions {
            quality: VideoQuality::from_key(&s.quality),
            subtitles: s.subtitles.clone().map(|lang| Subtitles { lang, auto: s.auto_subtitles }),
        },
        title: s.title.clone(),
        folder: s.folder.clone(),
        stem: s.stem.clone(),
        preview: s.preview.clone().filter(|p| p.is_file()),
        network: s.network.clone().map(NetworkId),
        live: None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stems_avoid_files_and_other_downloads() {
        let dir = std::env::temp_dir().join(format!("rustium-stem-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("Big Buck Bunny.mp4"), b"x").unwrap();
        let mut taken = HashSet::new();
        assert_eq!(unique_stem(&dir, "Big Buck Bunny", &taken), "Big Buck Bunny (1)");
        taken.insert("big buck bunny (1)".to_string());
        assert_eq!(unique_stem(&dir, "Big Buck Bunny", &taken), "Big Buck Bunny (2)");
        assert_eq!(unique_stem(&dir, "What? A/B: test", &taken), "What_ A_B_ test");
        assert_eq!(unique_stem(&dir, "   ", &taken), "Video");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn stored_videos_round_trip() {
        let v = VideoEntry {
            options: VideoOptions { quality: VideoQuality::P720, subtitles: Some(Subtitles { lang: "en".into(), auto: true }) },
            title: "Spring".into(),
            folder: PathBuf::from("D:/dl"),
            stem: "Spring".into(),
            preview: None,
            network: Some(NetworkId("wifi".into())),
            live: None,
        };
        let back = from_stored(&to_stored(&v));
        assert_eq!(back.options, v.options);
        assert_eq!(back.stem, "Spring");
        assert_eq!(back.network, v.network);
    }
}
