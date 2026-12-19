//! The Add dialog's video part (video-sites builds only). A link from a video or social site
//! is looked up as soon as it is pasted; the dialog then shows its picture, title and length,
//! the quality and sound-only choices, subtitles, and for playlists and channels a checklist.
//! Links to other pages can be looked up on request.

use std::time::Duration;

use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::checkbox::Checkbox;
use gpui_kit::component::menu::{DropdownMenu as _, PopupMenuItem};
use gpui_kit::component::notification::Notification;
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::component::{ActiveTheme as _, Disableable as _, Sizable as _, StyledExt as _, WindowExt as _, h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use rustium_engine::{
    is_video_site, may_hold_video, CookieBrowser, Engine, ListItem, ProbeKind, Subtitles, UpdateStatus, VideoOptions,
    VideoProbe, VideoQuality, VideoRequest,
};

use crate::app::{Filter, RustiumApp};
use crate::icons::{self, Glyph};

/// A pause after typing before the link is looked up.
const LOOK_DELAY: Duration = Duration::from_millis(350);
/// Width of the labels in front of each row of choices.
const LABEL_W: f32 = 76.;

const ONE_NETWORK: &str = "Video sites sign each link for one internet address, so a video downloads over one network, not all of them.";
const SIGN_IN: &str = "For videos that need you signed in. Uses that browser's sign-in, read on this computer only. Off unless you choose a browser.";
const UPDATE: &str = "Look for a newer yt-dlp now. Sites change often, so it also checks once a day.";

enum Look {
    Idle,
    /// A web page that may hold a video: offer to look.
    Offer,
    Looking,
    Found(VideoProbe),
    Failed(String),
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
            Look::Failed(e) if is_video_site(&self.link) => Some(e.clone()),
            _ => None,
        }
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

fn label(text: &'static str, cx: &App) -> Div {
    div().w(px(LABEL_W)).flex_shrink_0().text_xs().text_color(cx.theme().muted_foreground).child(text)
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
            chip(id, q.label(), q == current)
                .disabled(!reachable)
                .tooltip(if reachable {
                    match q.height() {
                        Some(h) => format!("At most {h} lines of picture"),
                        None => "The best picture and sound there is".to_string(),
                    }
                } else {
                    "This video isn't that sharp".to_string()
                })
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.quality = q;
                    cx.notify();
                }))
        });
        let audio = VideoQuality::AUDIO.map(|q| {
            let id = SharedString::from(format!("vq-{}", q.label()));
            let tip = match q {
                VideoQuality::AudioMp3 if !ffmpeg => "Needs ffmpeg, which is missing; the sound is kept as the site has it",
                VideoQuality::AudioMp3 => "Sound only, as an mp3 file",
                _ => "Sound only, as an m4a file (no quality lost)",
            };
            chip(id, q.label(), q == current).tooltip(tip).on_click(cx.listener(move |this, _, _, cx| {
                this.quality = q;
                cx.notify();
            }))
        });
        v_flex()
            .gap_2()
            .child(h_flex().gap_2().child(label("Quality", cx)).child(h_flex().gap_1().flex_wrap().children(video)))
            .child(h_flex().gap_2().child(label("Sound only", cx)).child(h_flex().gap_1().children(audio)))
    }

    fn subtitle_row(&self, tracks: Vec<(String, String, bool)>, cx: &mut Context<Self>) -> impl IntoElement {
        let current = self.subtitles.clone();
        let off = chip("subs-off", "Off", current.is_none()).tooltip("No subtitles").on_click(cx.listener(|this, _, _, cx| {
            this.subtitles = None;
            cx.notify();
        }));
        let choices = tracks.into_iter().enumerate().map(|(i, (lang, name, auto))| {
            let on = current.as_ref().is_some_and(|s| s.lang == lang);
            let pick = Subtitles { lang, auto };
            chip(("subs", i), name, on)
                .tooltip(if auto { "Made by the site's speech recognition" } else { "Put into the video file" })
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.subtitles = Some(pick.clone());
                    cx.notify();
                }))
        });
        h_flex()
            .gap_2()
            .child(label("Subtitles", cx))
            .child(h_flex().gap_1().flex_wrap().child(off).children(choices))
    }

    fn sign_in_row(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let current = self.engine.video_cookies();
        let shown = current.map_or("Off", CookieBrowser::label);
        let (engine, form) = (self.engine.clone(), cx.entity().downgrade());
        let menu = Button::new("sign-in")
            .small()
            .outline()
            .label(shown)
            .tooltip(SIGN_IN)
            .dropdown_menu(move |menu, _, _| {
                let choices = std::iter::once(None).chain(CookieBrowser::all().into_iter().map(Some));
                choices.fold(menu, |menu, choice| {
                    let (engine, form) = (engine.clone(), form.clone());
                    let text = choice.map_or("Off", CookieBrowser::label);
                    menu.item(PopupMenuItem::new(text).checked(choice == engine.video_cookies()).on_click(move |_, _, cx| {
                        engine.set_video_cookies(choice);
                        let _ = form.update(cx, |_, cx| cx.notify());
                    }))
                })
            });
        h_flex().gap_2().child(label("Sign-in", cx)).child(menu)
    }

    /// The one-network note and yt-dlp's version with the update button.
    fn footer_row(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let tools = self.engine.video_tools();
        let muted = cx.theme().muted_foreground;
        let version = match (&tools.ytdlp, &tools.update) {
            (_, UpdateStatus::Checking) => "Checking for a newer yt-dlp".to_string(),
            (_, UpdateStatus::Updated(v)) => format!("yt-dlp updated to {v}"),
            (Some(v), UpdateStatus::UpToDate(_)) => format!("yt-dlp {v}, up to date"),
            (_, UpdateStatus::Failed(e)) => format!("Update failed: {}", e.chars().take(70).collect::<String>()),
            (Some(v), _) => format!("yt-dlp {v}"),
            (None, _) => "yt-dlp".to_string(),
        };
        let note = div()
            .id("one-network")
            .flex()
            .items_center()
            .gap_1()
            .child(icons::sized(Glyph::Info, 13., cx))
            .child("One network")
            .tooltip(|window, cx| Tooltip::new(ONE_NETWORK).build(window, cx));
        let checking = tools.update == UpdateStatus::Checking;
        h_flex()
            .gap_3()
            .text_xs()
            .text_color(muted)
            .child(note)
            .when(!tools.ffmpeg && tools.ytdlp.is_some(), |this| this.child("ffmpeg missing: single-file formats only"))
            .child(div().flex_1())
            .child(div().truncate().child(version))
            .child(
                Button::new("ytdlp-update")
                    .ghost()
                    .small()
                    .label("Check for update")
                    .disabled(checking)
                    .tooltip(UPDATE)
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
                    .label("Select all")
                    .tooltip("Tick or clear every video in the list")
                    .on_click(cx.listener(move |this, _, _, cx| {
                        let on = !all;
                        if let Look::Found(VideoProbe { kind: ProbeKind::List { items, .. }, .. }) = &this.look {
                            this.picked = items.iter().map(|i| on && i.available).collect();
                        }
                        cx.notify();
                    })),
            )
            .child(div().flex_1())
            .child(div().text_xs().text_color(muted).child(format!("{chosen} of {usable} chosen")));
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
                        .child(if item.available { item.title.clone() } else { format!("{} (can't be downloaded)", item.title) }),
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
            Look::Offer => body
                .child(
                    h_flex().gap_2().child(
                        Button::new("look-for-video")
                            .outline()
                            .small()
                            .child(icons::with_label(Glyph::Videos, "Look for a video on this page", cx))
                            .tooltip("Ask yt-dlp whether this page holds a video it can download")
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
                        div().child("Looking up the video").with_animation(
                            "looking",
                            Animation::new(Duration::from_millis(1300)).repeat().with_easing(pulsating_between(0.45, 1.0)),
                            |el, a| el.opacity(a),
                        ),
                    ),
                )
                .into_any_element(),
            Look::Failed(error) => {
                let error = error.clone();
                body.child(
                    h_flex()
                        .gap_2()
                        .child(icons::sized(Glyph::Warning, 14., cx))
                        .child(div().flex_1().text_xs().text_color(cx.theme().red).child(error))
                        .child(Button::new("look-again").small().outline().label("Try again").tooltip("Look the link up again").on_click(cx.listener(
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
                        subtitle.push(format!("{n} {}", if n == 1 { "video" } else { "videos" }));
                    }
                    ProbeKind::Single { .. } => subtitle.extend(probe.duration_secs.map(clock)),
                }
                if !probe.site.is_empty() {
                    subtitle.push(probe.site.clone());
                }
                let body = body.child(self.card(&probe, subtitle.join("  ·  "), cx));
                let body = match &probe.kind {
                    ProbeKind::Single { live: true, .. } => body.child(
                        div().text_xs().text_color(cx.theme().red).child("Live streams can't be downloaded yet."),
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
                        let english = vec![("en.*".to_string(), "English, when there is one".to_string(), false)];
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
    let (looking, failed, requests) = {
        let form = app.video_form.read(cx);
        (form.looking(), form.failed_on_video_site(), form.requests())
    };
    if looking {
        window.push_notification(Notification::info("Wait a moment while the video is looked up.").title("Still looking"), cx);
        return Some(false);
    }
    if let Some(error) = failed {
        window.push_notification(Notification::warning(error).title("That video can't be downloaded"), cx);
        return Some(false);
    }
    let requests = requests?;
    if requests.is_empty() {
        window.push_notification(Notification::info("Tick at least one video.").title("Nothing chosen"), cx);
        return Some(false);
    }
    let mut added = 0;
    for request in requests {
        let _busy = crate::watchdog::doing("adding a video download");
        match app.engine.add_video(request) {
            Ok(_) => added += 1,
            Err(e) => window.push_notification(Notification::warning(e.to_string()).title("A video could not be added"), cx),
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
            Notification::info("Video links open one at a time, so you can choose each one's quality.")
                .title(format!("{} video links were left out", videos.len() - 1)),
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
