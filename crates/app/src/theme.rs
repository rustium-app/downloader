//! Rustium Downloader's theme layer: registers the Mac-style light and dark themes and
//! maps file kinds and networks to the palette. Raw colours live only in
//! assets/rustium-theme.json; everything here reads semantic theme tokens.

use gpui_kit::component::{ActiveTheme as _, Theme, ThemeMode, ThemeRegistry};
use gpui_kit::{App, Hsla, Window};
use rustium_engine::{FileKind, NetworkKind};

use crate::icons::Glyph;

const THEME_JSON: &str = include_str!("../assets/rustium-theme.json");

/// Load the Rustium themes and follow the system light or dark setting.
pub fn install(window: Option<&mut Window>, cx: &mut App) {
    if let Err(err) = ThemeRegistry::global_mut(cx).load_themes_from_str(THEME_JSON) {
        eprintln!("rustium-downloader: theme failed to load: {err}");
        return;
    }
    let themes = ThemeRegistry::global(cx).themes().clone();
    let light = themes.get("Rustium Light").cloned();
    let dark = themes.get("Rustium Dark").cloned();
    Theme::update(cx, |theme| {
        if let Some(light) = light {
            theme.light_theme = light;
        }
        if let Some(dark) = dark {
            theme.dark_theme = dark;
        }
    });
    Theme::sync_system_appearance(window, cx);
}

pub fn toggle(cx: &mut App) {
    let next = if cx.theme().is_dark() {
        ThemeMode::Light
    } else {
        ThemeMode::Dark
    };
    Theme::change(next, None, cx);
}

/// Strong and soft colour for a file kind: icon tint and tile background.
pub fn kind_colors(kind: FileKind, cx: &App) -> (Hsla, Hsla) {
    let t = cx.theme();
    match kind {
        FileKind::Video => (t.magenta, t.magenta_light),
        FileKind::Music => (t.red, t.red_light),
        FileKind::Document => (t.blue, t.blue_light),
        FileKind::Archive => (t.yellow, t.yellow_light),
        FileKind::Program => (t.green, t.green_light),
        FileKind::Image => (t.cyan, t.cyan_light),
        FileKind::Other => (t.muted_foreground, t.muted),
    }
}

pub fn kind_icon(kind: FileKind) -> Glyph {
    match kind {
        FileKind::Video => Glyph::Videos,
        FileKind::Music => Glyph::Music,
        FileKind::Document => Glyph::Documents,
        FileKind::Archive => Glyph::Archives,
        FileKind::Program => Glyph::Programs,
        FileKind::Image => Glyph::Images,
        FileKind::Other => Glyph::File,
    }
}

pub fn kind_label(kind: FileKind) -> String {
    match kind {
        FileKind::Video => t!("kind-videos"),
        FileKind::Music => t!("kind-music"),
        FileKind::Document => t!("kind-documents"),
        FileKind::Archive => t!("kind-archives"),
        FileKind::Program => t!("kind-programs"),
        FileKind::Image => t!("kind-images"),
        FileKind::Other => t!("kind-other"),
    }
}

pub fn network_icon(kind: NetworkKind) -> Glyph {
    match kind {
        NetworkKind::WiFi => Glyph::Wifi,
        NetworkKind::Ethernet => Glyph::Ethernet,
        NetworkKind::Phone => Glyph::Phone,
        NetworkKind::Other => Glyph::Globe,
    }
}

/// Each network gets its own colour, used in its progress segment, status
/// dot and chips, so you can see which connection carries what.
pub fn network_color(index: usize, cx: &App) -> Hsla {
    let t = cx.theme();
    match index % 5 {
        0 => t.chart_1,
        1 => t.chart_2,
        2 => t.chart_3,
        3 => t.chart_4,
        _ => t.chart_5,
    }
}
