//! Reads what yt-dlp prints while it downloads: the tagged progress, size and file lines this
//! app asks for, its step names and its errors.

use super::args::{FILE_TAG, PROGRESS_TAG, SIZE_TAG};
use std::path::PathBuf;

#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Line {
    /// One part (picture, sound or the whole file) moved on.
    Progress {
        finished: bool,
        downloaded: Option<u64>,
        /// The exact size, or the site's estimate.
        total: Option<u64>,
        speed: Option<u64>,
        /// The part's format id, for example "137" (picture) or "140" (sound).
        format: String,
    },
    /// The expected size of the whole video, before it starts.
    Size(u64),
    /// The finished file.
    File(PathBuf),
    /// Joining, converting or embedding after the download.
    Finishing,
    Error(String),
    Other,
}

fn number(field: &str) -> Option<u64> {
    let f = field.trim();
    if f.is_empty() || f == "NA" || f == "None" {
        return None;
    }
    f.parse::<u64>().ok().or_else(|| f.parse::<f64>().ok().filter(|n| n.is_finite() && *n >= 0.).map(|n| n as u64))
}

/// Steps yt-dlp runs after the bytes are in.
const FINISHING: &[&str] = &[
    "[Merger]",
    "[ExtractAudio]",
    "[EmbedSubtitle]",
    "[FixupM3u8]",
    "[FixupM4a]",
    "[FixupStretched]",
    "[FixupDuplicateMoov]",
    "[VideoConvertor]",
    "[VideoRemuxer]",
    "[Metadata]",
];

pub(crate) fn parse(line: &str) -> Line {
    let line = line.trim_end_matches(['\r', '\n']);
    if let Some(rest) = line.strip_prefix(PROGRESS_TAG) {
        let f: Vec<&str> = rest.trim_start().split('|').collect();
        if f.len() < 6 {
            return Line::Other;
        }
        return Line::Progress {
            finished: f[0].trim() == "finished",
            downloaded: number(f[1]),
            total: number(f[2]).or_else(|| number(f[3])),
            speed: number(f[4]),
            format: f[5].trim().to_string(),
        };
    }
    if let Some(rest) = line.strip_prefix(SIZE_TAG) {
        return number(rest).map(Line::Size).unwrap_or(Line::Other);
    }
    if let Some(rest) = line.strip_prefix(FILE_TAG) {
        let path = rest.trim();
        return if path.is_empty() || path == "NA" { Line::Other } else { Line::File(PathBuf::from(path)) };
    }
    if let Some(rest) = line.strip_prefix("ERROR:") {
        return Line::Error(rest.trim().to_string());
    }
    if FINISHING.iter().any(|p| line.starts_with(p)) {
        return Line::Finishing;
    }
    Line::Other
}

/// The parts of one video (picture and sound arrive one after the other), added up.
#[derive(Debug, Clone, Default, PartialEq)]
pub(crate) struct Tally {
    /// (format id, bytes done, size).
    parts: Vec<(String, u64, Option<u64>)>,
    /// The whole video's expected size, when the site gave one.
    pub expected: Option<u64>,
}

impl Tally {
    pub(crate) fn update(&mut self, format: &str, downloaded: Option<u64>, total: Option<u64>, finished: bool) {
        let i = match self.parts.iter().position(|p| p.0 == format) {
            Some(i) => i,
            None => {
                self.parts.push((format.to_string(), 0, None));
                self.parts.len() - 1
            }
        };
        let part = &mut self.parts[i];
        if total.is_some() {
            part.2 = total;
        }
        match (finished, downloaded) {
            (true, _) => part.1 = part.2.or(downloaded).unwrap_or(part.1),
            (false, Some(d)) => part.1 = d,
            (false, None) => {}
        }
    }

    pub(crate) fn downloaded(&self) -> u64 {
        let sum: u64 = self.parts.iter().map(|p| p.1).sum();
        match self.total() {
            Some(t) => sum.min(t),
            None => sum,
        }
    }

    /// The expected size of the whole video, or what the parts seen so far add up to.
    pub(crate) fn total(&self) -> Option<u64> {
        let parts: Option<u64> = if self.parts.is_empty() { None } else { self.parts.iter().map(|p| p.2).sum() };
        match (self.expected, parts) {
            (Some(e), Some(p)) => Some(e.max(p)),
            (e, p) => e.or(p),
        }
    }
}

/// A short sentence for a yt-dlp error.
pub(crate) fn friendly(error: &str) -> String {
    let e = error.to_ascii_lowercase();
    let says = |words: &[&str]| words.iter().any(|w| e.contains(w));
    // yt-dlp's own words when a site wants a signed-in visitor (checked 22 Dec 2026 on
    // Facebook, Reddit, Vimeo and Instagram); most also suggest cookies.
    let signed_out = [
        "sign in", "log in", "login", "logged-in", "logged in", "cookies", "authentication", "private video",
        "members-only", "join this channel", "age-restricted", "confirm your age", "rate-limit",
    ];
    if says(&signed_out) {
        super::SIGN_IN_NEEDED.into()
    } else if says(&["requested format is not available"]) {
        "That quality isn't available for this video. Try Best.".into()
    } else if says(&["video unavailable", "has been removed", "not available", "does not exist", "http error 404"]) {
        "This video isn't available.".into()
    } else if says(&["is live", "live event", "premieres in"]) {
        "Live streams can't be downloaded yet.".into()
    } else if says(&["unsupported url"]) {
        "No video was found at this link.".into()
    } else if says(&["ffmpeg"]) {
        "This needs ffmpeg, which is missing.".into()
    } else if says(&["timed out", "connection", "network is unreachable", "getaddrinfo"]) {
        "The site could not be reached. Check the connection and try again.".into()
    } else {
        // yt-dlp starts with "[site] id: "; the rest is the reason.
        let reason = error.split_once("] ").map(|(_, rest)| rest).unwrap_or(error);
        let reason = reason.split_once(": ").map(|(id, r)| if id.contains(' ') { reason } else { r }).unwrap_or(reason);
        reason.chars().take(160).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn progress_lines_are_read() {
        let l = parse("[rustium] downloading|1048576|NA|5242880.5|250000.25|137\r");
        assert_eq!(
            l,
            Line::Progress { finished: false, downloaded: Some(1_048_576), total: Some(5_242_880), speed: Some(250_000), format: "137".into() }
        );
        assert!(matches!(parse("[rustium] finished|NA|9000|NA|NA|140"), Line::Progress { finished: true, total: Some(9000), .. }));
        assert_eq!(parse("[rustium-size] 12345678"), Line::Size(12_345_678));
        assert_eq!(parse("[rustium-size] NA"), Line::Other);
        assert_eq!(parse("[rustium-file] D:\\Downloads\\Big Buck Bunny.mp4"), Line::File(PathBuf::from("D:\\Downloads\\Big Buck Bunny.mp4")));
        assert_eq!(parse("[Merger] Merging formats into \"x.mp4\""), Line::Finishing);
        assert_eq!(parse("ERROR: [youtube] abc: Video unavailable"), Line::Error("[youtube] abc: Video unavailable".into()));
        assert_eq!(parse("[youtube] Extracting URL"), Line::Other);
    }

    #[test]
    fn picture_and_sound_add_up() {
        let mut t = Tally::default();
        t.update("137", Some(500), Some(1000), false);
        assert_eq!((t.downloaded(), t.total()), (500, Some(1000)));
        t.update("137", None, None, true);
        t.update("140", Some(50), Some(200), false);
        assert_eq!((t.downloaded(), t.total()), (1050, Some(1200)));
        t.expected = Some(1300);
        assert_eq!(t.total(), Some(1300), "the whole video's size wins when it is larger");
        t.update("140", None, Some(200), true);
        assert_eq!(t.downloaded(), 1200);
    }

    #[test]
    fn a_resumed_part_counts_once() {
        let mut t = Tally::default();
        assert_eq!(t.total(), None, "nothing seen yet: size unknown, not zero");
        t.update("18", Some(300), Some(1000), false);
        t.update("18", Some(700), Some(1000), false);
        assert_eq!(t.downloaded(), 700);
    }

    #[test]
    fn errors_become_short_sentences() {
        assert!(super::super::needs_sign_in(&friendly("[youtube] x: Sign in to confirm you're not a bot")));
        // Real messages, 22 Dec 2026.
        for said in [
            "[Reddit] 6rrwyj: Account authentication is required. Use --cookies-from-browser or --cookies for the authentication.",
            "[vimeo] 33951933: The web client only works when logged-in. Use --cookies, --cookies-from-browser",
            "[facebook] 1157427542437064: No video found. Check if this post is accessible in your browser without being logged-in.",
            "[Instagram] Chunk8-jurw: Requested content is not available, rate-limit reached or login required",
        ] {
            assert!(super::super::needs_sign_in(&friendly(said)), "{said}");
        }
        assert_eq!(friendly("[youtube] x: Video unavailable"), "This video isn't available.");
        assert!(friendly("Requested format is not available. Use --list-formats").contains("quality"));
        assert_eq!(friendly("[generic] Unsupported URL: https://e.com"), "No video was found at this link.");
        assert_eq!(friendly("[vimeo] 123: Something odd happened"), "Something odd happened");
    }
}
