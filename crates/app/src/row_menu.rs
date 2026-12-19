//! The right-click menu of a download row: what a torrent client offers, kept to what
//! matters, and only what fits the download's state.

use gpui_kit::assets::IconName;
use gpui_kit::component::menu::{PopupMenu, PopupMenuItem};
use gpui_kit::component::notification::Notification;
use gpui_kit::component::{ActiveTheme as _, Icon, WindowExt as _, h_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use rustium_engine::{DownloadId, DownloadSnapshot, DownloadState, Source, SpeedLimits, CONNECTION_CHOICES};

use crate::app::RustiumApp;
use crate::icons::{self, Glyph};
use crate::{format, limits, remove_dialog};

/// Speed limit choices in the menu, bytes per second. The dialog takes any number.
const PRESETS: [u64; 6] = [250_000, 500_000, 1_000_000, 2_000_000, 5_000_000, 10_000_000];

type AppRef = WeakEntity<RustiumApp>;

/// Width of the menu's icon column, and the gap after it.
const SLOT: f32 = 16.;
const GAP: f32 = 4.;

/// A menu row with Rustium's coloured icon and its words. The menu's own icon
/// column only takes one-colour icons, so the row keeps that column empty
/// and draws its icon into it; the words line up with the submenus' words.
fn item(label: impl Into<SharedString>, glyph: Glyph, danger: bool) -> PopupMenuItem {
    keyed(label, glyph, danger, None)
}

/// A menu row that also shows its shortcut at the right (settings branch).
fn keyed(label: impl Into<SharedString>, glyph: Glyph, danger: bool, key: Option<crate::shortcuts::Id>) -> PopupMenuItem {
    let label = label.into();
    let key = key.map(crate::shortcuts::key);
    PopupMenuItem::element(move |_, cx| {
        let (red, muted) = (cx.theme().danger, cx.theme().muted_foreground);
        h_flex()
            .w_full()
            .gap(px(GAP))
            .child(icons::sized(glyph, SLOT, cx).ml(px(-(SLOT + GAP))))
            .child(div().flex_1().when(danger, |this| this.text_color(red)).child(label.clone()))
            .when_some(key.clone(), |this, key| this.child(div().pl(px(16.)).text_xs().text_color(muted).child(key)))
    })
    .icon(Icon::empty().size(px(SLOT)))
}

/// A menu entry that runs `f` on the app.
fn entry(
    label: impl Into<SharedString>,
    glyph: Glyph,
    app: &AppRef,
    f: impl Fn(&mut RustiumApp, &mut Window, &mut Context<RustiumApp>) + 'static,
) -> PopupMenuItem {
    entry_keyed(label, glyph, None, app, f)
}

/// `entry` with its shortcut shown (settings branch).
fn entry_keyed(
    label: impl Into<SharedString>,
    glyph: Glyph,
    key: Option<crate::shortcuts::Id>,
    app: &AppRef,
    f: impl Fn(&mut RustiumApp, &mut Window, &mut Context<RustiumApp>) + 'static,
) -> PopupMenuItem {
    let app = app.clone();
    keyed(label, glyph, false, key).on_click(move |_, window, cx| {
        let _ = app.update(cx, |this, cx| f(this, window, cx));
    })
}

pub fn build(
    menu: PopupMenu,
    app: &AppRef,
    d: &DownloadSnapshot,
    default_connections: u8,
    window: &mut Window,
    cx: &mut Context<PopupMenu>,
) -> PopupMenu {
    let id = d.id;
    let torrent = d.source == Source::Torrent;
    let done = d.state == DownloadState::Completed;
    let running = matches!(d.state, DownloadState::Connecting | DownloadState::Downloading);
    let failed = matches!(d.state, DownloadState::Failed(_));
    let mut menu = menu.min_w(px(230.));

    // Start and stop.
    if done {
        let path = d.path.clone();
        menu = menu.item(keyed(t!("rowmenu-open"), Glyph::Open, false, Some(crate::shortcuts::Id::Open)).on_click(move |_, _, cx| {
            cx.open_with_system(&path);
        }));
    } else if running || d.state == DownloadState::Queued {
        menu = menu.item(entry_keyed(t!("rowmenu-pause"), Glyph::Pause, Some(crate::shortcuts::Id::Toggle), app, move |this, _, cx| this.pause(id, cx)));
    } else {
        let (label, icon) = if failed { (t!("rowmenu-retry"), Glyph::Retry) } else { (t!("rowmenu-resume"), Glyph::Play) };
        menu = menu.item(entry_keyed(label, icon, Some(crate::shortcuts::Id::Toggle), app, move |this, _, cx| this.resume(id, cx)));
    }
    if !done && !running {
        menu = menu.item(entry(t!("rowmenu-force-start"), Glyph::Force, app, move |this, _, cx| this.force_start(id, cx)));
    }
    if torrent && !done {
        if running {
            menu = menu.item(entry(t!("rowmenu-reconnect"), Glyph::Reconnect, app, move |this, _, cx| {
                this.reconnect(id, cx);
            }));
        }
        menu = menu.item(entry(t!("rowmenu-recheck"), Glyph::Recheck, app, move |this, _, cx| {
            this.recheck(id, cx);
        }));
    }

    // Speed and connections.
    if !done {
        menu = menu.separator();
        menu = limit_menu(menu, IconName::ArrowDown, app, d, true, window, cx);
        if torrent {
            menu = limit_menu(menu, IconName::ArrowUp, app, d, false, window, cx);
        } else if d.source == Source::Http {
            // [video] Video downloads use one connection on one network: nothing to choose.
            menu = connections_menu(menu, app, d, default_connections, window, cx);
        }
    }

    // The file and its link.
    menu = menu.separator();
    let (file, folder) = (d.path.clone(), d.path.parent().map(|p| p.to_path_buf()).unwrap_or_default());
    menu = menu.item(keyed(t!("rowmenu-reveal"), Glyph::Folder, false, Some(crate::shortcuts::Id::Reveal)).on_click(move |_, _, cx| {
        cx.reveal_path(if file.exists() { &file } else { &folder });
    }));
    let copy = if torrent { t!("rowmenu-copy-magnet") } else { t!("rowmenu-copy-link") };
    menu = menu.item(entry(copy, Glyph::Link, app, move |this, window, cx| this.copy_link(id, window, cx)));
    menu = menu.item(entry(t!("rowmenu-details"), Glyph::Info, app, move |this, _, cx| this.show_details(id, cx)));

    // Removing.
    menu = menu.separator();
    if done {
        menu = menu.item(entry_keyed(t!("rowmenu-remove-from-list"), Glyph::Close, Some(crate::shortcuts::Id::Remove), app, move |this, _, cx| this.remove(id, false, cx)));
        let name = d.file_name.clone();
        let app = app.clone();
        menu = menu.item(item(t!("rowmenu-remove-delete"), Glyph::Trash, true).on_click(move |_, window, cx| {
            let _ = app.update(cx, |_, cx| remove_dialog::open(id, name.clone(), window, cx));
        }));
    } else {
        let app = app.clone();
        menu = menu.item(keyed(t!("rowmenu-remove"), Glyph::Trash, true, Some(crate::shortcuts::Id::Remove)).on_click(move |_, _, cx| {
            let _ = app.update(cx, |this, cx| this.remove(id, false, cx));
        }));
    }
    menu
}

/// "Download limit" or "Upload limit": no limit, a few common speeds, or any number.
#[allow(clippy::too_many_arguments)]
fn limit_menu(
    menu: PopupMenu,
    icon: IconName,
    app: &AppRef,
    d: &DownloadSnapshot,
    download: bool,
    window: &mut Window,
    cx: &mut Context<PopupMenu>,
) -> PopupMenu {
    let (id, app) = (d.id, app.clone());
    let (down, up) = (d.down_limit_bps, d.up_limit_bps);
    let current = if download { down } else { up };
    let title = match (download, current) {
        (true, 0) => t!("rowmenu-download-limit"),
        (false, 0) => t!("rowmenu-upload-limit"),
        (true, _) => t!("rowmenu-download-limit-set", limit = format::limit(current)),
        (false, _) => t!("rowmenu-upload-limit-set", limit = format::limit(current)),
    };
    // The two limit arrows stay plain lines.
    menu.submenu_with_icon(Some(Icon::new(icon).size(px(SLOT))), title, window, cx, move |menu, _, _| {
        let set = |bps: u64| {
            let limits = if download {
                SpeedLimits { down_bps: bps, up_bps: up }
            } else {
                SpeedLimits { down_bps: down, up_bps: bps }
            };
            move |this: &mut RustiumApp, _: &mut Window, cx: &mut Context<RustiumApp>| this.set_limits(id, limits, cx)
        };
        let mut menu = menu.item(
            PopupMenuItem::new(t!("rowmenu-no-limit")).checked(current == 0).on_click({
                let (app, f) = (app.clone(), set(0));
                move |_, window, cx| {
                    let _ = app.update(cx, |this, cx| f(this, window, cx));
                }
            }),
        );
        for bps in PRESETS {
            let (app, f) = (app.clone(), set(bps));
            menu = menu.item(PopupMenuItem::new(format::limit(bps)).checked(current == bps).on_click(
                move |_, window, cx| {
                    let _ = app.update(cx, |this, cx| f(this, window, cx));
                },
            ));
        }
        let app = app.clone();
        menu.separator().item(PopupMenuItem::new(t!("rowmenu-set-number")).on_click(move |_, window, cx| {
            let _ = app.update(cx, |this, cx| limits::open(this, limits::Target::One(id), window, cx));
        }))
    })
}

/// "Connections": how many parts a web download is fetched in at once.
fn connections_menu(
    menu: PopupMenu,
    app: &AppRef,
    d: &DownloadSnapshot,
    default_connections: u8,
    window: &mut Window,
    cx: &mut Context<PopupMenu>,
) -> PopupMenu {
    let (id, app, current) = (d.id, app.clone(), d.connections_limit);
    let title = match current {
        Some(n) => t!("rowmenu-connections-set", number = n),
        None => t!("rowmenu-connections"),
    };
    menu.submenu_with_icon(Some(icons::mono_connections().size(px(SLOT))), title, window, cx, move |menu, _, _| {
        let choose = |choice: Option<u8>, label: String| {
            let app = app.clone();
            PopupMenuItem::new(label).checked(current == choice).on_click(move |_, _, cx| {
                let _ = app.update(cx, |this, cx| this.set_connections(id, choice, cx));
            })
        };
        let mut menu = menu.item(choose(None, t!("rowmenu-connections-auto", count = default_connections)));
        for n in CONNECTION_CHOICES {
            menu = menu.item(choose(Some(n), n.to_string()));
        }
        menu
    })
}

impl RustiumApp {
    pub fn force_start(&mut self, id: DownloadId, cx: &mut Context<Self>) {
        self.engine.force_start(id);
        self.refresh(cx);
    }

    pub fn reconnect(&mut self, id: DownloadId, cx: &mut Context<Self>) {
        self.engine.reconnect(id);
        self.refresh(cx);
    }

    pub fn recheck(&mut self, id: DownloadId, cx: &mut Context<Self>) {
        self.engine.recheck(id);
        self.refresh(cx);
    }

    pub fn set_limits(&mut self, id: DownloadId, limits: SpeedLimits, cx: &mut Context<Self>) {
        self.engine.set_limits(id, limits);
        self.refresh(cx);
    }

    pub fn set_connections(&mut self, id: DownloadId, connections: Option<u8>, cx: &mut Context<Self>) {
        self.engine.set_connections(id, connections);
        self.refresh(cx);
    }

    /// Opens the details panel on a download (leaves it open if it already shows it).
    pub fn show_details(&mut self, id: DownloadId, cx: &mut Context<Self>) {
        if self.selected != Some(id) {
            self.select(id, cx);
        }
    }

    /// Puts a download's link on the clipboard: the web address, or a magnet link.
    pub fn copy_link(&mut self, id: DownloadId, window: &mut Window, cx: &mut Context<Self>) {
        let Some(d) = self.downloads.iter().find(|d| d.id == id) else { return };
        let link = match d.source {
            Source::Torrent => self.engine.details(id).and_then(|x| x.magnet).unwrap_or_else(|| d.url.clone()),
            Source::Http => d.url.clone(),
            #[cfg(feature = "video-sites")]
            Source::Video => d.url.clone(),
        };
        cx.write_to_clipboard(ClipboardItem::new_string(link));
        window.push_notification(Notification::success(t!("rowmenu-link-copied")), cx);
    }
}
