//! Every keyboard shortcut in one list: what it does, its key and where it
//! works. Key bindings, button tooltips, the shortcuts sheet (Ctrl+/) and
//! Settings > Shortcuts all read this list, so a key changes in one place.
//!
//! Each key is spelled out for the Mac and for Windows and Linux: "cmd-" on a
//! Mac, "ctrl-" elsewhere, never "secondary-" (`KeyBinding::new` cannot
//! resolve it and the app panics at start-up). "ctrl-shift-p" shows as
//! "Ctrl+Shift+P", "cmd-shift-p" as "⇧⌘P". `app::SHORTCUTS` is this list.

use std::cell::Cell;

use gpui_kit::component::kbd::Kbd;
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::*;
use rustium_engine::DownloadId;

use crate::app::{CONTEXT, FocusSearch, NewDownload, OpenTorrent, PasteLink, PauseAll, ResumeAll, ToggleTheme};

actions!(
    rustium_keys,
    [
        OpenSettings,
        ShowShortcuts,
        StreamMode,
        SpeedLimits,
        TakeTour,
        ShowDashboard,
        ShowSpeedTest,
        ShowAll,
        ShowActive,
        ShowCompleted,
        ShowVideos,
        ShowMusic,
        ShowDocuments,
        ShowArchives,
        ShowPrograms,
        ShowImages,
        ToggleSelected,
        OpenSelected,
        RevealSelected,
        RemoveSelected,
        StreamSelected,
        Back,
        TabOverview,
        TabFlow,
        TabFiles,
        TabTrackers,
        RangeHours,
        RangeDays,
        TourNext,
        TourBack,
        Network1,
        Network2,
        Network3,
        Network4,
        Network5,
    ]
);

/// Where a shortcut works, as the sheet groups them.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Group {
    Downloads,
    Selected,
    View,
    Window,
    Dialogs,
}

impl Group {
    pub const ALL: [Group; 5] = [Group::Downloads, Group::Selected, Group::View, Group::Window, Group::Dialogs];

    pub fn title(self) -> &'static str {
        match self {
            Group::Downloads => "Downloads",
            Group::Selected => "The download under the pointer or the one you picked",
            Group::View => "Moving around",
            Group::Window => "Window and app",
            Group::Dialogs => "Dialogs, the tour and stream mode",
        }
    }
}

/// Names for the shortcuts, used to ask for a tooltip or a key.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Id {
    AddLink,
    Ask,
    Paste,
    OpenTorrent,
    PauseAll,
    ResumeAll,
    SpeedLimits,
    StreamMode,
    Toggle,
    Open,
    Reveal,
    Remove,
    Stream,
    TabOverview,
    TabFlow,
    TabFiles,
    TabTrackers,
    Dashboard,
    SpeedTest,
    All,
    Active,
    Completed,
    Videos,
    Music,
    Documents,
    Archives,
    Programs,
    Images,
    Search,
    Range24h,
    Range7d,
    Network(u8),
    Theme,
    Settings,
    Shortcuts,
    Tour,
    Back,
    Confirm,
    Cancel,
    TourNext,
    TourBack,
    StartStream,
    MacQuit,
    MacHide,
    CloseSettings,
    WinMinimise,
    WinMaximise,
    WinClose,
}

/// One shortcut.
#[derive(Clone, Copy, Debug)]
pub struct Shortcut {
    pub id: Id,
    pub label: &'static str,
    /// The key on a Mac.
    pub mac: &'static str,
    /// The key on Windows and Linux.
    pub other: &'static str,
    pub group: Group,
    /// Bound here. Otherwise the key belongs to a dialog or the system and is
    /// only listed.
    pub bound: bool,
}

/// A shortcut handled here, with its (Mac, Windows and Linux) keys.
const fn s(id: Id, label: &'static str, (mac, other): (&'static str, &'static str), group: Group) -> Shortcut {
    Shortcut { id, label, mac, other, group, bound: true }
}

/// Keys that dialogs, the tour picker and the system handle themselves.
const fn listed(id: Id, label: &'static str, (mac, other): (&'static str, &'static str), group: Group) -> Shortcut {
    Shortcut { id, label, mac, other, group, bound: false }
}

/// The same key on every system.
const fn same(keys: &'static str) -> (&'static str, &'static str) {
    (keys, keys)
}

pub const ALL: &[Shortcut] = &[
    s(Id::AddLink, "Add link", ("cmd-n", "ctrl-n"), Group::Downloads),
    s(Id::Paste, "Paste link", ("cmd-v", "ctrl-v"), Group::Downloads),
    s(Id::OpenTorrent, "Open .torrent file", ("cmd-o", "ctrl-o"), Group::Downloads),
    s(Id::PauseAll, "Pause all", ("cmd-shift-p", "ctrl-shift-p"), Group::Downloads),
    s(Id::ResumeAll, "Resume all", ("cmd-shift-r", "ctrl-shift-r"), Group::Downloads),
    s(Id::SpeedLimits, "Speed limits", ("cmd-l", "ctrl-l"), Group::Downloads),
    s(Id::StreamMode, "Watch on TV or phone", ("cmd-t", "ctrl-t"), Group::Downloads),
    s(Id::Ask, "Just ask", ("cmd-k", "ctrl-k"), Group::Downloads),
    s(Id::Toggle, "Pause or resume", ("cmd-p", "ctrl-p"), Group::Selected),
    s(Id::Open, "Open", ("cmd-enter", "ctrl-enter"), Group::Selected),
    s(Id::Reveal, "Show in folder", ("cmd-shift-f", "ctrl-shift-f"), Group::Selected),
    s(Id::Remove, "Remove from list", ("cmd-backspace", "delete"), Group::Selected),
    s(Id::Stream, "Stream to TV or phone", ("cmd-shift-t", "ctrl-shift-t"), Group::Selected),
    s(Id::TabOverview, "Details: Overview", same("alt-1"), Group::Selected),
    s(Id::TabFlow, "Details: Flow", same("alt-2"), Group::Selected),
    s(Id::TabFiles, "Details: Files", same("alt-3"), Group::Selected),
    s(Id::TabTrackers, "Details: Trackers", same("alt-4"), Group::Selected),
    s(Id::Dashboard, "Dashboard", ("cmd-0", "ctrl-0"), Group::View),
    s(Id::SpeedTest, "Speed test", ("cmd-shift-s", "ctrl-shift-s"), Group::View),
    s(Id::All, "All downloads", ("cmd-1", "ctrl-1"), Group::View),
    s(Id::Active, "Downloading", ("cmd-2", "ctrl-2"), Group::View),
    s(Id::Completed, "Completed", ("cmd-3", "ctrl-3"), Group::View),
    s(Id::Videos, "Videos", ("cmd-4", "ctrl-4"), Group::View),
    s(Id::Music, "Music", ("cmd-5", "ctrl-5"), Group::View),
    s(Id::Documents, "Documents", ("cmd-6", "ctrl-6"), Group::View),
    s(Id::Archives, "Archives", ("cmd-7", "ctrl-7"), Group::View),
    s(Id::Programs, "Programs", ("cmd-8", "ctrl-8"), Group::View),
    s(Id::Images, "Images", ("cmd-9", "ctrl-9"), Group::View),
    s(Id::Search, "Search", ("cmd-f", "ctrl-f"), Group::View),
    s(Id::Range24h, "Dashboard: last 24 hours", same("alt-h"), Group::View),
    s(Id::Range7d, "Dashboard: last 7 days", same("alt-d"), Group::View),
    s(Id::Network(1), "Network 1 on or off", ("cmd-alt-1", "ctrl-alt-1"), Group::View),
    s(Id::Network(2), "Network 2 on or off", ("cmd-alt-2", "ctrl-alt-2"), Group::View),
    s(Id::Network(3), "Network 3 on or off", ("cmd-alt-3", "ctrl-alt-3"), Group::View),
    s(Id::Network(4), "Network 4 on or off", ("cmd-alt-4", "ctrl-alt-4"), Group::View),
    s(Id::Network(5), "Network 5 on or off", ("cmd-alt-5", "ctrl-alt-5"), Group::View),
    s(Id::Back, "Close details, leave stream mode or the tour", same("escape"), Group::Window),
    s(Id::Theme, "Light or dark", ("cmd-shift-l", "ctrl-shift-l"), Group::Window),
    s(Id::Settings, "Settings", ("cmd-,", "ctrl-,"), Group::Window),
    s(Id::Shortcuts, "Keyboard shortcuts", ("cmd-/", "ctrl-/"), Group::Window),
    s(Id::Tour, "Take the tour", same("f1"), Group::Window),
    listed(Id::CloseSettings, "Close Settings", ("cmd-w", "ctrl-w"), Group::Window),
    listed(Id::MacHide, "Hide Rustium Downloader (Mac)", same("cmd-h"), Group::Window),
    listed(Id::MacQuit, "Quit Rustium Downloader (Mac)", same("cmd-q"), Group::Window),
    listed(Id::WinMinimise, "Minimise the window", same("win-down"), Group::Window),
    listed(Id::WinMaximise, "Maximise the window", same("win-up"), Group::Window),
    listed(Id::WinClose, "Close the window", same("alt-f4"), Group::Window),
    listed(Id::Confirm, "Confirm a dialog", same("enter"), Group::Dialogs),
    listed(Id::Cancel, "Cancel a dialog", same("escape"), Group::Dialogs),
    s(Id::TourNext, "Tour: next", same("right"), Group::Dialogs),
    s(Id::TourBack, "Tour: back", same("left"), Group::Dialogs),
    listed(Id::StartStream, "Stream mode: start streaming", ("cmd-enter", "ctrl-enter"), Group::Dialogs),
];

impl Shortcut {
    /// The key for the system the app runs on, in GPUI's notation.
    pub fn native(&self) -> &'static str {
        if cfg!(target_os = "macos") { self.mac } else { self.other }
    }

    /// The key as people read it: "Ctrl+Shift+P", or "⇧⌘P" on a Mac.
    pub fn display(&self) -> String {
        display(self.native(), cfg!(target_os = "macos"))
    }

    /// Hidden from a sheet on this system (the Mac-only keys elsewhere).
    pub fn applies_here(&self) -> bool {
        match self.id {
            Id::MacHide | Id::MacQuit => cfg!(target_os = "macos"),
            // Windows' own keys for its caption buttons.
            Id::WinMinimise | Id::WinMaximise | Id::WinClose => cfg!(windows),
            _ => true,
        }
    }
}

/// Looks a shortcut up by its name.
pub fn get(id: Id) -> &'static Shortcut {
    ALL.iter().find(|s| s.id == id).expect("every shortcut name is in the list")
}

/// The key of a shortcut as people read it.
pub fn key(id: Id) -> String {
    get(id).display()
}

/// Writes a GPUI keystroke for people: "ctrl-shift-p" becomes "Ctrl+Shift+P"
/// and "cmd-shift-p" "⇧⌘P" (Apple's order: ⌃⌥⇧⌘). `mac` picks the style.
pub fn display(keys: &str, mac: bool) -> String {
    let (mut ctrl, mut alt, mut shift, mut cmd) = (false, false, false, false);
    let mut key = "";
    let parts: Vec<&str> = keys.split('-').collect();
    for (i, part) in parts.iter().enumerate() {
        let last = i + 1 == parts.len();
        match *part {
            "ctrl" if !last => ctrl = true,
            "alt" if !last => alt = true,
            "shift" if !last => shift = true,
            "cmd" | "super" | "win" if !last => cmd = true,
            other => key = other,
        }
    }
    let name = key_name(key, mac);
    if mac {
        let mut out = String::new();
        for (on, mark) in [(ctrl, "\u{2303}"), (alt, "\u{2325}"), (shift, "\u{21E7}"), (cmd, "\u{2318}")] {
            if on {
                out.push_str(mark);
            }
        }
        out.push_str(&name);
        out
    } else {
        let mut out: Vec<String> = Vec::new();
        for (on, word) in [(ctrl, "Ctrl"), (alt, "Alt"), (shift, "Shift"), (cmd, "Win")] {
            if on {
                out.push(word.to_string());
            }
        }
        out.push(name);
        out.join("+")
    }
}

fn key_name(key: &str, mac: bool) -> String {
    let named = match (key, mac) {
        ("escape", false) => "Esc",
        ("escape", true) => "\u{238B}",
        ("enter", false) => "Enter",
        ("enter", true) => "\u{21A9}",
        ("delete", false) => "Delete",
        ("delete", true) => "\u{2326}",
        ("backspace", false) => "Backspace",
        ("backspace", true) => "\u{232B}",
        ("left", false) => "Left",
        ("left", true) => "\u{2190}",
        ("right", false) => "Right",
        ("right", true) => "\u{2192}",
        ("space", _) => "Space",
        _ => "",
    };
    if !named.is_empty() {
        return named.to_string();
    }
    if key.len() > 1 && key.starts_with('f') && key[1..].chars().all(|c| c.is_ascii_digit()) {
        return key.to_uppercase();
    }
    let mut chars = key.chars();
    match chars.next() {
        Some(first) => first.to_uppercase().chain(chars).collect(),
        None => String::new(),
    }
}

/// The action a bound shortcut runs.
fn action(id: Id) -> Option<Box<dyn Action>> {
    Some(match id {
        Id::AddLink => Box::new(NewDownload),
        Id::Ask => Box::new(crate::ask::OpenAsk),
        Id::Paste => Box::new(PasteLink),
        Id::OpenTorrent => Box::new(OpenTorrent),
        Id::PauseAll => Box::new(PauseAll),
        Id::ResumeAll => Box::new(ResumeAll),
        Id::SpeedLimits => Box::new(SpeedLimits),
        Id::StreamMode => Box::new(StreamMode),
        Id::Toggle => Box::new(ToggleSelected),
        Id::Open => Box::new(OpenSelected),
        Id::Reveal => Box::new(RevealSelected),
        Id::Remove => Box::new(RemoveSelected),
        Id::Stream => Box::new(StreamSelected),
        Id::TabOverview => Box::new(TabOverview),
        Id::TabFlow => Box::new(TabFlow),
        Id::TabFiles => Box::new(TabFiles),
        Id::TabTrackers => Box::new(TabTrackers),
        Id::Dashboard => Box::new(ShowDashboard),
        Id::SpeedTest => Box::new(ShowSpeedTest),
        Id::All => Box::new(ShowAll),
        Id::Active => Box::new(ShowActive),
        Id::Completed => Box::new(ShowCompleted),
        Id::Videos => Box::new(ShowVideos),
        Id::Music => Box::new(ShowMusic),
        Id::Documents => Box::new(ShowDocuments),
        Id::Archives => Box::new(ShowArchives),
        Id::Programs => Box::new(ShowPrograms),
        Id::Images => Box::new(ShowImages),
        Id::Search => Box::new(FocusSearch),
        Id::Range24h => Box::new(RangeHours),
        Id::Range7d => Box::new(RangeDays),
        Id::Network(1) => Box::new(Network1),
        Id::Network(2) => Box::new(Network2),
        Id::Network(3) => Box::new(Network3),
        Id::Network(4) => Box::new(Network4),
        Id::Network(5) => Box::new(Network5),
        Id::Back => Box::new(Back),
        Id::Theme => Box::new(ToggleTheme),
        Id::Settings => Box::new(OpenSettings),
        Id::Shortcuts => Box::new(ShowShortcuts),
        Id::Tour => Box::new(TakeTour),
        Id::TourNext => Box::new(TourNext),
        Id::TourBack => Box::new(TourBack),
        _ => return None,
    })
}

/// The key context of the Add link dialog's body, where Ctrl+O also works.
pub const ADD_DIALOG: &str = "RustiumAddDialog";

/// Binds every shortcut the app handles. They work while the main window
/// has the keyboard; Settings and Ctrl+/ also work from the Settings window.
pub fn bind(cx: &mut App) {
    let context = KeyBindingContextPredicate::parse(CONTEXT).ok().map(std::rc::Rc::new);
    let bindings: Vec<KeyBinding> = crate::app::SHORTCUTS
        .iter()
        .filter(|s| s.bound)
        .filter_map(|s| action(s.id).map(|a| KeyBinding::load(s.native(), a, context.clone(), false, None, cx)))
        .filter_map(|binding| binding.map_err(|err| eprintln!("rustium-downloader: a shortcut did not load: {err}")).ok())
        .collect();
    cx.bind_keys(bindings);
    // The Settings window answers these itself; the Add link dialog opens
    // .torrent files with the same key as the main window.
    cx.bind_keys([
        KeyBinding::new(get(Id::OpenTorrent).native(), OpenTorrent, Some(ADD_DIALOG)),
        KeyBinding::new(get(Id::Settings).native(), OpenSettings, Some(crate::settings::CONTEXT)),
        KeyBinding::new(get(Id::Shortcuts).native(), ShowShortcuts, Some(crate::settings::CONTEXT)),
        KeyBinding::new(get(Id::CloseSettings).native(), crate::settings::CloseSettings, Some(crate::settings::CONTEXT)),
        KeyBinding::new("escape", crate::settings::CloseSettings, Some(crate::settings::CONTEXT)),
    ]);
}

/// A tooltip with the shortcut's label and key.
pub fn tooltip(id: Id) -> impl Fn(&mut Window, &mut App) -> AnyView + 'static {
    let s = get(id);
    labelled(s.label, id)
}

/// A tooltip with words of its own and the key of a shortcut, for a button
/// whose label says more than the list does ("Try again" for Resume).
pub fn labelled(label: impl Into<SharedString>, id: Id) -> impl Fn(&mut Window, &mut App) -> AnyView + 'static {
    let label: SharedString = label.into();
    let keys = key(id);
    move |window, cx| Tooltip::new(label.clone()).key_binding(Some(Kbd::label(keys.clone()))).build(window, cx)
}

thread_local! {
    /// The download row under the pointer: shortcuts for one download act on
    /// it first, then on the one shown in the details panel.
    static HOVERED: Cell<Option<DownloadId>> = const { Cell::new(None) };
}

/// Called by a download row as the pointer enters or leaves it.
pub fn hover_row(id: DownloadId, hovered: bool) {
    HOVERED.with(|h| {
        if hovered {
            h.set(Some(id));
        } else if h.get() == Some(id) {
            h.set(None);
        }
    });
}

pub fn hovered_row() -> Option<DownloadId> {
    HOVERED.with(Cell::get)
}

#[cfg(test)]
mod tests {
    // Named imports: a glob would bring in gpui's own `test` macro.
    use super::{action, display, key, Id, ALL};

    #[test]
    fn keys_read_well_on_windows() {
        assert_eq!(display("ctrl-shift-p", false), "Ctrl+Shift+P");
        assert_eq!(display("ctrl-,", false), "Ctrl+,");
        assert_eq!(display("ctrl-/", false), "Ctrl+/");
        assert_eq!(display("f1", false), "F1");
        assert_eq!(display("escape", false), "Esc");
        assert_eq!(display("ctrl-alt-1", false), "Ctrl+Alt+1");
        assert_eq!(display("delete", false), "Delete");
        assert_eq!(display("win-down", false), "Win+Down");
        assert_eq!(display("alt-f4", false), "Alt+F4");
    }

    #[test]
    fn keys_read_well_on_a_mac() {
        assert_eq!(display("cmd-shift-p", true), "\u{21E7}\u{2318}P");
        assert_eq!(display("cmd-,", true), "\u{2318},");
        assert_eq!(display("alt-1", true), "\u{2325}1");
        assert_eq!(display("cmd-backspace", true), "\u{2318}\u{232B}");
    }

    #[test]
    fn keys_are_spelled_per_system() {
        // The Mac's own Hide and Quit have no Windows key.
        for s in ALL.iter().filter(|s| !matches!(s.id, Id::MacHide | Id::MacQuit)) {
            assert!(!s.mac.contains("secondary") && !s.other.contains("secondary"), "{:?}: no secondary-", s.id);
            assert!(!s.other.contains("cmd-"), "{:?}: Windows and Linux use ctrl", s.id);
            assert!(!s.mac.contains("ctrl-"), "{:?}: a Mac uses cmd", s.id);
        }
    }

    #[test]
    fn no_key_is_used_twice() {
        let bound: Vec<&str> = ALL.iter().filter(|s| s.bound).map(|s| s.native()).collect();
        for (i, k) in bound.iter().enumerate() {
            assert!(!bound[i + 1..].contains(k), "{k} is bound twice");
        }
    }

    #[test]
    fn every_bound_shortcut_has_an_action() {
        for s in ALL.iter().filter(|s| s.bound) {
            assert!(action(s.id).is_some(), "{:?} has no action", s.id);
        }
    }

    #[test]
    fn labels_are_plain() {
        for s in ALL {
            assert!(!s.label.contains('\u{2014}') && !s.label.contains('\u{2013}'), "no dashes: {}", s.label);
            assert!(!s.label.ends_with('.'), "no full stops: {}", s.label);
        }
    }

    #[test]
    fn the_example_from_the_brief() {
        assert_eq!(key(Id::PauseAll), if cfg!(target_os = "macos") { "\u{21E7}\u{2318}P" } else { "Ctrl+Shift+P" });
    }
}
