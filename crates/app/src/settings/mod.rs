//! The Settings window: a list of sections on the left, the chosen page on
//! the right. Every change is saved at once (`prefs::update`) and applies
//! while the app runs. Opened with Ctrl+, (⌘, on a Mac), the toolbar's
//! sliders tile, or at a section from elsewhere (`open`).
//!
//! Test switch: RUSTIUM_OPEN_SETTINGS=<section> opens it on start, at that
//! section ("general", "downloads", ..., "about"); see `Section::slug`.

pub mod browsers;
mod help;
pub mod language;
mod page_about;
mod page_downloads;
mod page_general;
mod page_help;
mod page_networks;
mod page_shortcuts;
mod page_system;
pub mod prefs;
pub mod system;
mod ui;
pub mod updates;

use std::time::Duration;

use gpui_kit::component::input::InputState;
use gpui_kit::component::{ActiveTheme as _, StyledExt as _, TitleBar, h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use crate::app::RustiumApp;
use crate::icons::{self, Glyph};
use crate::shortcuts::{OpenSettings, ShowShortcuts};
use crate::{palette, premium, toolbar};

pub const CONTEXT: &str = "RustiumSettings";

actions!(rustium_settings, [CloseSettings]);

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Section {
    General,
    Downloads,
    Networks,
    Browser,
    #[cfg(feature = "video-sites")]
    VideoSites,
    Torrents,
    Sharing,
    Shortcuts,
    Help,
    Updates,
    About,
}

impl Section {
    pub const ALL: &'static [Section] = &[
        Section::General,
        Section::Downloads,
        Section::Networks,
        Section::Browser,
        #[cfg(feature = "video-sites")]
        Section::VideoSites,
        Section::Torrents,
        Section::Sharing,
        Section::Shortcuts,
        Section::Help,
        Section::Updates,
        Section::About,
    ];

    pub fn title(self) -> String {
        match self {
            Section::General => t!("settings-section-general"),
            Section::Downloads => t!("settings-section-downloads"),
            Section::Networks => t!("settings-section-networks"),
            Section::Browser => t!("settings-section-browser"),
            #[cfg(feature = "video-sites")]
            Section::VideoSites => t!("settings-section-video-sites"),
            Section::Torrents => t!("settings-section-torrents"),
            Section::Sharing => t!("settings-section-sharing"),
            Section::Shortcuts => t!("settings-section-shortcuts"),
            Section::Help => t!("settings-section-help"),
            Section::Updates => t!("settings-section-updates"),
            Section::About => t!("settings-section-about"),
        }
    }

    fn glyph(self) -> Glyph {
        match self {
            Section::General => Glyph::Control,
            Section::Downloads => Glyph::Download,
            Section::Networks => Glyph::Connections,
            Section::Browser => Glyph::Globe,
            #[cfg(feature = "video-sites")]
            Section::VideoSites => Glyph::Videos,
            Section::Torrents => Glyph::Magnet,
            Section::Sharing => Glyph::Screens,
            Section::Shortcuts => Glyph::Code,
            Section::Help => Glyph::Help,
            Section::Updates => Glyph::Recheck,
            Section::About => Glyph::Info,
        }
    }

    /// The section's name in RUSTIUM_OPEN_SETTINGS and in screenshots.
    pub fn slug(self) -> &'static str {
        match self {
            Section::General => "general",
            Section::Downloads => "downloads",
            Section::Networks => "networks",
            Section::Browser => "browser",
            #[cfg(feature = "video-sites")]
            Section::VideoSites => "video",
            Section::Torrents => "torrents",
            Section::Sharing => "sharing",
            Section::Shortcuts => "shortcuts",
            Section::Help => "help",
            Section::Updates => "updates",
            Section::About => "about",
        }
    }

    pub fn from_slug(slug: &str) -> Option<Section> {
        Section::ALL.iter().copied().find(|s| s.slug().eq_ignore_ascii_case(slug.trim()))
    }
}

/// What the last update check found, for the Updates page.
#[derive(Clone, Debug, Default)]
pub enum Check {
    #[default]
    Idle,
    Running,
    Done(Result<updates::Found, String>),
}

pub struct SettingsWindow {
    pub section: Section,
    /// The main window and its view, for the tour and the network list.
    pub main: WeakEntity<RustiumApp>,
    pub main_window: AnyWindowHandle,
    pub shortcut_search: Entity<InputState>,
    /// The language the kept words were last set in (`crate::i18n::epoch`).
    language_epoch: u64,
    pub share_name: Entity<InputState>,
    /// Help and tour: the help page open, if any.
    pub help_page: Option<usize>,
    pub check: Check,
    /// About: the third-party list is open.
    pub notices_open: bool,
    material_dark: Option<bool>,
    focus: FocusHandle,
    _poll: Task<()>,
    _subscriptions: Vec<Subscription>,
}

/// The open Settings window, so a second Ctrl+, brings it forward.
struct Open(Option<(AnyWindowHandle, WeakEntity<SettingsWindow>)>);
impl Global for Open {}

/// Opens Settings (at `section`, if given), or brings it forward when it is open.
pub fn open(app: &mut RustiumApp, section: Option<Section>, window: &mut Window, cx: &mut Context<RustiumApp>) {
    let _ = app;
    let main = cx.entity().downgrade();
    let main_window = window.window_handle();
    if let Some((handle, view)) = cx.try_global::<Open>().and_then(|o| o.0.clone()) {
        let shown = handle.update(cx, |_, window, cx| {
            if let (Some(section), Some(view)) = (section, view.upgrade()) {
                view.update(cx, |this, cx| this.go(section, cx));
            }
            window.activate_window();
        });
        if shown.is_ok() {
            return;
        }
    }
    let hidden = crate::offscreen::on() || crate::integrations::offscreen();
    let options = WindowOptions {
        window_bounds: Some(WindowBounds::centered(None, size(px(920.), px(640.)), cx)),
        window_min_size: Some(size(px(760.), px(520.))),
        window_background: if premium::glass() {
            WindowBackgroundAppearance::MicaBackdrop
        } else {
            WindowBackgroundAppearance::Opaque
        },
        titlebar: Some(toolbar::titlebar_options()),
        // Test switches: like the main window, open hidden and unfocused, then off the screen.
        show: !hidden,
        focus: !hidden,
        ..TitleBar::window_options()
    };
    let section = section.unwrap_or(Section::General);
    let task = gpui_kit::open_window(options, cx, move |window, cx| {
        window.set_window_title(&t!("settings-window-title"));
        let view = cx.new(|cx| SettingsWindow::new(section, main, main_window, window, cx));
        view.read(cx).focus.clone().focus(window, cx);
        if hidden {
            crate::offscreen::show(window);
        }
        view
    });
    cx.spawn(async move |_, cx| {
        if let Ok((handle, view)) = task.await {
            cx.update(|cx| cx.set_global(Open(Some((handle, view.downgrade())))));
        }
    })
    .detach();
}

/// Whether the only window left is Settings: then the app should quit, as
/// it does when its main window closes.
pub fn only_settings_left(cx: &App) -> bool {
    let windows = cx.windows();
    let settings = cx.try_global::<Open>().and_then(|o| o.0.as_ref().map(|(h, _)| h.window_id()));
    windows.len() == 1 && settings == Some(windows[0].window_id())
}

/// Called each time the main window draws: notifications, the one-network
/// rule, and the test switch that opens Settings on start.
pub fn main_window_tick(app: &mut RustiumApp, window: &mut Window, cx: &mut Context<RustiumApp>) {
    system::tick(app, window, cx);
    relabel_main(app, window, cx);
    thread_local! {
        static OPENED: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    }
    if OPENED.with(|o| o.replace(true)) {
        return;
    }
    check_for_updates(window, cx);
    if let Some(section) = std::env::var("RUSTIUM_OPEN_SETTINGS").ok().and_then(|s| Section::from_slug(&s)) {
        let view = cx.entity();
        window.defer(cx, move |window, cx| view.update(cx, |app, cx| open(app, Some(section), window, cx)));
    }
}

/// After a language change, the words the main window keeps (its search and link field
/// placeholders, the Mac menu bar) are set again; everything else is drawn fresh anyway.
fn relabel_main(app: &mut RustiumApp, window: &mut Window, cx: &mut Context<RustiumApp>) {
    thread_local! {
        static SEEN: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
    }
    let now = crate::i18n::epoch();
    if SEEN.with(|s| s.replace(now)) == now {
        return;
    }
    app.search.update(cx, |state, cx| state.set_placeholder(t!("app-search-placeholder"), window, cx));
    app.link_input.update(cx, |state, cx| state.set_placeholder(t!("app-link-placeholder"), window, cx));
    crate::menus::relabel(cx);
}

/// "Check by itself": once a day, at start, ask for a newer version and say
/// so in the corner. Test runs (RUSTIUM_DATA_DIR) never check.
fn check_for_updates(window: &mut Window, cx: &mut Context<RustiumApp>) {
    let u = &prefs::get(cx).updates;
    let due = crate::dashboard::unix_now().saturating_sub(u.last_check) > 24 * 3600;
    if !u.automatic || !due || std::env::var_os("RUSTIUM_DATA_DIR").is_some() {
        return;
    }
    let task = cx.background_executor().spawn(async { updates::check() });
    cx.spawn_in(window, async move |_, cx| {
        let result = task.await;
        cx.update(|window, cx| {
            prefs::update(cx, |p| p.updates.last_check = crate::dashboard::unix_now());
            if let Ok(updates::Found::Newer { version, .. }) = result {
                use gpui_kit::component::WindowExt as _;
                let note = gpui_kit::component::notification::Notification::info(t!("updates-ready", version = version.as_str()))
                    .title(t!("updates-ready-title"));
                window.push_notification(note, cx);
            }
        })
        .ok();
    })
    .detach();
}

impl SettingsWindow {
    fn new(section: Section, main: WeakEntity<RustiumApp>, main_window: AnyWindowHandle, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let shortcut_search = cx.new(|cx| InputState::new(window, cx).placeholder(t!("settings-shortcuts-search")));
        let prefs = prefs::get(cx).clone();
        let share_name = cx.new(|cx| {
            InputState::new(window, cx).placeholder(rustium_cast::CastConfig::default().server_name).default_value(prefs.sharing.name.clone())
        });
        let search_sub = cx.subscribe(&shortcut_search, |_, _, _: &gpui_kit::component::input::InputEvent, cx| cx.notify());
        let name_sub = cx.subscribe(&share_name, |_, state, event: &gpui_kit::component::input::InputEvent, cx| {
            if matches!(event, gpui_kit::component::input::InputEvent::Change) {
                let name = state.read(cx).value().trim().to_string();
                prefs::update(cx, |p| p.sharing.name = name);
            }
        });
        // Network speeds and the browser list stay current while it is open.
        let poll = cx.spawn(async move |this, cx| loop {
            cx.background_executor().timer(Duration::from_millis(1000)).await;
            if this.update(cx, |_, cx| cx.notify()).is_err() {
                break;
            }
        });
        SettingsWindow {
            section,
            main,
            main_window,
            shortcut_search,
            language_epoch: crate::i18n::epoch(),
            share_name,
            help_page: None,
            check: Check::Idle,
            notices_open: false,
            material_dark: None,
            focus: cx.focus_handle(),
            _poll: poll,
            _subscriptions: vec![search_sub, name_sub],
        }
    }

    pub fn go(&mut self, section: Section, cx: &mut Context<Self>) {
        self.section = section;
        self.help_page = None;
        cx.notify();
    }

    /// Runs something on the main window's view and brings that window forward.
    pub fn with_main(&self, cx: &mut Context<Self>, f: impl FnOnce(&mut RustiumApp, &mut Window, &mut Context<RustiumApp>) + 'static) {
        let main = self.main.clone();
        self.main_window
            .update(cx, move |_, window, cx| {
                window.activate_window();
                if let Some(main) = main.upgrade() {
                    main.update(cx, |app, cx| f(app, window, cx));
                }
            })
            .ok();
    }

    fn nav(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let t = cx.theme();
        let (fg, muted, accent) = (t.foreground, t.muted_foreground, t.sidebar_accent);
        let (sidebar_bg, sidebar_edge) = (t.sidebar, t.sidebar_border);
        let glass = premium::glass();
        let ramp = palette::download_ramp();
        v_flex()
            .id("settings-nav")
            .w(px(212.))
            .h_full()
            .flex_shrink_0()
            .px(px(10.))
            .py(px(10.))
            .gap(px(2.))
            .overflow_y_scroll()
            .when(!glass, |this| this.bg(sidebar_bg).border_r_1().border_color(sidebar_edge))
            .children(Section::ALL.iter().map(|&section| {
                let on = section == self.section;
                h_flex()
                    .id(section.slug())
                    .relative()
                    .h(px(32.))
                    .px(px(10.))
                    .gap(px(10.))
                    .rounded(px(8.))
                    .text_size(px(13.))
                    .cursor_pointer()
                    .text_color(if on { fg } else { fg.opacity(0.86) })
                    .when(on, |this| {
                        this.bg(accent).font_medium().child(
                            // A thin thread of light marks the open page.
                            div()
                                .absolute()
                                .left(px(0.))
                                .top(px(8.))
                                .w(px(2.))
                                .h(px(16.))
                                .rounded_full()
                                .bg(linear_gradient(180., linear_color_stop(ramp[0], 0.), linear_color_stop(ramp[4], 1.))),
                        )
                    })
                    .when(!on, |this| this.hover(move |s| s.bg(accent.opacity(0.7))))
                    .on_click(cx.listener(move |this, _, _, cx| this.go(section, cx)))
                    .child(icons::sized(section.glyph(), 16., cx))
                    .child(section.title())
            }))
            .child(div().flex_1())
            .child(
                div()
                    .px(px(10.))
                    .py(px(8.))
                    .text_size(px(11.))
                    .text_color(muted)
                    .child(t!("settings-version", version = updates::current())),
            )
    }

    fn title_bar(&self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        TitleBar::new()
            .window_controls(cfg!(target_os = "linux"))
            .h(px(40.))
            .when(cfg!(not(target_os = "macos")), |this| this.pl(px(14.)))
            .when(premium::glass(), |this| this.bg(transparent_black()).border_color(transparent_black()))
            .child(
                h_flex()
                    .w_full()
                    .h_full()
                    .justify_between()
                    .child(
                        h_flex()
                            .gap(px(8.))
                            .child(icons::sized(Glyph::Control, 18., cx))
                            .child(div().text_size(px(13.)).font_semibold().child(t!("settings-title"))),
                    )
                    .child(h_flex().h_full().child(premium::window_controls(window, cx))),
            )
    }

    fn page(&mut self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        match self.section {
            Section::General => page_general::render(self, window, cx),
            Section::Downloads => page_downloads::render(self, window, cx),
            Section::Networks => page_networks::render(self, window, cx),
            Section::Browser => page_system::browser(self, window, cx),
            #[cfg(feature = "video-sites")]
            Section::VideoSites => page_downloads::video(self, window, cx),
            Section::Torrents => page_system::torrents(self, window, cx),
            Section::Sharing => page_system::sharing(self, window, cx),
            Section::Shortcuts => page_shortcuts::render(self, window, cx),
            Section::Help => page_help::render(self, window, cx),
            Section::Updates => page_about::updates(self, window, cx),
            Section::About => page_about::render(self, window, cx),
        }
    }
}

impl Focusable for SettingsWindow {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl Render for SettingsWindow {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // A language change: the title and the search placeholder are kept, so set them again.
        let epoch = crate::i18n::epoch();
        if self.language_epoch != epoch {
            self.language_epoch = epoch;
            window.set_window_title(&t!("settings-window-title"));
            self.shortcut_search.update(cx, |state, cx| state.set_placeholder(t!("settings-shortcuts-search"), window, cx));
        }
        let t = cx.theme();
        let dark = t.is_dark();
        if self.material_dark != Some(dark) {
            premium::apply_material(window, dark);
            self.material_dark = Some(dark);
        }
        let page_bg = ui::page_color(cx);
        let (bg, fg) = (t.background, t.foreground);
        let page = self.page(window, cx);
        v_flex()
            .id("settings")
            .key_context(CONTEXT)
            .track_focus(&self.focus)
            .on_action(cx.listener(|_, _: &CloseSettings, window, _| window.remove_window()))
            .on_action(cx.listener(|_, _: &OpenSettings, window, _| window.activate_window()))
            .on_action(cx.listener(|this, _: &ShowShortcuts, _, cx| this.go(Section::Shortcuts, cx)))
            .size_full()
            .bg(premium::on_glass(bg, dark))
            .text_color(fg)
            .child(self.title_bar(window, cx))
            .child(
                h_flex()
                    .flex_1()
                    .min_h_0()
                    .items_stretch()
                    .child(self.nav(cx))
                    .child(
                        premium::layer(v_flex().flex_1().min_w_0().h_full(), cx).child(
                            div()
                                .id(("settings-page", self.section as usize))
                                .flex_1()
                                .min_h_0()
                                .bg(page_bg)
                                // The layer's rounded corner stays round under the page.
                                .when(premium::glass(), |this| this.rounded_tl(px(12.)))
                                .overflow_y_scroll()
                                .child(v_flex().w_full().max_w(px(760.)).px(px(28.)).py(px(24.)).gap(px(14.)).child(page)),
                        ),
                    ),
            )
    }
}
