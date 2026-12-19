//! Figures worked out from the download list itself: how many of each kind
//! per day, what finished and what got stuck, and where the data came from.

use std::collections::HashMap;

use rustium_engine::{DownloadSnapshot, DownloadState, FileKind, NetworkId, Source};

/// What the kinds chart draws a bar for. Torrents are counted as torrents,
/// whatever is inside them.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Series {
    Kind(FileKind),
    Torrent,
}

pub const SERIES: [Series; 8] = [
    Series::Kind(FileKind::Video),
    Series::Kind(FileKind::Music),
    Series::Kind(FileKind::Program),
    Series::Kind(FileKind::Archive),
    Series::Kind(FileKind::Document),
    Series::Kind(FileKind::Image),
    Series::Torrent,
    Series::Kind(FileKind::Other),
];

fn series_index(d: &DownloadSnapshot) -> usize {
    let series = if d.source == Source::Torrent { Series::Torrent } else { Series::Kind(d.kind) };
    SERIES.iter().position(|s| *s == series).unwrap_or(SERIES.len() - 1)
}

/// Downloads added on each of the last `N` local days, oldest first, per series.
pub fn kinds_by_day<const N: usize>(
    downloads: &[DownloadSnapshot],
    today: i64,
    local_day: impl Fn(u64) -> i64,
) -> [[u32; SERIES.len()]; N] {
    let mut days = [[0; SERIES.len()]; N];
    for d in downloads {
        let ago = today - local_day(d.added_at);
        if (0..N as i64).contains(&ago) {
            days[N - 1 - ago as usize][series_index(d)] += 1;
        }
    }
    days
}

/// Finished downloads against those that failed or stopped receiving data.
pub fn outcomes(downloads: &[DownloadSnapshot], stalled: usize) -> (usize, usize) {
    let finished = downloads.iter().filter(|d| d.state == DownloadState::Completed).count();
    let failed = downloads.iter().filter(|d| matches!(d.state, DownloadState::Failed(_))).count();
    (finished, failed + stalled)
}

/// Bytes on disk against bytes still to come, over the whole list.
pub fn done_and_left(downloads: &[DownloadSnapshot]) -> (u64, u64) {
    downloads.iter().fold((0, 0), |(done, left), d| {
        let more = if d.state == DownloadState::Completed { 0 } else { d.total.unwrap_or(0).saturating_sub(d.downloaded) };
        (done + d.downloaded, left + more)
    })
}

/// Bytes each network has carried for the downloads in the list.
pub fn network_bytes(downloads: &[DownloadSnapshot]) -> HashMap<NetworkId, u64> {
    let mut sums = HashMap::new();
    for share in downloads.iter().flat_map(|d| &d.per_network) {
        *sums.entry(share.network.clone()).or_insert(0) += share.bytes;
    }
    sums
}

/// The sites most data came from, biggest first. Torrents come from peers,
/// not a site, so they are one entry of their own.
pub fn top_sites(downloads: &[DownloadSnapshot], n: usize) -> Vec<(String, u64)> {
    let mut sums: HashMap<String, u64> = HashMap::new();
    for d in downloads.iter().filter(|d| d.downloaded > 0) {
        let site = if d.source == Source::Torrent { t!("dash-sources-torrent-peers") } else { host(&d.url).to_string() };
        *sums.entry(site).or_insert(0) += d.downloaded;
    }
    let mut sites: Vec<_> = sums.into_iter().collect();
    sites.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    sites.truncate(n);
    sites
}

/// The largest downloads by size, biggest first.
pub fn biggest(downloads: &[DownloadSnapshot], n: usize) -> Vec<(String, u64, FileKind)> {
    let mut sizes: Vec<_> =
        downloads.iter().filter_map(|d| Some((d.file_name.clone(), d.total.filter(|t| *t > 0)?, d.kind))).collect();
    sizes.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    sizes.truncate(n);
    sizes
}

/// How many downloads were added on each of the last seven local days, oldest first.
pub fn added_by_day(downloads: &[DownloadSnapshot], today: i64, local_day: impl Fn(u64) -> i64) -> Vec<f32> {
    let days: [_; 7] = kinds_by_day(downloads, today, local_day);
    days.iter().map(|kinds| kinds.iter().sum::<u32>() as f32).collect()
}

/// "cdn.example.com" from a web address, without sign-in details, port or "www.".
fn host(url: &str) -> &str {
    let rest = url.split_once("://").map_or(url, |(_, rest)| rest);
    let rest = rest.split(['/', '?', '#']).next().unwrap_or(rest);
    let rest = rest.rsplit('@').next().unwrap_or(rest);
    // A port follows the last colon, except inside an IPv6 address.
    let rest = match rest.rsplit_once(':') {
        Some((name, port)) if port.chars().all(|c| c.is_ascii_digit()) => name,
        _ => rest,
    };
    rest.strip_prefix("www.").unwrap_or(rest)
}

/// Short weekday name of a day counted from 1 January 1970, a Thursday.
pub fn weekday(day: i64) -> String {
    match day.rem_euclid(7) {
        0 => t!("weekday-thu"),
        1 => t!("weekday-fri"),
        2 => t!("weekday-sat"),
        3 => t!("weekday-sun"),
        4 => t!("weekday-mon"),
        5 => t!("weekday-tue"),
        _ => t!("weekday-wed"),
    }
}

/// Seconds the user's clock is ahead of UTC, daylight saving time included.
pub fn local_offset() -> i64 {
    chrono::Local::now().offset().local_minus_utc().into()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::stats::tests::snapshot;

    #[test]
    fn counts_kinds_per_local_day() {
        let day = |unix: u64| (unix / 86_400) as i64;
        let mut video = snapshot(1, DownloadState::Completed);
        video.kind = FileKind::Video;
        video.added_at = 10 * 86_400 + 5;
        let mut torrent = snapshot(2, DownloadState::Paused);
        (torrent.kind, torrent.source, torrent.added_at) = (FileKind::Video, Source::Torrent, 9 * 86_400);
        let mut old = snapshot(3, DownloadState::Completed);
        old.added_at = 86_400;
        let days: [[u32; SERIES.len()]; 7] = kinds_by_day(&[video, torrent, old], 10, day);
        assert_eq!(days[6], [1, 0, 0, 0, 0, 0, 0, 0]);
        assert_eq!(days[5], [0, 0, 0, 0, 0, 0, 1, 0]);
        assert_eq!(days.iter().flatten().sum::<u32>(), 2);
    }

    #[test]
    fn biggest_downloads_come_first_and_unknown_sizes_stay_out() {
        let sized = |id, total| DownloadSnapshot { total, ..snapshot(id, DownloadState::Paused) };
        let list = [sized(1, Some(5)), sized(2, None), sized(3, Some(90)), sized(4, Some(0)), sized(5, Some(20))];
        let sizes: Vec<u64> = biggest(&list, 2).iter().map(|b| b.1).collect();
        assert_eq!(sizes, vec![90, 20]);
        assert_eq!(added_by_day(&list, 0, |_| 0), vec![0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 5.0]);
    }

    #[test]
    fn outcomes_count_failed_and_stalled_together() {
        let list = [
            snapshot(1, DownloadState::Completed),
            snapshot(2, DownloadState::Failed("gone".into())),
            snapshot(3, DownloadState::Downloading),
        ];
        assert_eq!(outcomes(&list, 1), (1, 2));
    }

    #[test]
    fn left_to_go_ignores_finished_and_unknown_sizes() {
        let mut half = snapshot(1, DownloadState::Paused);
        (half.downloaded, half.total) = (40, Some(100));
        let mut open = snapshot(2, DownloadState::Downloading);
        (open.downloaded, open.total) = (5, None);
        let mut done = snapshot(3, DownloadState::Completed);
        (done.downloaded, done.total) = (10, Some(10));
        assert_eq!(done_and_left(&[half, open, done]), (55, 60));
    }

    #[test]
    fn sites_are_grouped_by_host() {
        let with = |id, url: &str, bytes| {
            let mut d = snapshot(id, DownloadState::Completed);
            (d.url, d.downloaded) = (url.to_string(), bytes);
            d
        };
        let mut torrent = with(4, "magnet:?xt=urn:btih:abc", 7);
        torrent.source = Source::Torrent;
        let list = [
            with(1, "https://www.example.com/a.zip", 5),
            with(2, "http://me:pw@example.com:8080/b?x=1", 5),
            with(3, "https://cdn.other.org/c", 1),
            torrent,
        ];
        assert_eq!(
            top_sites(&list, 2),
            vec![("example.com".to_string(), 10), ("Torrent peers".to_string(), 7)]
        );
        assert_eq!(host("http://[::1]:90/x"), "[::1]");
    }

    #[test]
    fn weekdays_line_up() {
        // 17 December 2026 is a Thursday, 20 804 days after the epoch.
        assert_eq!(weekday(20_804), "Thu");
        assert_eq!(weekday(20_805), "Fri");
    }

    #[test]
    fn local_offset_is_a_real_time_zone() {
        assert!((-12 * 3600..=14 * 3600).contains(&local_offset()));
        assert_eq!(local_offset() % (15 * 60), 0);
    }
}
