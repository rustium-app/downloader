//! Video and social sites (YouTube, Instagram, Facebook, TikTok, X and the other sites
//! yt-dlp knows), downloaded through yt-dlp into the same list as every other download.
//!
//! Only in builds with the `video-sites` feature: store editions carry none of this.
//!
//! - `tools`: finds yt-dlp, ffmpeg and a JavaScript runtime, and keeps yt-dlp current
//!   (a newer release is used only after its SHA-256 matches the release's checksum file).
//! - `probe`: what a link holds (title, picture, length, qualities, or a playlist's items),
//!   for the Add dialog.
//! - `args`, `progress`: the yt-dlp command line and what it prints back.
//! - `runner`, `proc`: one download per entry; pausing stops the whole process tree and
//!   resuming carries on from yt-dlp's partial files.
//! - `entries`: adding, saving and removing video entries.
//!
//! Video links are signed for the address that asked for them, so a video download stays
//! on one network (the best one that is switched on).

pub(crate) mod args;
pub(crate) mod entries;
pub(crate) mod kit;
pub(crate) mod probe;
pub(crate) mod proc;
pub(crate) mod progress;
pub(crate) mod runner;
pub(crate) mod tools;

use std::path::PathBuf;

/// What to fetch: a video at most this tall (or the best there is), or only its sound.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Hash)]
pub enum VideoQuality {
    #[default]
    Best,
    P2160,
    P1440,
    P1080,
    P720,
    P480,
    AudioM4a,
    AudioMp3,
}

impl VideoQuality {
    /// The video choices, best first.
    pub const VIDEO: [VideoQuality; 6] = [
        VideoQuality::Best,
        VideoQuality::P2160,
        VideoQuality::P1440,
        VideoQuality::P1080,
        VideoQuality::P720,
        VideoQuality::P480,
    ];
    pub const AUDIO: [VideoQuality; 2] = [VideoQuality::AudioM4a, VideoQuality::AudioMp3];

    /// The most lines of picture for a capped choice (the short side, so phone videos count
    /// the same way).
    pub fn height(self) -> Option<u32> {
        match self {
            VideoQuality::P2160 => Some(2160),
            VideoQuality::P1440 => Some(1440),
            VideoQuality::P1080 => Some(1080),
            VideoQuality::P720 => Some(720),
            VideoQuality::P480 => Some(480),
            _ => None,
        }
    }

    pub fn audio_only(self) -> bool {
        matches!(self, VideoQuality::AudioM4a | VideoQuality::AudioMp3)
    }

    /// Short label for a button.
    pub fn label(self) -> &'static str {
        match self {
            VideoQuality::Best => "Best",
            VideoQuality::P2160 => "2160p",
            VideoQuality::P1440 => "1440p",
            VideoQuality::P1080 => "1080p",
            VideoQuality::P720 => "720p",
            VideoQuality::P480 => "480p",
            VideoQuality::AudioM4a => "m4a",
            VideoQuality::AudioMp3 => "mp3",
        }
    }

    /// The name saved in downloads.json.
    pub(crate) fn key(self) -> &'static str {
        match self {
            VideoQuality::Best => "best",
            VideoQuality::P2160 => "2160",
            VideoQuality::P1440 => "1440",
            VideoQuality::P1080 => "1080",
            VideoQuality::P720 => "720",
            VideoQuality::P480 => "480",
            VideoQuality::AudioM4a => "m4a",
            VideoQuality::AudioMp3 => "mp3",
        }
    }

    pub(crate) fn from_key(key: &str) -> VideoQuality {
        Self::VIDEO
            .into_iter()
            .chain(Self::AUDIO)
            .find(|q| q.key() == key)
            .unwrap_or_default()
    }

    /// The file ending a finished download will most likely have.
    pub(crate) fn likely_ext(self) -> &'static str {
        match self {
            VideoQuality::AudioM4a => "m4a",
            VideoQuality::AudioMp3 => "mp3",
            _ => "mp4",
        }
    }
}

/// A subtitle track to fetch and put into the video.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Subtitles {
    /// The site's language code, for example "en" or "pt-BR". For playlists, "en.*" (any
    /// English track).
    pub lang: String,
    /// Made by the site's speech recognition, not by a person.
    pub auto: bool,
}

/// How one video is downloaded.
#[derive(Debug, Clone, PartialEq, Eq, Default, Hash)]
pub struct VideoOptions {
    pub quality: VideoQuality,
    /// None: no subtitles.
    pub subtitles: Option<Subtitles>,
}

/// A browser whose sign-in yt-dlp may borrow (its cookies, read on this computer only), for
/// videos that need the user signed in. Off unless the user picks one.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CookieBrowser {
    Firefox,
    Chrome,
    Edge,
    Brave,
    Opera,
    Vivaldi,
    Chromium,
    Safari,
}

impl CookieBrowser {
    /// The browsers to offer on this system.
    pub fn all() -> Vec<CookieBrowser> {
        let mut list = vec![
            CookieBrowser::Firefox,
            CookieBrowser::Chrome,
            CookieBrowser::Edge,
            CookieBrowser::Brave,
            CookieBrowser::Opera,
            CookieBrowser::Vivaldi,
            CookieBrowser::Chromium,
        ];
        if cfg!(target_os = "macos") {
            list.push(CookieBrowser::Safari);
        }
        list
    }

    pub fn label(self) -> &'static str {
        match self {
            CookieBrowser::Firefox => "Firefox",
            CookieBrowser::Chrome => "Chrome",
            CookieBrowser::Edge => "Edge",
            CookieBrowser::Brave => "Brave",
            CookieBrowser::Opera => "Opera",
            CookieBrowser::Vivaldi => "Vivaldi",
            CookieBrowser::Chromium => "Chromium",
            CookieBrowser::Safari => "Safari",
        }
    }

    /// yt-dlp's name for it (also what downloads.json keeps).
    pub(crate) fn key(self) -> &'static str {
        match self {
            CookieBrowser::Firefox => "firefox",
            CookieBrowser::Chrome => "chrome",
            CookieBrowser::Edge => "edge",
            CookieBrowser::Brave => "brave",
            CookieBrowser::Opera => "opera",
            CookieBrowser::Vivaldi => "vivaldi",
            CookieBrowser::Chromium => "chromium",
            CookieBrowser::Safari => "safari",
        }
    }

    pub(crate) fn from_key(key: &str) -> Option<CookieBrowser> {
        [
            CookieBrowser::Firefox,
            CookieBrowser::Chrome,
            CookieBrowser::Edge,
            CookieBrowser::Brave,
            CookieBrowser::Opera,
            CookieBrowser::Vivaldi,
            CookieBrowser::Chromium,
            CookieBrowser::Safari,
        ]
        .into_iter()
        .find(|b| b.key() == key)
    }
}

/// One subtitle language a video offers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SubtitleTrack {
    pub lang: String,
    /// The language's name as the site gives it, for example "English".
    pub name: String,
    pub auto: bool,
}

/// One video of a playlist or channel.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ListItem {
    pub url: String,
    pub title: String,
    pub duration_secs: Option<u64>,
    /// The site's picture for it, when the list gives one.
    pub thumbnail_url: Option<String>,
    /// False for private or deleted videos, which can't be downloaded.
    pub available: bool,
}

/// What a link turned out to be.
#[derive(Debug, Clone, PartialEq)]
pub enum ProbeKind {
    Single {
        /// Tallest picture on offer (short side), when the site lists its formats.
        max_height: Option<u32>,
        subtitles: Vec<SubtitleTrack>,
        /// A live stream, which can't be downloaded yet.
        live: bool,
    },
    List {
        items: Vec<ListItem>,
        /// How many videos the list says it has (it may have more than were read).
        count: Option<u64>,
    },
}

/// A video link looked up for the Add dialog.
#[derive(Debug, Clone, PartialEq)]
pub struct VideoProbe {
    /// The link to download (the site's own address for it).
    pub url: String,
    pub title: String,
    /// The channel or account it comes from.
    pub uploader: Option<String>,
    /// The site's name, for example "Youtube" or "Instagram".
    pub site: String,
    pub duration_secs: Option<u64>,
    /// Its picture, saved on this computer.
    pub thumbnail: Option<PathBuf>,
    /// The licence the site states, for example a Creative Commons one.
    pub licence: Option<String>,
    pub kind: ProbeKind,
}

/// One video to add to the list.
#[derive(Debug, Clone)]
pub struct VideoRequest {
    pub url: String,
    pub title: String,
    pub options: VideoOptions,
    /// Where the finished file goes; None: the download folder.
    pub folder: Option<PathBuf>,
    /// A picture already on this computer (from the look-up).
    pub thumbnail: Option<PathBuf>,
    /// Or one to fetch (playlist items).
    pub thumbnail_url: Option<String>,
}

/// The one-time video setup (yt-dlp, ffmpeg and Deno, fetched on first use).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum VideoSetup {
    /// Everything video downloads need is here.
    Ready,
    /// A one-time download of about this many bytes is needed first.
    Needed { bytes: u64 },
    /// Downloading: bytes so far of the total.
    Running { done: u64, total: u64 },
    /// It stopped; the reason in a short sentence.
    Failed(String),
}

/// How the last update check of yt-dlp went.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum UpdateStatus {
    #[default]
    Idle,
    Checking,
    UpToDate(String),
    Updated(String),
    Failed(String),
}

/// The helper programs video downloads use, for the Add dialog's status line.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct VideoTools {
    /// yt-dlp's version, when it was found.
    pub ytdlp: Option<String>,
    /// ffmpeg is there (needed to join picture and sound, for mp3 and for subtitles).
    pub ffmpeg: bool,
    /// The JavaScript runtime YouTube needs ("deno" or "node").
    pub js_runtime: Option<String>,
    pub update: UpdateStatus,
}

/// What a look-up or a download says when the site wants the user signed in. The app shows its
/// own words for it (see `needs_sign_in`), which point to the Sign-in choice.
pub const SIGN_IN_NEEDED: &str =
    "This site needs you signed in for this video. Choose your browser under Sign-in in the Add dialog, then try again.";

/// Whether a look-up or download failed because the site wants the user signed in.
pub fn needs_sign_in(message: &str) -> bool {
    message == SIGN_IN_NEEDED
}

/// Sites whose links are videos or posts with video, looked up as soon as they are pasted
/// (each one yt-dlp supports, checked 22 Dec 2026 against yt-dlp 2026.12.12). Links to other
/// sites can still be looked up on request ("Look for a video"). Threads is not here: yt-dlp
/// can't read it.
const VIDEO_HOSTS: &[&str] = &[
    "youtube.com",
    "youtu.be",
    "youtube-nocookie.com",
    "instagram.com",
    "facebook.com",
    "fb.watch",
    "fb.com",
    "tiktok.com",
    "x.com",
    "twitter.com",
    "vimeo.com",
    "dailymotion.com",
    "dai.ly",
    "twitch.tv",
    "reddit.com",
    "redd.it",
    "soundcloud.com",
    "bilibili.com",
    "bsky.app",
    "pinterest.com",
    "pin.it",
    "rumble.com",
    "streamable.com",
    "kick.com",
    "bandcamp.com",
    "mixcloud.com",
    "ted.com",
    "vk.com",
    "ok.ru",
    "nicovideo.jp",
    "linkedin.com",
    "snapchat.com",
    "tumblr.com",
    "flickr.com",
    "flic.kr",
    "imgur.com",
    "9gag.com",
    "weibo.com",
    "weibo.cn",
    "loom.com",
    "bitchute.com",
    "coub.com",
    "odysee.com",
    "archive.org",
    "likee.video",
    "douyin.com",
    "xiaohongshu.com",
    "youku.com",
    "tv.naver.com",
];

fn host_of(link: &str) -> Option<String> {
    let url = url::Url::parse(link.trim()).ok()?;
    if !matches!(url.scheme(), "http" | "https") {
        return None;
    }
    Some(url.host_str()?.trim_end_matches('.').to_ascii_lowercase())
}

/// Whether a link is a page on a known video or social site. Plain file links on those sites
/// (archive.org/download/film.zip, i.imgur.com/clip.mp4) stay ordinary downloads.
pub fn is_video_site(link: &str) -> bool {
    let Some(host) = host_of(link) else { return false };
    let known = VIDEO_HOSTS
        .iter()
        .any(|h| host == *h || host.strip_suffix(h).is_some_and(|rest| rest.ends_with('.')));
    known && may_hold_video(link)
}

/// The site's address for messages: "facebook.com" for https://www.facebook.com/watch?v=1.
pub fn site_label(link: &str) -> Option<String> {
    let host = host_of(link)?;
    let short = ["www.", "m.", "mobile.", "web."].iter().find_map(|p| host.strip_prefix(p)).unwrap_or(&host);
    Some(short.to_string())
}

/// Whether a web link points at a page rather than a file (no file ending such as .zip or
/// .mp4), so it may hold a video to look for.
pub fn may_hold_video(link: &str) -> bool {
    let Ok(url) = url::Url::parse(link.trim()) else { return false };
    if !matches!(url.scheme(), "http" | "https") {
        return false;
    }
    let last = url.path_segments().and_then(|mut s| s.next_back()).unwrap_or("");
    match last.rsplit_once('.') {
        Some((_, ext)) => matches!(ext.to_ascii_lowercase().as_str(), "html" | "htm" | "php" | "aspx" | "asp"),
        None => true,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn video_sites_are_recognised() {
        assert!(is_video_site("https://www.youtube.com/watch?v=aqz-KE-bpKQ"));
        assert!(is_video_site("https://youtu.be/aqz-KE-bpKQ"));
        assert!(is_video_site("https://m.youtube.com/watch?v=x"));
        assert!(is_video_site("https://www.instagram.com/reel/abc/"));
        assert!(is_video_site("https://vm.tiktok.com/xyz/"));
        assert!(is_video_site("https://x.com/user/status/1"));
        assert!(!is_video_site("https://notyoutube.com/watch"));
        assert!(!is_video_site("https://example.com/file.zip"));
        assert!(!is_video_site("magnet:?xt=urn:btih:abc"));
        // Added 22 Dec: each is a site yt-dlp reads.
        assert!(is_video_site("https://9gag.com/gag/ae5Ag7B"));
        assert!(is_video_site("https://someone.tumblr.com/post/1/name"));
        assert!(is_video_site("https://archive.org/details/BigBuckBunny_124"));
        assert!(is_video_site("https://tv.naver.com/v/1"));
        assert!(!is_video_site("https://www.naver.com/"), "only Naver's video site");
        // yt-dlp can't read Threads, so its links are not looked up by themselves.
        assert!(!is_video_site("https://www.threads.com/@nasa/post/abc"));
        // A plain file on a video site is an ordinary download.
        assert!(!is_video_site("https://archive.org/download/BigBuckBunny_124/BigBuckBunny.zip"));
        assert!(!is_video_site("https://i.imgur.com/crGpqCV.mp4"));
    }

    #[test]
    fn site_labels_drop_the_www() {
        assert_eq!(site_label("https://www.facebook.com/watch?v=1").as_deref(), Some("facebook.com"));
        assert_eq!(site_label("https://m.youtube.com/watch?v=x").as_deref(), Some("youtube.com"));
        assert_eq!(site_label("https://vimeo.com/1").as_deref(), Some("vimeo.com"));
        assert_eq!(site_label("magnet:?xt=urn:btih:abc"), None);
    }

    #[test]
    fn pages_may_hold_videos_but_files_do_not() {
        assert!(may_hold_video("https://video.blender.org/w/abc"));
        assert!(may_hold_video("https://example.com/watch.php?id=1"));
        assert!(!may_hold_video("https://example.com/big.iso"));
        assert!(!may_hold_video("https://example.com/clip.mp4"));
        assert!(!may_hold_video("magnet:?xt=urn:btih:abc"));
    }

    #[test]
    fn qualities_round_trip_through_their_keys() {
        for q in VideoQuality::VIDEO.into_iter().chain(VideoQuality::AUDIO) {
            assert_eq!(VideoQuality::from_key(q.key()), q);
        }
        assert_eq!(VideoQuality::from_key("nonsense"), VideoQuality::Best);
        for b in CookieBrowser::all() {
            assert_eq!(CookieBrowser::from_key(b.key()), Some(b));
        }
    }
}
