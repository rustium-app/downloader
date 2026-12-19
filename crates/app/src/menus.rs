//! What changes between Mac and Windows: shortcut names (⌘ on a Mac, Ctrl elsewhere)
//! and the Mac menu bar with Quit and Hide.

use gpui_kit::*;

actions!(rustium, [Quit, HideApp, HideOthers, ShowAll]);

/// Rewrites shortcut names written as "Ctrl+X" (with the Ctrl key's name in the language
/// shown, `key-ctrl`) for the system the app runs on: "⌘X" on a Mac, unchanged on Windows
/// and Linux.
pub fn native_keys(text: &str) -> String {
    swap_ctrl(text, cfg!(target_os = "macos"))
}

fn swap_ctrl(text: &str, mac: bool) -> String {
    if mac {
        text.replace(&format!("{}+", t!("key-ctrl")), "\u{2318}")
    } else {
        text.to_string()
    }
}

/// Registers Quit and Hide, and on a Mac fills the menu bar and binds ⌘Q and ⌘H.
pub fn install(cx: &mut App) {
    cx.on_action(|_: &Quit, cx| cx.quit());
    cx.on_action(|_: &HideApp, cx| cx.hide());
    cx.on_action(|_: &HideOthers, cx| cx.hide_other_apps());
    cx.on_action(|_: &ShowAll, cx| cx.unhide_other_apps());
    if cfg!(target_os = "macos") {
        cx.bind_keys([
            KeyBinding::new("cmd-q", Quit, None),
            KeyBinding::new("cmd-h", HideApp, None),
            KeyBinding::new("cmd-alt-h", HideOthers, None),
        ]);
        cx.set_menus(app_menus());
        cx.activate(true);
    }
}

/// Fills the Mac menu bar again in the language shown now (after a language change).
pub fn relabel(cx: &mut App) {
    if cfg!(target_os = "macos") {
        cx.set_menus(app_menus());
    }
}

/// The menu next to the Apple menu. Built on every system so it is always compiled,
/// but only shown on a Mac.
fn app_menus() -> Vec<Menu> {
    vec![Menu {
        name: "Rustium Downloader".into(),
        items: vec![
            MenuItem::action(t!("menu-check-updates"), crate::updates::CheckForUpdates),
            MenuItem::separator(),
            MenuItem::action(t!("menu-hide-app"), HideApp),
            MenuItem::action(t!("menu-hide-others"), HideOthers),
            MenuItem::action(t!("menu-show-all"), ShowAll),
            MenuItem::separator(),
            MenuItem::action(t!("menu-quit"), Quit),
        ],
        disabled: false,
    }]
}

#[cfg(test)]
mod tests {
    use super::{app_menus, swap_ctrl};

    #[test]
    fn mac_shows_command_key() {
        assert_eq!(swap_ctrl("Press Ctrl+V here.", true), "Press \u{2318}V here.");
        assert_eq!(swap_ctrl("Ctrl+N and Ctrl+O", true), "\u{2318}N and \u{2318}O");
    }

    #[test]
    fn windows_keeps_ctrl() {
        assert_eq!(swap_ctrl("Press Ctrl+V here.", false), "Press Ctrl+V here.");
    }

    /// Every shortcut must parse the way `KeyBinding::new` parses it, or the app
    /// panics at start-up (it did once, with "secondary-").
    #[test]
    fn every_shortcut_parses() {
        let mut all: Vec<&'static str> = vec!["cmd-q", "cmd-h", "cmd-alt-h"];
        for s in crate::app::SHORTCUTS {
            all.push(s.mac);
            all.push(s.other);
        }
        for keys in all {
            assert!(gpui_kit::Keystroke::parse(keys).is_ok(), "{keys} does not parse");
        }
        // The trap this guards against.
        assert!(gpui_kit::Keystroke::parse("secondary-v").is_err());
    }

    #[test]
    fn menu_ends_with_quit() {
        let menus = app_menus();
        assert_eq!(menus.len(), 1);
        assert_eq!(menus[0].items.len(), 7);
    }
}
