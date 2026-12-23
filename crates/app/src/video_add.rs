//! The Add dialog's video part (video-sites builds only). A link from a video or social site
//! is looked up as soon as it is pasted; the dialog then shows its picture, title and length,
//! the quality and sound-only choices, subtitles, and for playlists and channels a checklist.
//! Links to other pages can be looked up on request.

use std::time::Duration;

use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::checkbox::Checkbox;
use gpui_kit::component::menu::{DropdownMenu as _, PopupMenuItem};
use gpui_kit::component::notification::Notification;
use gpui_kit::component::progress::Progress;
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::component::{ActiveTheme as _, Disableable as _, Sizable as _, StyledExt as _, WindowExt as _, h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use rustium_engine::{
    is_video_site, may_hold_video, needs_sign_in, site_label, CookieBrowser, Engine, ListItem, ProbeKind, Subtitles,
    UpdateStatus, VideoOptions, VideoProbe, VideoQuality, VideoRequest, VideoSetup,
};

/// A look-up error as the dialog shows it: a site that wants the user signed in is named, in
/// the app's language, with a pointer to the Sign-in choice under it.
fn shown_error(link: &str, error: &str) -> String {
    if needs_sign_in(error) {
        let site = site_label(link).unwrap_or_else(|| link.to_string());
        t!("video-needs-sign-in", site = site)
    } else {
        error.to_string()
    }
}

use crate::app::{Filter, RustiumApp};
use crate::icons::{self, Glyph};

/// A pause after typing before the link is looked up.
const LOOK_DELAY: Duration = Duration::from_millis(350);
/// Width of the labels in front of each row of choices.
const LABEL_W: f32 = 76.;

enum Look {
    Idle,
    /// A web page that may hold a video: offer to look.
    Offer,
    Looking,
    Found(VideoProbe),
    Failed(String),
    /// The one-time video setup comes first (yt-dlp, ffmpeg, Deno).
    Setup,
}

pub struct VideoForm {
    engine: Engine,
    link: String,
    look: Look,
    quality: VideoQuality,
    subtitles: Option<Subtitles>,
    /// Playlist items ticked, in list order.
    picked: Vec<bool>,
    _look: Option<Task<()>>,
    _poll: Option<Task<()>>,
    _setup: Option<Task<()>>,
}

/// "10:35" or "1:02:03".
fn clock(secs: u64) -> String {
    let (h, m, s) = (secs / 3600, (secs % 3600) / 60, secs % 60);
    if h > 0 { format!("{h}:{m:02}:{s:02}") } else { format!("{m}:{s:02}") }
}

impl VideoForm {
    pub fn new(engine: Engine) -> Self {
        Self {
            engine,
            link: String::new(),
            look: Look::Idle,
            quality: VideoQuality::Best,
            subtitles: None,
            picked: Vec::new(),
            _look: None,
            _poll: None,
            _setup: None,
        }
    }

    /// Clears the last look-up (the dialog opens fresh).
    pub fn forget(&mut self, cx: &mut Context<Self>) {
        self.link.clear();
        self.look = Look::Idle;
        self._look = None;
        cx.notify();
    }

    /// Follows the link field: video sites are looked up after a short pause.
    pub fn link_changed(&mut self, link: &str, cx: &mut Context<Self>) {
        let link = link.trim();
        if link == self.link {
            return;
        }
        self.link = link.to_string();
        self._look = None;
        if is_video_site(link) {
            self.look_up(true, cx);
        } else if may_hold_video(link) {
            self.look = Look::Offer;
        } else {
            self.look = Look::Idle;
        }
        cx.notify();
    }

    fn look_up(&mut self, wait: bool, cx: &mut Context<Self>) {
        // The tools come first: their size is shown, and nothing is fetched unasked.
        if self.engine.video_setup() != VideoSetup::Ready {
            self.look = Look::Setup;
            self.follow_setup(cx);
            return;
        }
        self.look = Look::Looking;
        let link = self.link.clone();
        let engine = self.engine.clone();
        self._look = Some(cx.spawn(async move |this, cx| {
            if wait {
                cx.background_executor().timer(LOOK_DELAY).await;
            }
            let result = engine.probe_video(&link).await;
            let _ = this.update(cx, |this, cx| {
                if this.link != link {
                    return;
                }
                this.look = match result {
                    Ok(probe) => {
                        if let ProbeKind::List { items, .. } = &probe.kind {
                            this.picked = items.iter().map(|i| i.available).collect();
                        }
                        // A cap the video can't reach falls back to its best.
                        let max = match &probe.kind {
                            ProbeKind::Single { max_height, .. } => *max_height,
                            ProbeKind::List { .. } => None,
                        };
                        if this.quality.height().zip(max).is_some_and(|(want, max)| want > max) {
                            this.quality = VideoQuality::Best;
                        }
                        this.subtitles = None;
                        Look::Found(probe)
                    }
                    Err(e) => Look::Failed(format!("{e:#}")),
                };
                cx.notify();
            });
        }));
    }

    pub fn looking(&self) -> bool {
        matches!(self.look, Look::Looking)
    }

    /// The videos to add with the choices made, once a link was looked up.
    pub fn requests(&self) -> Option<Vec<VideoRequest>> {
        let Look::Found(p) = &self.look else { return None };
        let options = VideoOptions {
            quality: self.quality,
            subtitles: if self.quality.audio_only() { None } else { self.subtitles.clone() },
        };
        Some(match &p.kind {
            ProbeKind::Single { live: true, .. } => Vec::new(),
            ProbeKind::Single { .. } => vec![VideoRequest {
                url: p.url.clone(),
                title: p.title.clone(),
                options,
                folder: None,
                thumbnail: p.thumbnail.clone(),
                thumbnail_url: None,
            }],
            ProbeKind::List { items, .. } => items
                .iter()
                .zip(&self.picked)
                .filter(|(item, on)| **on && item.available)
                .map(|(item, _)| VideoRequest {
                    url: item.url.clone(),
                    title: item.title.clone(),
                    options: options.clone(),
                    folder: None,
                    thumbnail: None,
                    thumbnail_url: item.thumbnail_url.clone(),
                })
                .collect(),
        })
    }

    fn failed_on_video_site(&self) -> Option<String> {
        match &self.look {
            Look::Failed(e) if is_video_site(&self.link) => Some(shown_error(&self.link, e)),
            _ => None,
        }
    }

    fn start_setup(&mut self, cx: &mut Context<Self>) {
        self.engine.start_video_setup();
        self.follow_setup(cx);
        cx.notify();
    }

    /// Redraws while the setup runs; when it is done, looks the link up.
    fn follow_setup(&mut self, cx: &mut Context<Self>) {
        self._setup = Some(cx.spawn(async move |this, cx| loop {
            cx.background_executor().timer(Duration::from_millis(300)).await;
            let going = this.update(cx, |this, cx| {
                cx.notify();
                match this.engine.video_setup() {
                    VideoSetup::Ready => {
                        if matches!(this.look, Look::Setup) {
                            this.look_up(false, cx);
                        }
                        false
                    }
                    VideoSetup::Running { .. } => true,
                    // Waiting for the person to start it, or it failed: nothing to follow.
                    VideoSetup::Needed { .. } | VideoSetup::Failed(_) => false,
                }
            });
            if !matches!(going, Ok(true)) {
                break;
            }
        }));
    }

    /// The one-time setup card: its size first, then real progress, or why it failed.
    fn setup_card(&self, cx: &mut Context<Self>) -> AnyElement {
        let muted = cx.theme().muted_foreground;
        let red = cx.theme().red;
        match self.engine.video_setup() {
            VideoSetup::Needed { bytes } => v_flex()
                .gap_2()
                .child(div().text_xs().child(t!("video-setup-needed", size = crate::format::bytes(bytes))))
                .child(
                    h_flex().child(
                        Button::new("video-setup")
                            .primary()
                            .small()
                            .label(t!("video-setup-get"))
                            .tooltip(t!("video-setup-tip"))
                            .on_click(cx.listener(|this, _, _, cx| this.start_setup(cx))),
                    ),
                )
                .into_any_element(),
            VideoSetup::Running { done, total } => {
                let pct = if total > 0 { done as f32 * 100.0 / total as f32 } else { 0.0 };
                v_flex()
                    .gap_1p5()
                    .child(div().text_xs().child(t!("video-setup-running")))
                    .child(Progress::new("video-setup-bar").value(pct).h(px(4.)))
                    .child(div().text_xs().text_color(muted).child(if total > 0 {
                        t!("video-setup-progress", done = crate::format::bytes(done), total = crate::format::bytes(total))
                    } else {
                        t!("video-setup-starting")
                    }))
                    .into_any_element()
            }
            VideoSetup::Failed(reason) => h_flex()
                .gap_2()
                .items_start()
                .child(icons::sized(Glyph::Warning, 14., cx))
                .child(div().flex_1().min_w_0().text_xs().text_color(red).child(t!("video-setup-failed", reason = reason)))
                .child(
                    Button::new("video-setup-again")
                        .small()
                        .outline()
                        .label(t!("video-try-again"))
                        .tooltip(t!("video-setup-tip"))
                        .on_click(cx.listener(|this, _, _, cx| this.start_setup(cx))),
                )
                .into_any_element(),
            VideoSetup::Ready => div().into_any_element(),
        }
    }

    pub fn in_setup(&self) -> bool {
        matches!(self.look, Look::Setup)
    }

    fn check_for_update(&mut self, cx: &mut Context<Self>) {
        self.engine.check_video_tools(true);
        // Follow the check until it ends.
        self._poll = Some(cx.spawn(async move |this, cx| loop {
            cx.background_executor().timer(Duration::from_millis(500)).await;
            let checking = this.update(cx, |this, cx| {
                cx.notify();
                this.engine.video_tools().update == UpdateStatus::Checking
            });
            if !matches!(checking, Ok(true)) {
                break;
            }
        }));
        cx.notify();
    }
}

fn label(text: String, cx: &App) -> Div {
    div().w(px(LABEL_W)).flex_shrink_0().text_xs().text_color(cx.theme().muted_foreground).child(text)
}

/// A quality's button text: "Best" in the app's language, the others ("1080p", "mp3") as they are.
fn quality_name(q: VideoQuality) -> String {
    if q == VideoQuality::Best { t!("video-quality-best") } else { q.label().to_string() }
}

fn chip(id: impl Into<ElementId>, text: impl Into<SharedString>, on: bool) -> Button {
    let b = Button::new(id).small().label(text);
    if on { b.primary() } else { b.outline() }
}

impl VideoForm {
    fn quality_rows(&self, max_height: Option<u32>, ffmpeg: bool, cx: &mut Context<Self>) -> impl IntoElement {
        let current = self.quality;
        let video = VideoQuality::VIDEO.map(|q| {
            let reachable = q.height().is_none_or(|h| max_height.is_none_or(|m| h <= m));
            let id = SharedString::from(format!("vq-{}", q.label()));
            chip(id, quality_name(q), q == current)
                .disabled(!reachable)
                .tooltip(if reachable {
                    match q.height() {
                        Some(h) => t!("video-quality-lines-tip", count = h),
                        None => t!("video-quality-best-tip"),
                    }
                } else {
                    t!("video-quality-unreachable-tip")
                })
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.quality = q;
                    cx.notify();
                }))
        });
        let audio = VideoQuality::AUDIO.map(|q| {
            let id = SharedString::from(format!("vq-{}", q.label()));
            let tip = match q {
                VideoQuality::AudioMp3 if !ffmpeg => t!("video-mp3-no-ffmpeg-tip"),
                VideoQuality::AudioMp3 => t!("video-mp3-tip"),
                _ => t!("video-m4a-tip"),
            };
            chip(id, quality_name(q), q == current).tooltip(tip).on_click(cx.listener(move |this, _, _, cx| {
                this.quality = q;
                cx.notify();
            }))
        });
        v_flex()
            .gap_2()
            .child(h_flex().gap_2().child(label(t!("video-quality"), cx)).child(h_flex().gap_1().flex_wrap().children(video)))
            .child(h_flex().gap_2().child(label(t!("video-sound-only"), cx)).child(h_flex().gap_1().children(audio)))
    }

    fn subtitle_row(&self, tracks: Vec<(String, String, bool)>, cx: &mut Context<Self>) -> impl IntoElement {
        let current = self.subtitles.clone();
        let off = chip("subs-off", t!("video-subtitles-off"), current.is_none()).tooltip(t!("video-subtitles-off-tip")).on_click(cx.listener(|this, _, _, cx| {
            this.subtitles = None;
            cx.notify();
        }));
        let choices = tracks.into_iter().enumerate().map(|(i, (lang, name, auto))| {
            let on = current.as_ref().is_some_and(|s| s.lang == lang);
            let pick = Subtitles { lang, auto };
            chip(("subs", i), name, on)
                .tooltip(if auto { t!("video-subtitles-auto-tip") } else { t!("video-subtitles-file-tip") })
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.subtitles = Some(pick.clone());
                    cx.notify();
                }))
        });
        h_flex()
            .gap_2()
            .child(label(t!("video-subtitles"), cx))
            .child(h_flex().gap_1().flex_wrap().child(off).children(choices))
    }

    fn sign_in_row(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let current = self.engine.video_cookies();
        let shown = current.map_or_else(|| t!("video-sign-in-off"), |b| b.label().to_string());
        let (engine, form) = (self.engine.clone(), cx.entity().downgrade());
        let menu = Button::new("sign-in")
            .small()
            .outline()
            .label(shown)
            .tooltip(t!("video-sign-in-tip"))
            .dropdown_menu(move |menu, _, _| {
                let choices = std::iter::once(None).chain(CookieBrowser::all().into_iter().map(Some));
                choices.fold(menu, |menu, choice| {
                    let (engine, form) = (engine.clone(), form.clone());
                    let text = choice.map_or_else(|| t!("video-sign-in-off"), |b| b.label().to_string());
                    menu.item(PopupMenuItem::new(text).checked(choice == engine.video_cookies()).on_click(move |_, _, cx| {
                        engine.set_video_cookies(choice);
                        let _ = form.update(cx, |_, cx| cx.notify());
                    }))
                })
            });
        h_flex().gap_2().child(label(t!("video-sign-in"), cx)).child(menu)
    }

    /// The one-network note and yt-dlp's version with the update button.
    fn footer_row(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let tools = self.engine.video_tools();
        let muted = cx.theme().muted_foreground;
        let version = match (&tools.ytdlp, &tools.update) {
            (_, UpdateStatus::Checking) => t!("video-ytdlp-checking"),
            (_, UpdateStatus::Updated(v)) => t!("video-ytdlp-updated", version = v.as_str()),
            (Some(v), UpdateStatus::UpToDate(_)) => t!("video-ytdlp-up-to-date", version = v.as_str()),
            (_, UpdateStatus::Failed(e)) => t!("video-ytdlp-update-failed", error = e.chars().take(70).collect::<String>()),
            (Some(v), _) => format!("yt-dlp {v}"),
            (None, _) => "yt-dlp".to_string(),
        };
        let note = div()
            .id("one-network")
            .flex()
            .items_center()
            .gap_1()
            .child(icons::sized(Glyph::Info, 13., cx))
            .child(t!("video-one-network"))
            .tooltip(|window, cx| Tooltip::new(t!("video-one-network-tip")).build(window, cx));
        let checking = tools.update == UpdateStatus::Checking;
        h_flex()
            .gap_3()
            .text_xs()
            .text_color(muted)
            .child(note)
            .when(!tools.ffmpeg && tools.ytdlp.is_some(), |this| this.child(t!("video-no-ffmpeg")))
            .child(div().flex_1())
            .child(div().truncate().child(version))
            .child(
                Button::new("ytdlp-update")
                    .ghost()
                    .small()
                    .label(t!("video-check-update"))
                    .disabled(checking)
                    .tooltip(t!("video-update-tip"))
                    .on_click(cx.listener(|this, _, _, cx| this.check_for_update(cx))),
            )
    }

    fn card(&self, p: &VideoProbe, subtitle: String, cx: &App) -> impl IntoElement {
        let t = cx.theme();
        let picture = match &p.thumbnail {
            Some(path) => img(path.clone()).size_full().rounded(px(8.)).object_fit(ObjectFit::Cover).into_any_element(),
            None => icons::sized(Glyph::Videos, 22., cx).into_any_element(),
        };
        h_flex()
            .gap_3()
            .items_start()
            .child(
                div()
                    .w(px(128.))
                    .h(px(72.))
                    .flex_shrink_0()
                    .rounded(px(8.))
                    .overflow_hidden()
                    .bg(crate::palette::card())
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(picture),
            )
            .child(
                v_flex()
                    .gap_1()
                    .min_w_0()
                    .flex_1()
                    .child(div().text_sm().font_semibold().line_clamp(2).child(p.title.clone()))
                    .child(div().text_xs().text_color(t.muted_foreground).truncate().child(subtitle))
                    .when_some(p.licence.clone(), |this, licence| {
                        this.child(div().text_xs().text_color(t.muted_foreground).truncate().child(licence))
                    }),
            )
    }

    fn checklist(&self, items: &[ListItem], cx: &mut Context<Self>) -> impl IntoElement {
        let t = cx.theme();
        let (muted, border, hover) = (t.muted_foreground, t.border, t.list_hover);
        let usable = items.iter().filter(|i| i.available).count();
        let chosen = items.iter().zip(&self.picked).filter(|(i, on)| **on && i.available).count();
        let all = chosen == usable && usable > 0;
        let head = h_flex()
            .gap_2()
            .child(
                Checkbox::new("pick-all")
                    .checked(all)
                    .indeterminate(chosen > 0 && !all)
                    .label(t!("video-select-all"))
                    .tooltip(t!("video-select-all-tip"))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        let on = !all;
                        if let Look::Found(VideoProbe { kind: ProbeKind::List { items, .. }, .. }) = &this.look {
                            this.picked = items.iter().map(|i| on && i.available).collect();
                        }
                        cx.notify();
                    })),
            )
            .child(div().flex_1())
            .child(div().text_xs().text_color(muted).child(t!("video-chosen", count = chosen, total = usable)));
        let rows = items.iter().enumerate().map(|(i, item)| {
            let on = self.picked.get(i).copied().unwrap_or(false);
            let available = item.available;
            // The whole row is the target; the box only shows the state.
            h_flex()
                .id(("pick-row", i))
                .gap_2()
                .py_0p5()
                .px_1()
                .rounded(px(6.))
                .when(available, |this| this.cursor_pointer().hover(|s| s.bg(hover)))
                .on_click(cx.listener(move |this, _, _, cx| {
                    if let Some(p) = this.picked.get_mut(i).filter(|_| available) {
                        *p = !*p;
                    }
                    cx.notify();
                }))
                .child(Checkbox::new(("pick", i)).checked(on && available).disabled(!available).tab_stop(false))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .truncate()
                        .text_xs()
                        .when(!item.available, |this| this.text_color(muted))
                        .child(if item.available { item.title.clone() } else { t!("video-item-unavailable", title = item.title.as_str()) }),
                )
                .children(item.duration_secs.map(|d| div().text_xs().text_color(muted).child(clock(d))))
        });
        v_flex().gap_1().child(head).child(
            div()
                .id("video-items")
                .max_h(px(196.))
                .overflow_y_scroll()
                .border_1()
                .border_color(border)
                .rounded(px(8.))
                .px_2()
                .py_1()
                .child(v_flex().children(rows)),
        )
    }
}

impl Render for VideoForm {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let muted = cx.theme().muted_foreground;
        let ffmpeg = self.engine.video_tools().ffmpeg;
        let body = v_flex().gap_3();
        match &self.look {
            Look::Idle => body.into_any_element(),
            Look::Setup => body.child(self.setup_card(cx)).into_any_element(),
            Look::Offer => body
                .child(
                    h_flex().gap_2().child(
                        Button::new("look-for-video")
                            .ghost()
                            .small()
                            .child(icons::with_label(Glyph::Videos, t!("video-look-for"), cx))
                            .tooltip(t!("video-look-for-tip"))
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.look_up(false, cx);
                                cx.notify();
                            })),
                    ),
                )
                .into_any_element(),
            Look::Looking => body
                .child(
                    h_flex().gap_2().text_xs().text_color(muted).child(
                        div().child(t!("video-looking")).with_animation(
                            "looking",
                            Animation::new(Duration::from_millis(1300)).repeat().with_easing(pulsating_between(0.45, 1.0)),
                            |el, a| el.opacity(a),
                        ),
                    ),
                )
                .into_any_element(),
            Look::Failed(error) => {
                let error = shown_error(&self.link, error);
                body.child(
                    h_flex()
                        .gap_2()
                        .items_start()
                        .child(icons::sized(Glyph::Warning, 14., cx))
                        // min_w_0 lets a long reason wrap instead of pushing Try again off.
                        .child(div().flex_1().min_w_0().text_xs().text_color(cx.theme().red).child(error))
                        .child(Button::new("look-again").small().outline().label(t!("video-try-again")).tooltip(t!("video-try-again-tip")).on_click(cx.listener(
                            |this, _, _, cx| {
                                this.look_up(false, cx);
                                cx.notify();
                            },
                        ))),
                )
                .child(self.sign_in_row(cx))
                .into_any_element()
            }
            Look::Found(probe) => {
                let probe = probe.clone();
                let mut subtitle: Vec<String> = Vec::new();
                subtitle.extend(probe.uploader.clone());
                match &probe.kind {
                    ProbeKind::List { items, count } => {
                        let n = count.unwrap_or(items.len() as u64);
                        subtitle.push(t!("video-count", count = n));
                    }
                    ProbeKind::Single { .. } => subtitle.extend(probe.duration_secs.map(clock)),
                }
                if !probe.site.is_empty() {
                    subtitle.push(probe.site.clone());
                }
                let body = body.child(self.card(&probe, subtitle.join("  ·  "), cx));
                let body = match &probe.kind {
                    ProbeKind::Single { live: true, .. } => body.child(
                        div().text_xs().text_color(cx.theme().red).child(t!("video-live")),
                    ),
                    ProbeKind::Single { max_height, subtitles, .. } => {
                        let tracks: Vec<(String, String, bool)> =
                            subtitles.iter().map(|s| (s.lang.clone(), s.name.clone(), s.auto)).collect();
                        body.child(self.quality_rows(*max_height, ffmpeg, cx)).when(
                            !tracks.is_empty() && !self.quality.audio_only(),
                            |this| this.child(self.subtitle_row(tracks, cx)),
                        )
                    }
                    ProbeKind::List { items, .. } => {
                        let english = vec![("en.*".to_string(), t!("video-subtitles-english"), false)];
                        body.child(self.checklist(items, cx))
                            .child(self.quality_rows(None, ffmpeg, cx))
                            .when(!self.quality.audio_only(), |this| this.child(self.subtitle_row(english, cx)))
                    }
                };
                body.child(self.sign_in_row(cx)).child(self.footer_row(cx)).into_any_element()
            }
        }
    }
}

/// The dialog's Download (or Enter): adds the looked-up videos. None when the link is not a
/// video link, so it downloads the usual way.
pub fn confirm(app: &mut RustiumApp, window: &mut Window, cx: &mut Context<RustiumApp>) -> Option<bool> {
    let (looking, failed, requests, setup) = {
        let form = app.video_form.read(cx);
        (form.looking(), form.failed_on_video_site(), form.requests(), form.in_setup())
    };
    if setup {
        window.push_notification(Notification::info(t!("video-setup-first")).title(t!("video-setup-first-title")), cx);
        return Some(false);
    }
    if looking {
        window.push_notification(Notification::info(t!("video-still-looking")).title(t!("video-still-looking-title")), cx);
        return Some(false);
    }
    if let Some(error) = failed {
        window.push_notification(Notification::warning(error).title(t!("video-cannot-download-title")), cx);
        return Some(false);
    }
    let requests = requests?;
    if requests.is_empty() {
        window.push_notification(Notification::info(t!("video-nothing-chosen")).title(t!("video-nothing-chosen-title")), cx);
        return Some(false);
    }
    let mut added = 0;
    for request in requests {
        let _busy = crate::watchdog::doing("adding a video download");
        match app.engine.add_video(request) {
            Ok(_) => added += 1,
            Err(e) => window.push_notification(Notification::warning(e.to_string()).title(t!("video-add-failed-title")), cx),
        }
    }
    app.video_form.update(cx, |form, cx| form.forget(cx));
    app.downloads = app.engine.snapshot();
    app.set_filter(Filter::All, cx);
    Some(added > 0)
}

/// Ctrl+V on the window with a video link: opens the Add dialog for it, so its quality can
/// be chosen. Returns true when it took the paste.
pub fn paste(app: &mut RustiumApp, links: &[&str], window: &mut Window, cx: &mut Context<RustiumApp>) -> bool {
    let videos: Vec<&str> = links.iter().copied().filter(|l| is_video_site(l)).collect();
    let Some(first) = videos.first() else { return false };
    for link in links.iter().filter(|l| !is_video_site(l)) {
        app.start_download(link, window, cx);
    }
    if videos.len() > 1 {
        window.push_notification(
            Notification::info(t!("video-links-left-out")).title(t!("video-links-left-out-title", count = videos.len() - 1)),
            cx,
        );
    }
    crate::add_dialog::open_with(app, Some(*first), window, cx);
    true
}

#[cfg(test)]
mod tests {
    use super::clock;

    #[test]
    fn durations_read_like_a_clock() {
        assert_eq!(clock(61), "1:01");
        assert_eq!(clock(635), "10:35");
        assert_eq!(clock(3723), "1:02:03");
    }
}
