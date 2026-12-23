//! The main window: owns the engine handle, polls it, and lays out the
//! title bar, sidebar, download list and status bar.

use std::time::{Duration, Instant};

use gpui_kit::component::input::{InputEvent, InputState};
use gpui_kit::component::{ActiveTheme as _, WindowExt as _, h_flex, notification::Notification, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use rustium_cast::CastServer;
use rustium_engine::{
    DownloadDetails, DownloadId, DownloadSnapshot, DownloadState, Engine, FileKind, NetworkId, NetworkInfo,
};

use crate::details::{self, DetailsTab};
use crate::{add_dialog, dashboard, limits, list, open_torrent, premium, sidebar, speed_log, speed_test, status_bar, stream_picker, theme, toolbar, tour};

actions!(rustium, [PasteLink, NewDownload, OpenTorrent, ToggleTheme, PauseAll, ResumeAll, FocusSearch]);

pub const CONTEXT: &str = "RustiumDownloader";

/// Every shortcut, with its keys spelled out per system: ⌘ on a Mac, Ctrl
/// elsewhere (`KeyBinding::new` cannot resolve "secondary-" and panics on it
/// at start-up). Settings branch: the list itself is `shortcuts::ALL`, where
/// each entry also carries the label and group the tooltips and the shortcuts
/// sheet show. Add new shortcuts there.
pub const SHORTCUTS: &[crate::shortcuts::Shortcut] = crate::shortcuts::ALL;

pub fn bind_keys(cx: &mut App) {
    crate::shortcuts::bind(cx);
    // Just ask: the bar's own keys (arrows, Enter, Esc).
    crate::ask::bind_keys(cx);
}

/// Which downloads the list shows.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Filter {
    All,
    Active,
    Completed,
    Kind(FileKind),
}

impl Filter {
    pub fn title(self) -> String {
        match self {
            Filter::All => t!("filter-all"),
            Filter::Active => t!("filter-active"),
            Filter::Completed => t!("filter-completed"),
            Filter::Kind(kind) => theme::kind_label(kind),
        }
    }

    pub fn matches(self, d: &DownloadSnapshot) -> bool {
        match self {
            Filter::All => true,
            Filter::Active => is_active(&d.state),
            Filter::Completed => d.state == DownloadState::Completed,
            Filter::Kind(kind) => d.kind == kind,
        }
    }
}

/// A link Rustium Downloader can download: web links and torrent magnet links.
pub fn is_link(text: &str) -> bool {
    let text = text.trim();
    text.starts_with("http://") || text.starts_with("https://") || text.starts_with("magnet:?")
}

/// Files a TV or phone browser can play or show.
pub fn streamable(kind: FileKind) -> bool {
    matches!(kind, FileKind::Video | FileKind::Music | FileKind::Image)
}

pub fn is_active(state: &DownloadState) -> bool {
    matches!(
        state,
        DownloadState::Queued | DownloadState::Connecting | DownloadState::Downloading
    )
}

pub struct RustiumApp {
    pub engine: Engine,
    pub downloads: Vec<DownloadSnapshot>,
    pub networks: Vec<NetworkInfo>,
    pub filter: Filter,
    pub dash: dashboard::Dashboard,
    pub search: Entity<InputState>,
    pub link_input: Entity<InputState>,
    pub query: String,
    /// Home-network sharing, started the first time something is streamed.
    pub cast: Option<CastServer>,
    /// The download shown in the details panel, and its latest details.
    pub selected: Option<DownloadId>,
    pub details: Option<DownloadDetails>,
    pub details_tab: DetailsTab,
    /// Stream mode: the list is a picker for what to stream.
    pub stream_select: bool,
    /// Downloads ticked in stream mode.
    pub stream_pick: Vec<DownloadId>,
    /// The guided tour's current step, while it is showing.
    pub tour: Option<usize>,
    /// Where the parts the tour points at were drawn.
    pub tour_targets: tour::Targets,
    /// The speed limits dialog's fields.
    pub limits: limits::Form,
    /// [video] The Add dialog's video part: the looked-up link and the choices made.
    #[cfg(feature = "video-sites")]
    pub video_form: Entity<crate::video_add::VideoForm>,
    /// Just ask: the command bar and its voice.
    pub ask: crate::ask::Ask,
    /// The speed test page.
    pub speed: speed_test::Page,
    /// Every download's speed over time, for its graph.
    pub speed_log: speed_log::SpeedLog,
    /// The light or dark tint last given to the window glass; cleared when
    /// Windows changes it, so the next frame sets it again.
    material_dark: Option<bool>,
    focus: FocusHandle,
    _poll: Task<()>,
    _subscriptions: Vec<Subscription>,
}

impl RustiumApp {
    pub fn new(engine: Engine, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let search = cx.new(|cx| InputState::new(window, cx).placeholder(t!("app-search-placeholder")));
        let link_input = cx.new(|cx| {
            InputState::new(window, cx).placeholder(t!("app-link-placeholder"))
        });
        let search_sub = cx.subscribe_in(&search, window, |this, state, event, _, cx| {
            if matches!(event, InputEvent::Change) {
                this.query = state.read(cx).value().to_string().to_lowercase();
                // Results show in the list.
                this.dash.open &= this.query.is_empty();
                this.speed.open &= this.query.is_empty();
                cx.notify();
            }
        });
        // Enter in the link field reaches the Add dialog's confirm handler,
        // which starts the download, so the field needs no handler of its own.
        // Windows re-tints the glass when the system theme changes; set it
        // back to the app's own theme on the next frame.
        let appearance_sub = cx.observe_window_appearance(window, |this, _, cx| {
            this.material_dark = None;
            cx.notify();
        });
        let poll = cx.spawn(async move |this, cx| loop {
            cx.background_executor().timer(Duration::from_millis(250)).await;
            let alive = this.update(cx, |this, cx| this.refresh(cx));
            if alive.is_err() {
                break;
            }
        });
        let downloads = engine.snapshot();
        let networks = engine.networks();
        // [video] The link field drives the video look-up; yt-dlp is checked once a day.
        #[cfg(feature = "video-sites")]
        let (video_form, video_sub) = {
            let form = cx.new(|_| crate::video_add::VideoForm::new(engine.clone()));
            let sub = cx.subscribe(&link_input, |this: &mut Self, state, event: &InputEvent, cx| {
                if matches!(event, InputEvent::Change) {
                    let link = state.read(cx).value().to_string();
                    this.video_form.update(cx, |form, cx| form.link_changed(&link, cx));
                }
            });
            engine.check_video_tools(false);
            (form, sub)
        };
        #[allow(unused_mut)]
        let mut subscriptions = vec![search_sub, appearance_sub];
        #[cfg(feature = "video-sites")]
        subscriptions.push(video_sub);
        // Just ask: the bar, and its test switches once the window is up.
        let ask = crate::ask::Ask::new(window, cx);
        cx.defer_in(window, crate::ask::test_switches);
        Self {
            engine,
            downloads,
            networks,
            filter: Filter::All,
            dash: dashboard::Dashboard::new(),
            search,
            link_input,
            query: String::new(),
            cast: None,
            selected: None,
            details: None,
            details_tab: DetailsTab::Overview,
            stream_select: false,
            stream_pick: Vec::new(),
            tour: tour::first_run().then_some(0),
            tour_targets: Default::default(),
            limits: limits::Form::new(window, cx),
            #[cfg(feature = "video-sites")]
            video_form,
            ask,
            speed: speed_test::Page::new(),
            speed_log: speed_log::SpeedLog::new(Some(crate::data_dir().join(speed_log::FILE))),
            material_dark: None,
            focus: cx.focus_handle(),
            _poll: poll,
            _subscriptions: subscriptions,
        }
    }

    pub fn focus_handle(&self) -> &FocusHandle {
        &self.focus
    }

    /// Downloads for the current filter and search text. Stream mode shows
    /// everything that can be streamed, whatever the filter.
    pub fn visible(&self) -> Vec<&DownloadSnapshot> {
        self.downloads
            .iter()
            .filter(|d| if self.stream_select { stream_picker::can_stream(d) } else { self.filter.matches(d) })
            .filter(|d| self.query.is_empty() || d.file_name.to_lowercase().contains(&self.query))
            .collect()
    }

    pub fn count(&self, filter: Filter) -> usize {
        self.downloads.iter().filter(|d| filter.matches(d)).count()
    }

    pub fn network_index(&self, id: &NetworkId) -> usize {
        self.networks.iter().position(|n| &n.id == id).unwrap_or(0)
    }

    pub fn total_speed(&self) -> u64 {
        self.engine.total_speed_bps()
    }

    /// What torrents are sending to other peers right now.
    pub fn total_upload(&self) -> u64 {
        self.engine.total_upload_bps()
    }

    pub fn set_filter(&mut self, filter: Filter, cx: &mut Context<Self>) {
        // Anything in the sidebar leaves stream mode.
        stream_picker::leave(&mut self.stream_select, &mut self.stream_pick);
        self.filter = filter;
        self.dash.open = false;
        self.speed.open = false;
        cx.notify();
    }

    pub fn open_dashboard(&mut self, cx: &mut Context<Self>) {
        stream_picker::leave(&mut self.stream_select, &mut self.stream_pick);
        self.dash.open = true;
        self.speed.open = false;
        cx.notify();
    }

    /// Whether the dashboard is on screen. Stream mode and the guided tour
    /// both work with the list, so they bring it back while they last.
    pub fn on_dashboard(&self) -> bool {
        self.dash.open && !self.speed.open && !self.stream_select && self.tour.is_none()
    }

    /// Start a download from a typed or pasted link. Returns true when it was accepted.
    pub fn start_download(&mut self, url: &str, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let url = url.trim();
        if url.is_empty() {
            return false;
        }
        let _busy = crate::watchdog::doing("adding a download"); // [steady]
        match self.engine.add(url) {
            Ok(_) => {
                self.downloads = self.engine.snapshot();
                self.set_filter(Filter::All, cx);
                true
            }
            Err(err) => {
                window.push_notification(
                    Notification::warning(err.to_string()).title(t!("app-link-failed-title")),
                    cx,
                );
                false
            }
        }
    }

    pub fn pause(&mut self, id: DownloadId, cx: &mut Context<Self>) {
        self.engine.pause(id);
        self.refresh(cx);
    }

    pub fn resume(&mut self, id: DownloadId, cx: &mut Context<Self>) {
        self.engine.resume(id);
        self.refresh(cx);
    }

    pub fn remove(&mut self, id: DownloadId, delete_file: bool, cx: &mut Context<Self>) {
        self.engine.remove(id, delete_file);
        self.refresh(cx);
    }

    /// Turn a network on or off. The last one stays on, so downloads always
    /// have a way out.
    pub fn set_network_enabled(&mut self, id: &NetworkId, enabled: bool, window: &mut Window, cx: &mut Context<Self>) {
        let others_on = self.networks.iter().any(|n| &n.id != id && n.enabled);
        if !enabled && !others_on {
            window.push_notification(
                Notification::info(t!("app-only-network"))
                    .title(t!("app-only-network-title")),
                cx,
            );
            cx.notify();
            return;
        }
        self.engine.set_network_enabled(id, enabled);
        self.refresh(cx);
    }

    /// Stop sharing on the home network and tell TVs Rustium is gone.
    pub fn stop_sharing(&mut self, cx: &mut Context<Self>) {
        if let Some(cast) = self.cast.take() {
            let _busy = crate::watchdog::doing("stopping TV and phone sharing"); // [steady]
            cast.shutdown();
        }
        cx.notify();
    }

    /// Show a download in the details panel, or hide the panel when it is
    /// already showing that download.
    pub fn select(&mut self, id: DownloadId, cx: &mut Context<Self>) {
        if self.selected == Some(id) {
            self.close_details(cx);
            return;
        }
        self.selected = Some(id);
        self.details_tab = DetailsTab::Overview;
        self.refresh(cx);
    }

    pub fn close_details(&mut self, cx: &mut Context<Self>) {
        self.selected = None;
        self.details = None;
        cx.notify();
    }

    pub fn set_details_tab(&mut self, tab: DetailsTab, cx: &mut Context<Self>) {
        self.details_tab = tab;
        cx.notify();
    }

    pub(crate) fn refresh(&mut self, cx: &mut Context<Self>) {
        let _busy = crate::watchdog::doing("reading the download list"); // [steady]
        self.downloads = self.engine.snapshot();
        self.networks = self.engine.networks();
        self.dash.sample(&self.downloads, self.engine.total_speed_bps(), self.engine.total_upload_bps());
        self.speed_log.sample(dashboard::unix_now(), Instant::now(), &self.downloads, &self.networks);
        self.details = self.selected.and_then(|id| self.engine.details(id));
        if self.details.is_none() {
            // The selected download was removed.
            self.selected = None;
        }
        cx.notify();
    }

    fn on_paste_link(&mut self, _: &PasteLink, window: &mut Window, cx: &mut Context<Self>) {
        let text = {
            let _busy = crate::watchdog::doing("reading the clipboard"); // [steady]
            cx.read_from_clipboard().and_then(|item| item.text()).unwrap_or_default()
        };
        let links: Vec<&str> = text
            .split_whitespace()
            .filter(|w| is_link(w))
            .collect();
        // [video] Video links open the Add dialog, so their quality can be chosen.
        #[cfg(feature = "video-sites")]
        if crate::video_add::paste(self, &links, window, cx) {
            return;
        }
        if links.is_empty() {
            window.push_notification(
                Notification::info(crate::menus::native_keys(&t!("app-no-link")))
                    .title(t!("app-no-link-title")),
                cx,
            );
            return;
        }
        for link in links {
            self.start_download(link, window, cx);
        }
    }

    fn on_new_download(&mut self, _: &NewDownload, window: &mut Window, cx: &mut Context<Self>) {
        add_dialog::open(self, window, cx);
    }

    fn on_open_torrent(&mut self, _: &OpenTorrent, window: &mut Window, cx: &mut Context<Self>) {
        open_torrent::pick(window, cx);
    }

    fn on_toggle_theme(&mut self, _: &ToggleTheme, _: &mut Window, cx: &mut Context<Self>) {
        theme::toggle(cx);
    }

    fn on_pause_all(&mut self, _: &PauseAll, _: &mut Window, cx: &mut Context<Self>) {
        self.engine.pause_all();
        self.refresh(cx);
    }

    fn on_resume_all(&mut self, _: &ResumeAll, _: &mut Window, cx: &mut Context<Self>) {
        self.engine.resume_all();
        self.refresh(cx);
    }

    fn on_focus_search(&mut self, _: &FocusSearch, window: &mut Window, cx: &mut Context<Self>) {
        self.search.update(cx, |state, cx| state.focus(window, cx));
    }
}

impl Drop for RustiumApp {
    fn drop(&mut self) {
        // Closing: written here, so nothing is lost when the process ends.
        self.speed_log.save_now(&self.downloads);
        // Tell TVs on the network that the media server is going away.
        if let Some(cast) = &self.cast {
            cast.shutdown();
        }
    }
}

impl Focusable for RustiumApp {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl Render for RustiumApp {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        crate::settings::main_window_tick(self, window, cx); // settings branch
        let dark = cx.theme().is_dark();
        if self.material_dark != Some(dark) {
            premium::apply_material(window, dark);
            self.material_dark = Some(dark);
        }
        let theme = cx.theme();
        v_flex()
            .id("rustium")
            .key_context(CONTEXT)
            .track_focus(&self.focus)
            .on_action(cx.listener(Self::on_paste_link))
            .on_action(cx.listener(Self::on_new_download))
            .on_action(cx.listener(Self::on_open_torrent))
            // .torrent files dropped anywhere on the window start downloading;
            // the window takes a faint accent tint while they're held over it.
            .drag_over::<ExternalPaths>({
                let accent = cx.theme().primary;
                move |style, _, _, _| style.bg(accent.opacity(0.10))
            })
            .on_drop(cx.listener(|this, paths: &ExternalPaths, window, cx| {
                open_torrent::add(this, paths.paths(), window, cx);
            }))
            .on_action(cx.listener(Self::on_toggle_theme))
            .on_action(cx.listener(Self::on_pause_all))
            .on_action(cx.listener(Self::on_resume_all))
            .on_action(cx.listener(Self::on_focus_search))
            // Settings branch: the keys from shortcuts.rs the code above does not handle.
            .map(|this| crate::key_actions::listen(this, cx))
            // Just ask: Ctrl+K opens the command bar.
            .on_action(cx.listener(crate::ask::on_open))
            .relative()
            .size_full()
            .bg(premium::on_glass(theme.background, dark))
            .text_color(theme.foreground)
            .child(toolbar::render(self, window, cx))
            .child(
                h_flex()
                    .flex_1()
                    .min_h_0()
                    .items_stretch()
                    .child(sidebar::render(self, window, cx))
                    .child(
                        premium::layer(v_flex().flex_1().min_w_0().h_full(), cx)
                            .map(|this| {
                                if self.on_speed_test() {
                                    this.child(speed_test::render(self, window, cx))
                                } else if self.on_dashboard() {
                                    this.child(dashboard::render(self, window, cx))
                                } else {
                                    this.child(list::render(self, window, cx))
                                }
                            })
                            .when(self.stream_select, |this| this.child(stream_picker::action_bar(self, cx)))
                            .when(self.selected.is_some() && !self.stream_select && self.on_list(), |this| {
                                this.child(details::render(self, window, cx))
                            })
                            .when(!self.networks.is_empty() || !self.downloads.is_empty(), |this| {
                                this.child(status_bar::render(self, window, cx))
                            }),
                    ),
            )
            .when_some(self.tour, |this, step| this.child(tour::render(self, step, window, cx)))
            // Just ask: the command bar over everything.
            .when(self.ask.open, |this| this.child(crate::ask::render(self, window, cx)))
    }
}
