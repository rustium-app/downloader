//! The requests the app accepts, and how a command line turns into them.

use std::ffi::OsString;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

/// One link to download, as the browser saw it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Link {
    pub url: String,
    /// The page the link was on, for sites that check where a download came from.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub referrer: Option<String>,
    /// The file name the site suggested, when it gave one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub file_name: Option<String>,
}

impl Link {
    pub fn new(url: impl Into<String>) -> Self {
        Self { url: url.into(), referrer: None, file_name: None }
    }
}

/// Where a request came from, so the app can word what it shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Source {
    /// A command line: a magnet link, a second launch.
    #[default]
    Launch,
    /// The browser's right-click menu.
    Menu,
    /// A download the browser started, caught by the extension.
    Caught,
    /// "Download all links": links the user ticked on a page.
    Grabber,
}

/// What a second launch, the browser helper or Finder asks the running app to do.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Request {
    /// Bring the window to the front.
    Show,
    /// Download these links (web or magnet).
    Add {
        links: Vec<Link>,
        #[serde(default)]
        source: Source,
    },
    /// A page that plays a video. The app's video flow takes it from here.
    Video {
        /// The address of the page (or frame) the video plays in.
        url: String,
        /// The tab's address, when the video sits in a frame of another page.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        page: Option<String>,
    },
    /// Play these files on a TV or phone.
    Stream { paths: Vec<PathBuf> },
    /// Open .torrent files.
    Torrent { paths: Vec<PathBuf> },
    /// Show each browser's connection, with Repair.
    Browsers,
}

/// The running app's answer.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Reply {
    pub ok: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
    /// The app's version.
    #[serde(default)]
    pub version: String,
}

impl Reply {
    pub fn ok(version: &str) -> Self {
        Self { ok: true, error: None, version: version.to_string() }
    }

    pub fn error(version: &str, error: impl Into<String>) -> Self {
        Self { ok: false, error: Some(error.into()), version: version.to_string() }
    }
}

/// A link the app downloads: web links and magnet links.
pub fn is_link(text: &str) -> bool {
    let text = text.trim();
    let lower = text.get(..10).unwrap_or(text).to_ascii_lowercase();
    lower.starts_with("http://") || lower.starts_with("https://") || lower.starts_with("magnet:?")
}

const VIDEO: &[&str] = &[
    "mp4", "m4v", "mkv", "webm", "mov", "avi", "wmv", "flv", "mpg", "mpeg", "ts", "m2ts", "3gp", "ogv",
];
const AUDIO: &[&str] = &["mp3", "m4a", "aac", "flac", "wav", "ogg", "oga", "opus", "wma", "alac", "aiff"];

/// Extensions "Stream with Rustium Downloader" is offered for.
pub fn media_extensions() -> impl Iterator<Item = &'static str> {
    VIDEO.iter().chain(AUDIO).copied()
}

/// Whether a file is a video or a song, by its extension.
pub fn is_media(path: &Path) -> bool {
    path.extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| media_extensions().any(|m| m.eq_ignore_ascii_case(e)))
}

fn is_torrent(path: &Path) -> bool {
    path.extension().is_some_and(|e| e.eq_ignore_ascii_case("torrent"))
}

/// A `file://` address as a path (Finder hands files over as these).
pub fn file_url_to_path(url: &str) -> Option<PathBuf> {
    let rest = url.strip_prefix("file://")?;
    // file:///C:/x on Windows, file:///Users/x on Mac; "localhost" may sit before the path.
    let rest = rest.strip_prefix("localhost").unwrap_or(rest);
    let decoded = percent_decode(rest)?;
    #[cfg(windows)]
    let decoded = decoded.strip_prefix('/').map(str::to_string).unwrap_or(decoded).replace('/', "\\");
    Some(PathBuf::from(decoded))
}

fn percent_decode(text: &str) -> Option<String> {
    let bytes = text.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' {
            let hex = text.get(i + 1..i + 3)?;
            out.push(u8::from_str_radix(hex, 16).ok()?);
            i += 3;
        } else {
            out.push(bytes[i]);
            i += 1;
        }
    }
    String::from_utf8(out).ok()
}

/// What a list of opened things (command line arguments or Finder's URLs)
/// asks for: `--stream FILE...`, `--browsers`, .torrent files, web and magnet
/// links, and media files (Open With on a video or song streams it).
pub fn requests_from(items: &[String]) -> Vec<Request> {
    let mut links = Vec::new();
    let mut torrents = Vec::new();
    let mut stream = Vec::new();
    let mut browsers = false;
    let mut streaming = false;
    for item in items {
        let item = item.trim();
        match item {
            "" => continue,
            "--stream" => {
                streaming = true;
                continue;
            }
            "--browsers" => {
                browsers = true;
                continue;
            }
            _ if item.starts_with("--") => continue,
            _ => {}
        }
        if is_link(item) {
            links.push(Link::new(item));
            continue;
        }
        let path = file_url_to_path(item).unwrap_or_else(|| PathBuf::from(item));
        if is_torrent(&path) {
            torrents.push(path);
        } else if streaming || is_media(&path) {
            stream.push(path);
        }
    }
    let mut requests = Vec::new();
    if !links.is_empty() {
        requests.push(Request::Add { links, source: Source::Launch });
    }
    if !torrents.is_empty() {
        requests.push(Request::Torrent { paths: torrents });
    }
    if !stream.is_empty() {
        requests.push(Request::Stream { paths: stream });
    }
    if browsers {
        requests.push(Request::Browsers);
    }
    requests
}

/// The same, from the process's own arguments (the program name left out).
pub fn requests_from_args(args: &[OsString]) -> Vec<Request> {
    let items: Vec<String> = args.iter().skip(1).map(|a| a.to_string_lossy().into_owned()).collect();
    requests_from(&items)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn strings(items: &[&str]) -> Vec<String> {
        items.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn reads_links_torrents_and_stream() {
        let got = requests_from(&strings(&[
            "magnet:?xt=urn:btih:abc",
            "HTTPS://example.com/a.zip",
            "C:\\x\\debian.torrent",
            "--stream",
            "D:\\films\\talk.mkv",
        ]));
        assert_eq!(got.len(), 3);
        assert!(matches!(&got[0], Request::Add { links, .. } if links.len() == 2));
        assert!(matches!(&got[1], Request::Torrent { paths } if paths.len() == 1));
        assert!(matches!(&got[2], Request::Stream { paths } if paths.len() == 1));
    }

    #[test]
    fn open_with_on_media_streams_and_other_files_are_ignored() {
        let got = requests_from(&strings(&["song.FLAC", "notes.txt"]));
        assert_eq!(got, vec![Request::Stream { paths: vec![PathBuf::from("song.FLAC")] }]);
        assert!(requests_from(&strings(&["notes.txt", "--quiet"])).is_empty());
    }

    #[test]
    fn file_urls_become_paths() {
        let path = file_url_to_path("file:///Users/me/My%20Film.mp4").unwrap();
        #[cfg(not(windows))]
        assert_eq!(path, PathBuf::from("/Users/me/My Film.mp4"));
        #[cfg(windows)]
        assert_eq!(path, PathBuf::from("Users\\me\\My Film.mp4"));
        assert!(file_url_to_path("file:///bad%zz").is_none());
    }

    #[test]
    fn requests_travel_as_json() {
        let req = Request::Video { url: "https://v.example/watch?v=1".into(), page: None };
        let text = serde_json::to_string(&req).unwrap();
        assert_eq!(text, r#"{"type":"video","url":"https://v.example/watch?v=1"}"#);
        let back: Request = serde_json::from_str(r#"{"type":"add","links":[{"url":"https://a/b"}]}"#).unwrap();
        assert_eq!(back, Request::Add { links: vec![Link::new("https://a/b")], source: Source::Launch });
    }
}
