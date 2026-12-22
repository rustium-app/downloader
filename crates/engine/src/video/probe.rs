//! Looks a link up for the Add dialog: one video's title, picture, length, qualities and
//! subtitles, or the items of a playlist or channel.

use super::args::{self, Common};
use super::progress;
use super::{tools, ListItem, ProbeKind, SubtitleTrack, VideoProbe};
use crate::lock;
use crate::state::Shared;
use anyhow::{anyhow, bail};
use serde_json::Value;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

const PROBE_TIMEOUT: Duration = Duration::from_secs(120);
/// Subtitle languages offered for one video.
const MAX_SUBTITLES: usize = 8;

fn text(v: &Value, key: &str) -> Option<String> {
    v.get(key).and_then(Value::as_str).map(str::trim).filter(|s| !s.is_empty()).map(String::from)
}

fn secs(v: &Value) -> Option<u64> {
    v.get("duration").and_then(Value::as_f64).filter(|d| d.is_finite() && *d > 0.).map(|d| d.round() as u64)
}

/// The best picture to show: a JPEG of moderate size when there is one (every image
/// decoder reads those), else the site's main thumbnail.
pub(crate) fn pick_thumbnail(v: &Value) -> Option<String> {
    let list = v.get("thumbnails").and_then(Value::as_array);
    let jpeg = list.and_then(|l| {
        l.iter()
            .filter_map(|t| {
                let url = t.get("url")?.as_str()?;
                let path = url.split('?').next().unwrap_or(url).to_ascii_lowercase();
                let width = t.get("width").and_then(Value::as_u64).unwrap_or(0);
                (path.ends_with(".jpg") || path.ends_with(".jpeg")).then_some((width, url))
            })
            // Widest up to 1280; anything wider only if nothing smaller exists.
            .max_by_key(|(w, _)| if *w <= 1280 { (1, *w) } else { (0, u64::MAX - *w) })
            .map(|(_, u)| u.to_string())
    });
    jpeg.or_else(|| text(v, "thumbnail"))
        .or_else(|| list.and_then(|l| l.last()).and_then(|t| text(t, "url")))
        .filter(|u| u.starts_with("https://") || u.starts_with("http://"))
}

fn subtitles(v: &Value) -> Vec<SubtitleTrack> {
    let mut tracks = Vec::new();
    let name_of = |lang: &str, list: &Value| {
        list.as_array()
            .and_then(|l| l.first())
            .and_then(|t| text(t, "name"))
            .unwrap_or_else(|| lang.to_string())
    };
    if let Some(manual) = v.get("subtitles").and_then(Value::as_object) {
        for (lang, list) in manual {
            if lang == "live_chat" {
                continue;
            }
            tracks.push(SubtitleTrack { lang: lang.clone(), name: name_of(lang, list), auto: false });
        }
    }
    // Speech-made captions come in every language the site can translate to; offer only the
    // video's own language.
    if let Some(auto) = v.get("automatic_captions").and_then(Value::as_object) {
        let own = auto.keys().find_map(|k| k.strip_suffix("-orig").map(String::from));
        if let Some(lang) = own {
            if !tracks.iter().any(|t| t.lang == lang) {
                let name = auto.get(&lang).map(|l| name_of(&lang, l)).unwrap_or_else(|| lang.clone());
                tracks.push(SubtitleTrack { lang, name: format!("{name} (auto)"), auto: true });
            }
        }
    }
    // English first, then the rest as the site lists them.
    tracks.sort_by_key(|t| !(t.lang == "en" || t.lang.starts_with("en-")));
    tracks.truncate(MAX_SUBTITLES);
    tracks
}

/// The quality class of a picture, as sites name it: a 1920 x 804 film and a 1080 x 1920
/// phone video are both "1080p" (the short side, or the long side's 16:9 match if larger).
pub(crate) fn quality_class(width: Option<u64>, height: u64) -> u32 {
    match width {
        Some(w) => w.min(height).max(w.max(height) * 9 / 16) as u32,
        None => height as u32,
    }
}

fn max_height(v: &Value) -> Option<u32> {
    v.get("formats")?
        .as_array()?
        .iter()
        .filter(|f| f.get("vcodec").and_then(Value::as_str) != Some("none"))
        .filter_map(|f| {
            let w = f.get("width").and_then(Value::as_u64);
            let h = f.get("height").and_then(Value::as_u64)?;
            Some(quality_class(w, h))
        })
        .max()
}

/// Friendlier names for yt-dlp's site keys.
pub(crate) fn site_name(key: &str) -> String {
    let mut base = key;
    for tail in ["Tab", "Playlist", "User", "Clips", "Broadcast", "Embed", "Video"] {
        base = base.strip_suffix(tail).filter(|b| !b.is_empty()).unwrap_or(base);
    }
    match base.to_ascii_lowercase().as_str() {
        "youtube" => "YouTube".into(),
        "twitter" => "X".into(),
        "tiktok" => "TikTok".into(),
        "facebook" => "Facebook".into(),
        "instagram" => "Instagram".into(),
        "vimeo" => "Vimeo".into(),
        "dailymotion" => "Dailymotion".into(),
        "soundcloud" => "SoundCloud".into(),
        "peertube" => "PeerTube".into(),
        "bilibili" => "Bilibili".into(),
        "ninegag" => "9GAG".into(),
        "archiveorg" => "Internet Archive".into(),
        "linkedin" => "LinkedIn".into(),
        _ if base.is_empty() => key.to_string(),
        _ => base.to_string(),
    }
}

fn item(e: &Value) -> Option<ListItem> {
    let url = text(e, "url").or_else(|| text(e, "webpage_url"))?;
    if !(url.starts_with("https://") || url.starts_with("http://")) {
        return None;
    }
    let title = text(e, "title").unwrap_or_else(|| url.clone());
    let gone = title.starts_with("[Private video]") || title.starts_with("[Deleted video]");
    let available = !gone && text(e, "availability").is_none_or(|a| matches!(a.as_str(), "public" | "unlisted"));
    Some(ListItem { url, title, duration_secs: secs(e), thumbnail_url: pick_thumbnail(e), available })
}

/// Reads yt-dlp's JSON for a link.
pub(crate) fn parse(json: &Value, link: &str) -> anyhow::Result<(VideoProbe, Option<String>)> {
    let title = text(json, "title").unwrap_or_else(|| "Video".to_string());
    let site = text(json, "extractor_key").or_else(|| text(json, "extractor")).map(|k| site_name(&k)).unwrap_or_default();
    let uploader = text(json, "channel").or_else(|| text(json, "uploader"));
    let url = text(json, "webpage_url").unwrap_or_else(|| link.trim().to_string());
    let kind = if json.get("_type").and_then(Value::as_str) == Some("playlist") {
        let items: Vec<ListItem> = json
            .get("entries")
            .and_then(Value::as_array)
            .map(|l| l.iter().filter_map(item).collect())
            .unwrap_or_default();
        if items.is_empty() {
            bail!("This list has no videos that can be downloaded");
        }
        let count = json.get("playlist_count").and_then(Value::as_u64);
        ProbeKind::List { items, count }
    } else {
        let live = json.get("is_live").and_then(Value::as_bool).unwrap_or(false)
            || text(json, "live_status").as_deref() == Some("is_live");
        ProbeKind::Single { max_height: max_height(json), subtitles: subtitles(json), live }
    };
    let thumb = pick_thumbnail(json).or_else(|| match &kind {
        ProbeKind::List { items, .. } => items.iter().find_map(|i| i.thumbnail_url.clone()),
        ProbeKind::Single { .. } => None,
    });
    let probe = VideoProbe {
        url,
        title,
        uploader,
        site,
        duration_secs: secs(json),
        thumbnail: None,
        licence: text(json, "license"),
        kind,
    };
    Ok((probe, thumb))
}

/// The network a video download (or look-up) uses: the best one switched on. Its local
/// address is given to yt-dlp only when there are several to choose from.
pub(crate) fn one_network(shared: &Shared) -> (crate::net::NetHandle, Option<std::net::IpAddr>) {
    let usable = shared.usable_networks();
    let best = usable[0].clone();
    let ip = (usable.len() > 1)
        .then(|| lock(&shared.nets).infos().into_iter().find(|i| i.id == best.id).map(|i| i.local_ip))
        .flatten()
        .filter(|ip| !ip.is_unspecified());
    (best, ip)
}

pub(crate) fn common(shared: &Shared, tools: &tools::Tools, ip: Option<std::net::IpAddr>) -> Common {
    Common {
        ffmpeg: tools.ffmpeg.clone(),
        js: tools.js.clone(),
        cookies: *lock(&shared.video.cookies),
        source_ip: ip,
    }
}

/// Saves a picture from the web into `path`.
pub(crate) async fn save_picture(url: &str, path: &Path) -> anyhow::Result<()> {
    let client = tools::http()?;
    let bytes = client.get(url).send().await?.error_for_status()?.bytes().await?;
    if bytes.len() > 8 * 1024 * 1024 {
        bail!("The picture is too large");
    }
    crate::store::write_atomic(path, &bytes)?;
    Ok(())
}

pub(crate) fn thumbs_dir(data_dir: &Path) -> PathBuf {
    data_dir.join("video").join("thumbs")
}

/// yt-dlp's answer to a look-up: its JSON object. When the look-up fails it prints `null`,
/// which is no answer (the error is on its other channel).
fn answer(out: &str) -> Option<Value> {
    serde_json::from_str::<Value>(out.trim()).ok().filter(Value::is_object)
}

/// Runs the look-up.
pub(crate) async fn run(shared: Arc<Shared>, link: String) -> anyhow::Result<VideoProbe> {
    let tools = tools::ensure(&shared).await?;
    let ytdlp = tools.ytdlp.clone().ok_or_else(|| anyhow!("yt-dlp is missing"))?;
    let (_, ip) = one_network(&shared);
    let args = args::probe(&link, &common(&shared, &tools, ip));
    let mut p = super::proc::spawn(&ytdlp, &args)?;
    let read = async {
        use tokio::io::AsyncReadExt as _;
        let (mut out, mut err) = (String::new(), String::new());
        let (stdout, stderr) = (p.child.stdout.take(), p.child.stderr.take());
        let a = async {
            if let Some(mut s) = stdout {
                let _ = s.read_to_string(&mut out).await;
            }
        };
        let b = async {
            if let Some(mut s) = stderr {
                let _ = s.read_to_string(&mut err).await;
            }
        };
        tokio::join!(a, b);
        (out, err)
    };
    let result = tokio::time::timeout(PROBE_TIMEOUT, read).await;
    p.stop().await;
    let (out, err) = result.map_err(|_| anyhow!("The site took too long to answer"))?;
    let json = match answer(&out) {
        Some(v) => v,
        None => {
            let error = err.lines().rev().find_map(|l| l.strip_prefix("ERROR:")).map(str::trim).unwrap_or("No video was found at this link");
            bail!("{}", progress::friendly(error));
        }
    };
    let (mut probe, thumb) = parse(&json, &link)?;
    if let Some(url) = thumb {
        static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let n = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let name = format!("look-{}-{n}.jpg", crate::speed::unix_now());
        let path = thumbs_dir(&shared.config.data_dir).join(name);
        if save_picture(&url, &path).await.is_ok() {
            probe.thumbnail = Some(path);
        }
    }
    Ok(probe)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn a_single_video_is_read() {
        let v = json!({
            "_type": "video", "title": "Big Buck Bunny", "duration": 634.6, "channel": "Blender",
            "extractor_key": "Youtube", "webpage_url": "https://www.youtube.com/watch?v=aqz-KE-bpKQ",
            "license": "Creative Commons Attribution license (reuse allowed)",
            "thumbnails": [
                {"url": "https://i.ytimg.com/vi/x/hqdefault.jpg", "width": 480},
                {"url": "https://i.ytimg.com/vi/x/maxresdefault.jpg", "width": 1280},
                {"url": "https://i.ytimg.com/vi_webp/x/maxresdefault.webp", "width": 1920}
            ],
            "formats": [
                {"vcodec": "none", "height": null},
                {"vcodec": "vp9", "width": 3840, "height": 2160},
                {"vcodec": "avc1", "width": 1080, "height": 1920}
            ],
            "subtitles": {"en": [{"name": "English"}], "live_chat": []},
            "automatic_captions": {"en": [{"name": "English"}], "en-orig": [{"name": "English (Original)"}], "de": []}
        });
        let (p, thumb) = parse(&v, "https://youtu.be/aqz-KE-bpKQ").unwrap();
        assert_eq!(p.title, "Big Buck Bunny");
        assert_eq!(p.site, "YouTube");
        assert_eq!(p.duration_secs, Some(635));
        assert_eq!(p.uploader.as_deref(), Some("Blender"));
        assert_eq!(p.url, "https://www.youtube.com/watch?v=aqz-KE-bpKQ");
        assert!(p.licence.unwrap().contains("Creative Commons"));
        assert_eq!(thumb.as_deref(), Some("https://i.ytimg.com/vi/x/maxresdefault.jpg"));
        match p.kind {
            ProbeKind::Single { max_height, subtitles, live } => {
                assert_eq!(max_height, Some(2160));
                assert!(!live);
                assert_eq!(subtitles.len(), 1, "English once: the made one, not the auto one again");
                assert_eq!(subtitles[0].lang, "en");
                assert!(!subtitles[0].auto);
            }
            other => panic!("not a single video: {other:?}"),
        }
    }

    #[test]
    fn a_playlist_lists_its_items() {
        let v = json!({
            "_type": "playlist", "title": "Official Blender Open Movies", "playlist_count": 17,
            "entries": [
                {"url": "https://www.youtube.com/watch?v=apiu3pTIwuY", "title": "The Daily Dweebs", "duration": 61.0,
                 "thumbnails": [{"url": "https://i.ytimg.com/vi/apiu3pTIwuY/hqdefault.jpg?sqp=x", "width": 336}]},
                {"url": "https://www.youtube.com/watch?v=gone", "title": "[Private video]"},
                {"url": "not-a-link", "title": "Skipped"}
            ]
        });
        let (p, thumb) = parse(&v, "https://www.youtube.com/playlist?list=PL6B3937A5D230E335").unwrap();
        assert_eq!(thumb.as_deref(), Some("https://i.ytimg.com/vi/apiu3pTIwuY/hqdefault.jpg?sqp=x"));
        match p.kind {
            ProbeKind::List { items, count } => {
                assert_eq!(count, Some(17));
                assert_eq!(items.len(), 2);
                assert!(items[0].available && !items[1].available);
                assert_eq!(items[0].duration_secs, Some(61));
            }
            other => panic!("not a list: {other:?}"),
        }
    }

    #[test]
    fn quality_classes_follow_how_sites_name_them() {
        assert_eq!(quality_class(Some(1920), 804), 1080, "a widescreen film is 1080p");
        assert_eq!(quality_class(Some(1080), 1920), 1080, "a phone video is 1080p");
        assert_eq!(quality_class(Some(3840), 2160), 2160);
        assert_eq!(quality_class(Some(640), 480), 480);
        assert_eq!(quality_class(None, 720), 720);
        assert_eq!(site_name("YoutubeTab"), "YouTube");
        assert_eq!(site_name("Twitter"), "X");
        assert_eq!(site_name("PeerTube"), "PeerTube");
        assert_eq!(site_name("Generic"), "Generic");
        assert_eq!(site_name("TwitchClips"), "Twitch");
        assert_eq!(site_name("TwitterBroadcast"), "X");
        assert_eq!(site_name("RumbleEmbed"), "Rumble");
        assert_eq!(site_name("NineGag"), "9GAG");
    }

    #[test]
    fn a_failed_look_up_is_no_answer() {
        // What yt-dlp 2026.12.12 prints for a Reddit post that wants a signed-in visitor.
        assert_eq!(answer("null\n"), None);
        assert_eq!(answer(""), None);
        assert_eq!(answer("not json"), None);
        assert!(answer(r#"{"title": "x"}"#).is_some());
    }

    #[test]
    fn an_empty_playlist_is_refused() {
        assert!(parse(&json!({"_type": "playlist", "entries": []}), "x").is_err());
    }
}
