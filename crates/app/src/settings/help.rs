//! The short help pages in Settings > Help and tour: one per feature, a few
//! steps each. Plain words; "Ctrl+" becomes "⌘" on a Mac when shown.

use crate::icons::Glyph;

/// One guide. Its words are message ids in locales/en/main.ftl (`help-...`);
/// `say` gives them in the language shown now.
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
        title: "help-add-title",
        line: "help-add-line",
        glyph: Glyph::Plus,
        steps: &["help-add-step-1", "help-add-step-2", "help-add-step-3", "help-add-step-4"],
        video_sites: false,
    },
    HelpPage {
        title: "help-pause-title",
        line: "help-pause-line",
        glyph: Glyph::Pause,
        steps: &["help-pause-step-1", "help-pause-step-2", "help-pause-step-3"],
        video_sites: false,
    },
    HelpPage {
        title: "help-networks-title",
        line: "help-networks-line",
        glyph: Glyph::Connections,
        steps: &["help-networks-step-1", "help-networks-step-2", "help-networks-step-3", "help-networks-step-4"],
        video_sites: false,
    },
    HelpPage {
        title: "help-tv-title",
        line: "help-tv-line",
        glyph: Glyph::Tv,
        steps: &["help-tv-step-1", "help-tv-step-2", "help-tv-step-3", "help-tv-step-4"],
        video_sites: false,
    },
    HelpPage {
        title: "help-torrents-title",
        line: "help-torrents-line",
        glyph: Glyph::Magnet,
        steps: &["help-torrents-step-1", "help-torrents-step-2", "help-torrents-step-3"],
        video_sites: false,
    },
    HelpPage {
        title: "help-limits-title",
        line: "help-limits-line",
        glyph: Glyph::Speed,
        steps: &["help-limits-step-1", "help-limits-step-2"],
        video_sites: false,
    },
    HelpPage {
        title: "help-dashboard-title",
        line: "help-dashboard-line",
        glyph: Glyph::Dashboard,
        steps: &["help-dashboard-step-1", "help-dashboard-step-2"],
        video_sites: false,
    },
    HelpPage {
        title: "help-extension-title",
        line: "help-extension-line",
        glyph: Glyph::Globe,
        steps: &["help-extension-step-1", "help-extension-step-2", "help-extension-step-3"],
        video_sites: false,
    },
    HelpPage {
        title: "help-video-title",
        line: "help-video-line",
        glyph: Glyph::Videos,
        steps: &["help-video-step-1", "help-video-step-2", "help-video-step-3"],
        video_sites: true,
    },
    HelpPage {
        title: "help-keys-title",
        line: "help-keys-line",
        glyph: Glyph::Code,
        steps: &["help-keys-step-1", "help-keys-step-2"],
        video_sites: false,
    },
];

/// A guide's words (`title`, `line` or a step) in the language shown now.
pub fn say(id: &str) -> String {
    crate::i18n::text(id, None)
}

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
            for id in std::iter::once(p.title).chain(std::iter::once(p.line)).chain(p.steps.iter().copied()) {
                assert!(crate::i18n::english_has(id), "missing from locales/en/main.ftl: {id}");
                let text = super::say(id);
                assert!(!text.contains('\u{2014}') && !text.contains('\u{2013}'), "no dashes: {text}");
            }
        }
    }
}
