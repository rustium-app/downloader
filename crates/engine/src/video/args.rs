//! The yt-dlp command lines: looking a link up, and downloading one video.

use super::{CookieBrowser, VideoOptions, VideoQuality};
use std::ffi::OsString;
use std::net::IpAddr;
use std::path::{Path, PathBuf};

/// Marks the lines this app asks yt-dlp to print, so they never mix with its own messages.
pub(crate) const PROGRESS_TAG: &str = "[rustium]";
pub(crate) const FILE_TAG: &str = "[rustium-file]";
pub(crate) const SIZE_TAG: &str = "[rustium-size]";

/// Most playlist or channel items read for the checklist.
pub(crate) const LIST_LIMIT: u32 = 300;

/// Where the helper programs are and how to reach the site.
#[derive(Debug, Clone, Default)]
pub(crate) struct Common {
    pub ffmpeg: Option<PathBuf>,
    /// ("deno" or "node", its path).
    pub js: Option<(String, PathBuf)>,
    pub cookies: Option<CookieBrowser>,
    /// The local address of the one network this download uses, when there are several.
    pub source_ip: Option<IpAddr>,
}

fn push(args: &mut Vec<OsString>, items: &[&str]) {
    args.extend(items.iter().map(OsString::from));
}

fn common(args: &mut Vec<OsString>, c: &Common) {
    // The user's own yt-dlp settings must not change what this app asked for.
    push(args, &["--ignore-config", "--encoding", "utf-8", "--socket-timeout", "30"]);
    if let Some((kind, path)) = &c.js {
        args.push("--js-runtimes".into());
        let mut v = OsString::from(format!("{kind}:"));
        v.push(path.as_os_str());
        args.push(v);
    }
    if let Some(browser) = c.cookies {
        push(args, &["--cookies-from-browser", browser.key()]);
    }
    if let Some(ip) = c.source_ip {
        push(args, &["--source-address", &ip.to_string()]);
    }
    if let Some(ffmpeg) = &c.ffmpeg {
        args.push("--ffmpeg-location".into());
        args.push(ffmpeg.as_os_str().to_owned());
    }
}

/// YouTube channel links without a tab list the channel's tabs; ask for its videos instead.
pub(crate) fn lookup_url(link: &str) -> String {
    let link = link.trim();
    let Ok(mut url) = url::Url::parse(link) else { return link.to_string() };
    let host = url.host_str().unwrap_or("").to_ascii_lowercase();
    let youtube = host == "youtube.com" || host.ends_with(".youtube.com");
    if !youtube {
        return link.to_string();
    }
    let segments: Vec<String> = url.path_segments().map(|s| s.filter(|p| !p.is_empty()).map(String::from).collect()).unwrap_or_default();
    let channel = match segments.as_slice() {
        [handle] => handle.starts_with('@'),
        [kind, _] => matches!(kind.as_str(), "channel" | "c" | "user"),
        _ => false,
    };
    if channel {
        let path = format!("/{}/videos", segments.join("/"));
        url.set_path(&path);
        return url.to_string();
    }
    link.to_string()
}

/// Looks a link up: one video's details, or a playlist's items (flat, without visiting each).
pub(crate) fn probe(link: &str, c: &Common) -> Vec<OsString> {
    let mut args = Vec::new();
    common(&mut args, c);
    push(&mut args, &["-J", "--flat-playlist", "--no-playlist", "--no-warnings"]);
    push(&mut args, &["-I", &format!("1:{LIST_LIMIT}")]);
    args.push("--".into());
    args.push(lookup_url(link).into());
    args
}

/// yt-dlp output templates treat `%` as the start of a field.
fn escape_template(s: &str) -> String {
    s.replace('%', "%%")
}

/// Everything one download needs.
#[derive(Debug, Clone)]
pub(crate) struct Download<'a> {
    pub url: &'a str,
    pub options: &'a VideoOptions,
    /// Where the finished file goes.
    pub folder: &'a Path,
    /// Partial files while it downloads (removed when it ends or is removed).
    pub work: &'a Path,
    /// The file name without its ending.
    pub stem: &'a str,
    /// Bytes per second; 0: no limit.
    pub rate: u64,
}

/// Formats no larger than a quality class: a 1080p cap takes 1920 x 804 films and
/// 1080 x 1920 phone videos, but nothing wider (or, upright, taller) than 1920. Falls back to
/// the best when a site gives no sizes.
fn capped_format(h: u32, ffmpeg: bool) -> String {
    let long = (h * 16).div_ceil(9);
    let fit = [format!("[aspect_ratio>=1][width<={long}]"), format!("[aspect_ratio<1][height<={long}]")];
    let mut choices: Vec<String> = Vec::new();
    if ffmpeg {
        choices.extend(fit.iter().map(|f| format!("bv*{f}+ba")));
    }
    choices.extend(fit.iter().map(|f| format!("b{f}")));
    choices.push(if ffmpeg { "bv*+ba/b".into() } else { "b".into() });
    choices.join("/")
}

/// The format choice and the steps after downloading.
fn format_args(args: &mut Vec<OsString>, options: &VideoOptions, ffmpeg: bool) {
    match options.quality {
        VideoQuality::AudioM4a | VideoQuality::AudioMp3 if !ffmpeg => {
            // Without ffmpeg nothing can be converted: take the sound as the site has it.
            push(args, &["-f", "ba[ext=m4a]/ba/b"]);
        }
        VideoQuality::AudioM4a => {
            push(args, &["-f", "ba[ext=m4a]/ba/b", "-x", "--audio-format", "m4a"]);
        }
        VideoQuality::AudioMp3 => {
            push(args, &["-f", "ba/b", "-x", "--audio-format", "mp3", "--audio-quality", "0"]);
        }
        quality => {
            // Picture and sound come separately from most sites; ffmpeg joins them. Without
            // it, only formats that already hold both can be used.
            match quality.height() {
                None => push(args, &["-f", if ffmpeg { "bv*+ba/b" } else { "b" }]),
                Some(h) => {
                    push(args, &["-f", &capped_format(h, ffmpeg)]);
                    // The sharpest that fits, and of those H.264 with AAC sound, which
                    // every TV and phone plays.
                    push(args, &["-S", "res,vcodec:h264,acodec:aac"]);
                }
            }
            if ffmpeg {
                push(args, &["--merge-output-format", "mp4/mkv"]);
            }
            if let Some(subs) = &options.subtitles {
                push(args, &["--sub-langs", &subs.lang]);
                if subs.auto {
                    args.push("--write-auto-subs".into());
                }
                if ffmpeg {
                    // Into the video only: with --write-subs as well, yt-dlp would also leave
                    // a loose .vtt file beside it.
                    args.push("--embed-subs".into());
                } else {
                    // Nothing can embed them: they stay beside the video as a file.
                    args.push("--write-subs".into());
                }
            }
        }
    }
}

/// Downloads one video into `folder`, printing tagged progress, size and final path lines.
pub(crate) fn download(d: &Download, c: &Common) -> Vec<OsString> {
    let mut args = Vec::new();
    common(&mut args, c);
    push(&mut args, &["--no-playlist", "--newline", "--progress", "--no-simulate", "--no-mtime"]);
    push(&mut args, &["--retries", "10", "--fragment-retries", "10", "--concurrent-fragments", "4"]);
    args.push("-P".into());
    let mut home = OsString::from("home:");
    home.push(d.folder.as_os_str());
    args.push(home);
    args.push("-P".into());
    let mut temp = OsString::from("temp:");
    temp.push(d.work.as_os_str());
    args.push(temp);
    args.push("-o".into());
    args.push(format!("{}.%(ext)s", escape_template(d.stem)).into());
    let progress = format!(
        "download:{PROGRESS_TAG} %(progress.status)s|%(progress.downloaded_bytes)s|%(progress.total_bytes)s|%(progress.total_bytes_estimate)s|%(progress.speed)s|%(info.format_id)s"
    );
    push(&mut args, &["--progress-template", &progress]);
    push(&mut args, &["--print", &format!("before_dl:{SIZE_TAG} %(filesize,filesize_approx)s")]);
    push(&mut args, &["--print", &format!("after_move:{FILE_TAG} %(filepath)s")]);
    if d.rate > 0 {
        push(&mut args, &["--limit-rate", &d.rate.to_string()]);
    }
    format_args(&mut args, d.options, c.ffmpeg.is_some());
    args.push("--".into());
    args.push(d.url.into());
    args
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::video::Subtitles;

    fn strings(args: &[OsString]) -> Vec<String> {
        args.iter().map(|a| a.to_string_lossy().into_owned()).collect()
    }

    fn has_pair(args: &[String], a: &str, b: &str) -> bool {
        args.windows(2).any(|w| w[0] == a && w[1] == b)
    }

    #[test]
    fn channel_links_ask_for_the_videos_tab() {
        assert_eq!(lookup_url("https://www.youtube.com/@BlenderOfficial"), "https://www.youtube.com/@BlenderOfficial/videos");
        assert_eq!(
            lookup_url("https://www.youtube.com/channel/UCSMOQeBJ2RAnuFungnQOxLg"),
            "https://www.youtube.com/channel/UCSMOQeBJ2RAnuFungnQOxLg/videos"
        );
        let video = "https://www.youtube.com/watch?v=aqz-KE-bpKQ";
        assert_eq!(lookup_url(video), video);
        let tab = "https://www.youtube.com/@BlenderOfficial/playlists";
        assert_eq!(lookup_url(tab), tab);
        let other = "https://vimeo.com/@someone";
        assert_eq!(lookup_url(other), other);
    }

    fn sample(quality: VideoQuality, subs: Option<Subtitles>, ffmpeg: bool) -> Vec<String> {
        let options = VideoOptions { quality, subtitles: subs };
        let d = Download {
            url: "https://example.com/v",
            options: &options,
            folder: Path::new("D:/dl"),
            work: Path::new("D:/dl/.rustium-7"),
            stem: "100% Pure",
            rate: 0,
        };
        let c = Common { ffmpeg: ffmpeg.then(|| PathBuf::from("C:/tools/ffmpeg.exe")), ..Default::default() };
        strings(&download(&d, &c))
    }

    #[test]
    fn capped_video_uses_the_short_side_and_joins_into_mp4() {
        let a = sample(VideoQuality::P720, None, true);
        assert!(has_pair(
            &a,
            "-f",
            "bv*[aspect_ratio>=1][width<=1280]+ba/bv*[aspect_ratio<1][height<=1280]+ba/b[aspect_ratio>=1][width<=1280]/b[aspect_ratio<1][height<=1280]/bv*+ba/b"
        ));
        assert!(has_pair(&a, "-S", "res,vcodec:h264,acodec:aac"));
        let p480 = sample(VideoQuality::P480, None, false);
        assert!(p480.iter().any(|s| s.contains("[width<=854]")), "480p is 854 wide");
        assert!(!p480.iter().any(|s| s.contains("+ba")), "nothing to join without ffmpeg");
        assert!(has_pair(&a, "--merge-output-format", "mp4/mkv"));
        assert!(has_pair(&a, "-o", "100%% Pure.%(ext)s"), "percent signs are escaped");
        assert!(has_pair(&a, "--ffmpeg-location", "C:/tools/ffmpeg.exe"));
        assert_eq!(a.last().map(String::as_str), Some("https://example.com/v"));
        assert_eq!(a[a.len() - 2], "--", "the link can never be read as an option");
    }

    #[test]
    fn audio_only_converts_with_ffmpeg_and_keeps_the_original_without() {
        let mp3 = sample(VideoQuality::AudioMp3, None, true);
        assert!(has_pair(&mp3, "--audio-format", "mp3"));
        assert!(mp3.contains(&"-x".to_string()));
        let no_ffmpeg = sample(VideoQuality::AudioMp3, None, false);
        assert!(!no_ffmpeg.contains(&"-x".to_string()));
        assert!(has_pair(&no_ffmpeg, "-f", "ba[ext=m4a]/ba/b"));
    }

    #[test]
    fn subtitles_are_embedded_and_auto_captions_asked_for() {
        let a = sample(VideoQuality::Best, Some(Subtitles { lang: "en".into(), auto: true }), true);
        assert!(has_pair(&a, "--sub-langs", "en"));
        assert!(a.contains(&"--write-auto-subs".to_string()));
        assert!(a.contains(&"--embed-subs".to_string()));
        assert!(!a.contains(&"--write-subs".to_string()), "embedded only, no loose subtitle file");
        let plain = sample(VideoQuality::Best, Some(Subtitles { lang: "en".into(), auto: false }), false);
        assert!(plain.contains(&"--write-subs".to_string()) && !plain.contains(&"--embed-subs".to_string()));
        assert!(has_pair(&a, "-f", "bv*+ba/b"));
        assert!(!a.iter().any(|s| s.starts_with("res")), "Best is not capped");
        let audio = sample(VideoQuality::AudioM4a, Some(Subtitles { lang: "en".into(), auto: false }), true);
        assert!(!audio.contains(&"--write-subs".to_string()), "no subtitles for sound only");
    }

    #[test]
    fn one_network_cookies_and_runtime_are_passed_on() {
        let c = Common {
            js: Some(("deno".into(), PathBuf::from("C:/tools/deno.exe"))),
            cookies: Some(CookieBrowser::Firefox),
            source_ip: Some("192.168.1.20".parse().unwrap()),
            ..Default::default()
        };
        let a = strings(&probe("https://www.youtube.com/@x", &c));
        assert!(has_pair(&a, "--js-runtimes", "deno:C:/tools/deno.exe"));
        assert!(has_pair(&a, "--cookies-from-browser", "firefox"));
        assert!(has_pair(&a, "--source-address", "192.168.1.20"));
        assert!(has_pair(&a, "--", "https://www.youtube.com/@x/videos"));
        let plain = strings(&probe("https://youtu.be/x", &Common::default()));
        assert!(!plain.contains(&"--cookies-from-browser".to_string()), "no browser cookies unless chosen");
    }
}
