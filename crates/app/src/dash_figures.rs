//! The dashboard's stat tiles: twelve small numbers, some with a tiny trend.

use crate::icons::Glyph;
use rustium_engine::{DownloadState, Source};

use crate::app::{RustiumApp, is_active};
use crate::dash_parts::Tile;
use crate::plot::Ink;
use crate::stats::{Overall, Totals};
use crate::{breakdown, format, palette};

pub fn tiles(app: &RustiumApp, o: &Overall, unix: u64, ink: Ink) -> Vec<Tile> {
    let stats = &app.dash.stats;
    let today = stats.day(stats.local_day(unix));
    let hours = stats.last_hours(unix, 24);
    let week = stats.last_days(unix, 7);
    let trend = |of: fn(&Totals) -> u64| -> Vec<f32> { hours.iter().map(|(_, t)| of(t) as f32).collect() };

    let [mint, aqua, sky, blue, violet] = palette::download_ramp().map(|c| ink.tone(c));
    let [amber, orange, _, pink, magenta] = palette::upload_ramp().map(|c| ink.tone(c));
    let lavender = ink.tone(palette::lavender());

    let running = || app.downloads.iter().filter(|d| is_active(&d.state));
    let web = || running().filter(|d| d.source == Source::Http);
    let connections: u32 = web().map(|d| d.connections).sum();
    let each = match web().map(|d| d.speed_bps).sum::<u64>().checked_div(connections as u64) {
        Some(bps) => t!("tile-connections-each", speed = format::speed(bps)),
        None => t!("tile-connections-none"),
    };
    let torrents = running().filter(|d| d.source == Source::Torrent && d.state == DownloadState::Downloading).count();
    let peers: u32 = running().map(|d| d.peers).sum();
    let week_sum: u64 = week.iter().map(|(_, t)| t.down).sum();
    let busy_days = week.iter().filter(|(_, t)| t.down > 0).count();
    let busiest = hours.iter().max_by_key(|(_, t)| t.down).filter(|(_, t)| t.down > 0);
    let added = app.downloads.iter().filter(|d| stats.local_day(d.added_at) == stats.local_day(unix)).count();

    let tile = |icon, label, value: String, note: String, color, glow, trend| Tile { icon, label, value, note, color, glow, trend };
    vec![
        tile(
            Glyph::Download,
            t!("tile-today"),
            format::bytes(today.down),
            t!("tile-today-note", time = format::duration(today.moving_ms / 1000)),
            mint,
            Some(sky),
            trend(|t| t.down),
        ),
        tile(
            Glyph::Week,
            t!("tile-week"),
            format::bytes(week_sum),
            t!("tile-week-note", count = busy_days),
            aqua,
            None,
            week.iter().map(|(_, t)| t.down as f32).collect(),
        ),
        tile(
            Glyph::Speed,
            t!("tile-average"),
            format::speed(today.average_bps()),
            t!("tile-average-note"),
            sky,
            None,
            trend(Totals::average_bps),
        ),
        tile(
            Glyph::Peak,
            t!("tile-peak"),
            format::speed(today.peak_bps),
            t!("tile-peak-note"),
            blue,
            None,
            trend(|t| t.peak_bps),
        ),
        tile(
            Glyph::Left,
            t!("tile-time-left"),
            o.eta_secs().map_or_else(|| t!("tile-none"), format::duration),
            match (o.active - o.waiting, o.waiting) {
                (0, 0) => t!("tile-left-idle"),
                (running, 0) => t!("tile-left-running", count = running),
                (running, waiting) => t!("tile-left-running-waiting", running = running, waiting = waiting),
            },
            violet,
            None,
            Vec::new(),
        ),
        tile(
            Glyph::Saved,
            t!("tile-saved"),
            format::duration(today.saved_ms / 1000),
            // Worked out against one connection at the same pace as each of
            // these, which makes it a ceiling; the label says so.
            t!("tile-saved-note"),
            amber,
            Some(pink),
            Vec::new(),
        ),
        tile(Glyph::Connections, t!("tile-connections"), connections.to_string(), each, aqua, None, Vec::new()),
        tile(
            Glyph::Peers,
            t!("tile-peers"),
            peers.to_string(),
            match torrents {
                0 => t!("tile-peers-none"),
                n => t!("tile-peers-note", count = n),
            },
            pink,
            None,
            Vec::new(),
        ),
        tile(
            Glyph::Upload,
            t!("tile-uploaded"),
            format::bytes(today.up),
            t!("tile-uploaded-note"),
            orange,
            None,
            trend(|t| t.up),
        ),
        tile(
            Glyph::Curves,
            t!("tile-ratio"),
            today.ratio().map_or_else(|| t!("tile-none"), |r| format::decimal(format!("{r:.2}"))),
            t!("tile-ratio-note"),
            magenta,
            None,
            Vec::new(),
        ),
        tile(
            Glyph::Hourglass,
            t!("tile-busiest"),
            busiest.map_or_else(|| t!("tile-none"), |(h, _)| format!("{h:02}:00")),
            busiest.map_or_else(|| t!("tile-busiest-none"), |(_, t)| format::bytes(t.down)),
            lavender,
            None,
            Vec::new(),
        ),
        tile(
            Glyph::Added,
            t!("tile-added"),
            added.to_string(),
            t!("tile-added-note", count = app.downloads.len()),
            ink.tone(palette::done()),
            None,
            breakdown::added_by_day(&app.downloads, stats.local_day(unix), |t| stats.local_day(t)),
        ),
    ]
}
