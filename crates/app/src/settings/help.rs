//! The short help pages in Settings > Help and tour: one per feature, a few
//! steps each. Plain words; "Ctrl+" becomes "⌘" on a Mac when shown.

use crate::icons::Glyph;

pub struct HelpPage {
    pub title: &'static str,
    pub line: &'static str,
    pub glyph: Glyph,
    pub steps: &'static [&'static str],
    /// Only in editions built with video sites.
    pub video_sites: bool,
}

pub const PAGES: &[HelpPage] = &[
    HelpPage {
        title: "Add a download",
        line: "Links, pasted links and dropped files",
        glyph: Glyph::Plus,
        steps: &[
            "Copy a download link anywhere, then press Ctrl+V in the app. It starts at once.",
            "Or press the + tile (Ctrl+N), paste the link and press Download.",
            "Drop .torrent files onto the window, or open them with Ctrl+O.",
            "Finished files land in your Downloads folder. Settings > Downloads can give each kind a folder of its own.",
        ],
        video_sites: false,
    },
    HelpPage {
        title: "Pause, resume and retry",
        line: "Downloads pick up where they stopped",
        glyph: Glyph::Pause,
        steps: &[
            "Pause one download with its pause button, or press Ctrl+P while the pointer is over it.",
            "Pause all (Ctrl+Shift+P) and Resume all (Ctrl+Shift+R) sit in the title bar.",
            "A download that failed shows a retry button. Close Rustium any time: unfinished downloads come back paused.",
        ],
        video_sites: false,
    },
    HelpPage {
        title: "Every network at once",
        line: "Wi-Fi, Ethernet and a phone on one file",
        glyph: Glyph::Connections,
        steps: &[
            "Connect a second network: Ethernet, or your phone by USB tethering.",
            "Rustium finds it within a few seconds and splits each web download across all of them.",
            "Switch a network off in the sidebar, or turn Combine networks off in Settings > Networks to use one.",
            "The status bar shows each network's colour and speed.",
        ],
        video_sites: false,
    },
    HelpPage {
        title: "Watch on your TV or phone",
        line: "Stream finished videos, songs and photos",
        glyph: Glyph::Tv,
        steps: &[
            "Press the TV tile (Ctrl+T). The list shows what can be streamed.",
            "Tick a video or song, or up to 20 photos, and press Start streaming.",
            "Scan the QR code with your phone, or open the address in your TV's browser. Both need the same Wi-Fi.",
            "Press the TV tile again to stop sharing.",
        ],
        video_sites: false,
    },
    HelpPage {
        title: "Torrents",
        line: "Magnet links and .torrent files",
        glyph: Glyph::Magnet,
        steps: &[
            "Paste a magnet link like any other link, or open a .torrent file.",
            "Right-click a torrent to reconnect to its peers, check its data again or force it to start.",
            "The details panel shows its peers, files and trackers.",
        ],
        video_sites: false,
    },
    HelpPage {
        title: "Speed limits",
        line: "Leave room for everything else",
        glyph: Glyph::Speed,
        steps: &[
            "Press Speed limits in the status bar (Ctrl+L) to cap all downloads and uploads.",
            "Right-click one download to give it a limit of its own, or change how many connections it uses.",
        ],
        video_sites: false,
    },
    HelpPage {
        title: "The dashboard",
        line: "How much, how fast and from where",
        glyph: Glyph::Dashboard,
        steps: &[
            "Open it from the top of the sidebar (Ctrl+0).",
            "See overall progress, speed over the last minutes, and what you downloaded by day or by hour.",
        ],
        video_sites: false,
    },
    HelpPage {
        title: "The browser extension",
        line: "Right-click any link in your browser",
        glyph: Glyph::Globe,
        steps: &[
            "Add Rustium Downloader to your browser from its add-on store.",
            "Right-click a link, picture or video and choose Download with Rustium Downloader.",
            "If a browser stops connecting, press Repair in Settings > Browser.",
        ],
        video_sites: false,
    },
    HelpPage {
        title: "Videos from sites",
        line: "YouTube, Instagram, Facebook, TikTok and X",
        glyph: Glyph::Videos,
        steps: &[
            "Copy the page's link and paste it into Rustium.",
            "Pick a quality, or audio only. Settings > Video sites sets the usual choice.",
            "For a playlist, tick the videos you want.",
        ],
        video_sites: true,
    },
    HelpPage {
        title: "Keyboard shortcuts",
        line: "Every key, and where to find them",
        glyph: Glyph::Code,
        steps: &[
            "Hover any button to see what it does and its key.",
            "Press Ctrl+/ for the full list, or open Settings > Shortcuts and search it.",
        ],
        video_sites: false,
    },
];

/// The pages this edition shows.
pub fn pages() -> Vec<&'static HelpPage> {
    PAGES.iter().filter(|p| !p.video_sites || cfg!(feature = "video-sites")).collect()
}

#[cfg(test)]
mod tests {
    use super::PAGES;

    #[test]
    fn pages_read_well() {
        for p in PAGES {
            assert!(!p.steps.is_empty());
            for text in std::iter::once(p.title).chain(std::iter::once(p.line)).chain(p.steps.iter().copied()) {
                assert!(!text.contains('\u{2014}') && !text.contains('\u{2013}'), "no dashes: {text}");
            }
        }
    }
}
