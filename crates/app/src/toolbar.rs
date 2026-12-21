//! The title bar: the app's name on the left, then a row of flat buttons on
//! the right, each an icon with its word beside it: Paste link, Pause all and
//! Resume all; then Just ask, Search, Stream, Help, Theme and Settings; then
//! Add link, the one filled button. The buttons sit straight on the bar and
//! only light up under the pointer, like a native toolbar. When the window is
//! too narrow for every word, the words give way one by one, the least
//! needed first, and those buttons show their icon alone (the tooltip still
//! names them). The title and the empty space move the window.
//!
//! The window buttons follow the platform: on Windows the bar draws
//! Windows 11 caption buttons in the right corner (`premium::window_controls`);
//! on macOS the system's own traffic lights sit at the left, in the room the
//! bar's start padding leaves for them; on Linux the title bar's built-in
//! buttons are used.

use std::time::Duration;

use gpui_kit::assets::IconName;
use gpui_kit::component::input::Input;
use gpui_kit::component::StyledExt as _;
use gpui_kit::component::{ActiveTheme as _, Icon, Sizable as _, TitleBar, h_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use crate::app::{PasteLink, RustiumApp};
use crate::shortcuts::{self, Id};
use crate::tour::{self, Target};
use crate::icons::{self, Glyph};
use crate::{add_dialog, palette, premium, theme, tv};

/// Height of the unified title bar.
const BAR_HEIGHT: f32 = 46.;
/// Height of a button; one showing its icon alone is square.
const BUTTON: f32 = 30.;
/// Corner radius of a button's highlight.
const RADIUS: f32 = 7.;
/// Size of the icons on the buttons.
const ICON: f32 = 15.;
/// The orb on Just ask, a little larger than the icons.
const ORB: f32 = 18.;
/// Space at each end of a button that shows its word.
const PAD: f32 = 8.;
/// Space between an icon and its word.
const GAP: f32 = 5.;
/// Space between neighbouring buttons.
const SPACING: f32 = 2.;
/// Size of the words.
const WORD: f32 = 12.5;
/// Room on each side of the line between the two groups.
const HAIR_ROOM: f32 = 5.;
/// Extra room before Add link.
const KEY_ROOM: f32 = 6.;
/// Width of the search field while it is open.
const SEARCH_WIDTH: f32 = 168.;
/// Room always left free between the name and the buttons, so the bar can
/// still be dragged there.
const DRAG_ROOM: f32 = 24.;
/// Room before the caption buttons (or the window's edge on macOS).
const END_ROOM: f32 = 12.;
/// Ink on the lavender Add link button, dark enough to read on it.
const KEY_INK: u32 = 0x1B1535;
/// Size of the app's mark at the start of the bar.
const MARK: f32 = 24.;
/// Height of the Rustium wordmark beside it.
const WORDMARK: f32 = 13.;

/// The system title bar settings for the window: the system caption is
/// hidden so this bar draws itself. The traffic light position only applies
/// on macOS: the lights (about 14 px tall) sit centred in the bar, 14 px in
/// from the edge, inside the 80 px the bar keeps clear on macOS.
pub fn titlebar_options() -> TitlebarOptions {
    TitlebarOptions {
        traffic_light_position: Some(point(px(14.), px((BAR_HEIGHT - 14.) / 2.))),
        ..TitleBar::title_bar_options()
    }
}

pub fn render(app: &RustiumApp, window: &mut Window, cx: &mut Context<RustiumApp>) -> impl IntoElement {
    let marks = app.tour_targets.clone();
    let words = Words::fit(search_open(app, window, cx), window, cx);
    TitleBar::new()
        // Only Linux uses the title bar's built-in buttons; Windows gets ours
        // and macOS its traffic lights.
        .window_controls(cfg!(target_os = "linux"))
        .h(px(BAR_HEIGHT))
        // macOS keeps the title bar's own start padding (80 px) for its traffic lights.
        .when(cfg!(not(target_os = "macos")), |this| this.pl(px(14.)))
        // On Windows 11 the bar is part of the glass; the content layer below
        // draws its own lit edge.
        .when(premium::glass(), |this| this.bg(transparent_black()).border_color(transparent_black()))
        .child(
            h_flex()
                .w_full()
                .h_full()
                .justify_between()
                .child(
                    h_flex()
                        .min_w_0()
                        .gap_2()
                        .child(icons::app_mark(MARK, window))
                        .child(
                            // "Rustium" is always the brand's wordmark.
                            h_flex()
                                .min_w_0()
                                .gap(px(5.))
                                .child(icons::wordmark(WORDMARK, cx))
                                .child(div().min_w_0().truncate().font_semibold().text_size(px(13.)).child("Downloader")),
                        ),
                )
                .child(
                    h_flex()
                        .h_full()
                        .flex_shrink_0()
                        .child(
                            h_flex()
                                .items_center()
                                .gap(px(SPACING))
                                // On Windows the title bar is a window-drag (caption) region and a
                                // press anywhere inside it starts a native move that swallows the
                                // release, so the buttons never see a click. Occluding the controls
                                // keeps the drag region out of the hit test here; the title and the
                                // empty space still move the window.
                                .occlude()
                                .child(transfer(&words, &marks, cx))
                                .child(hairline(cx))
                                .child(tools(app, window, &words, &marks, cx)),
                        )
                        // Breathing room before the caption buttons (or the window's
                        // edge on macOS); it still moves the window.
                        .child(div().w(px(END_ROOM)).h_full())
                        .child(premium::window_controls(window, cx)),
                ),
        )
}

/// The buttons, in the order their words give way when room runs out: Help
/// loses its word first, Add link last.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Slot {
    Help,
    Theme,
    Settings,
    Stream,
    Search,
    Ask,
    Resume,
    Pause,
    Paste,
    Add,
}

const GIVE_WAY: [Slot; 10] =
    [Slot::Help, Slot::Theme, Slot::Settings, Slot::Stream, Slot::Search, Slot::Ask, Slot::Resume, Slot::Pause, Slot::Paste, Slot::Add];

impl Slot {
    /// The button's word, from the catalog: the shortcut's own name where it
    /// has one, so the word matches the tooltip.
    fn word(self) -> SharedString {
        match self {
            Slot::Paste => shortcuts::get(Id::Paste).text(),
            Slot::Pause => shortcuts::get(Id::PauseAll).text(),
            Slot::Resume => shortcuts::get(Id::ResumeAll).text(),
            Slot::Ask => shortcuts::get(Id::Ask).text(),
            Slot::Search => shortcuts::get(Id::Search).text(),
            Slot::Stream => t!("toolbar-stream"),
            Slot::Help => t!("toolbar-help"),
            Slot::Theme => t!("toolbar-theme"),
            Slot::Settings => shortcuts::get(Id::Settings).text(),
            Slot::Add => shortcuts::get(Id::AddLink).text(),
        }
        .into()
    }

    /// Width of the button's icon.
    fn icon(self) -> f32 {
        if self == Slot::Ask { ORB } else { ICON }
    }

    /// Room at each end of the button when it shows its word.
    fn pad(self) -> f32 {
        if self == Slot::Add { PAD + 2. } else { PAD }
    }
}

/// Which buttons show their word in this frame.
struct Words([Option<SharedString>; 10]);

impl Words {
    /// Every word that fits between the app's name and the caption buttons,
    /// measured in the window's own font, giving way in `GIVE_WAY` order.
    /// While the search field is open it takes its full width, and words
    /// make room for it.
    fn fit(search_open: bool, window: &Window, cx: &App) -> Self {
        let mut words: [Option<SharedString>; 10] = Default::default();
        let mut widths = [0f32; 10];
        for slot in GIVE_WAY {
            let word = slot.word();
            widths[slot as usize] = measure(&word, WORD, FontWeight::MEDIUM, window, cx);
            words[slot as usize] = Some(word);
        }
        let name = MARK + 8. + 1130. / 280. * WORDMARK + 5. + measure(&SharedString::from("Downloader"), 13., FontWeight::SEMIBOLD, window, cx);
        let start = if cfg!(target_os = "macos") { 80. } else { 14. };
        // Linux keeps the title bar's own buttons, about three of 36 px.
        let caption = premium::caption_width() + if cfg!(target_os = "linux") { 108. } else { 0. };
        let room = f32::from(window.viewport_size().width) - start - name - DRAG_ROOM - END_ROOM - caption;
        let needed = |words: &[Option<SharedString>; 10]| {
            let buttons: f32 = GIVE_WAY
                .iter()
                .map(|&slot| {
                    let i = slot as usize;
                    if slot == Slot::Search && search_open {
                        SEARCH_WIDTH
                    } else if words[i].is_some() {
                        slot.pad() * 2. + slot.icon() + GAP + widths[i]
                    } else {
                        BUTTON
                    }
                })
                .sum();
            buttons + SPACING * 9. + 1. + HAIR_ROOM * 2. + KEY_ROOM
        };
        for slot in GIVE_WAY {
            if needed(&words) <= room {
                break;
            }
            words[slot as usize] = None;
        }
        Words(words)
    }

    fn get(&self, slot: Slot) -> Option<SharedString> {
        self.0[slot as usize].clone()
    }
}

/// Width of a line of text in the app's font.
fn measure(text: &SharedString, size: f32, weight: FontWeight, window: &Window, cx: &App) -> f32 {
    let mut run = window.text_style().to_run(text.len());
    run.font.family = cx.theme().font_family.clone();
    run.font.weight = weight;
    f32::from(window.text_system().shape_line(text.clone(), px(size), &[run], None).width)
}

/// Paste link, then Pause all and Resume all.
fn transfer(words: &Words, marks: &tour::Targets, cx: &mut Context<RustiumApp>) -> Div {
    let t = cx.theme();
    let dark = t.is_dark();
    // Under the pointer, pausing tints its button neon amber and resuming
    // neon mint (the colour of incoming data); deeper in the light theme.
    let deepen = |c: Hsla| if dark { c } else { c.blend(black().opacity(0.3)) };
    let (amber, green) = (deepen(palette::spark_amber()), deepen(palette::download_ramp()[0]));
    h_flex()
        .gap(px(SPACING))
        .child(tour::mark(
            div().child(
                tip(button("paste-link", glyph(Glyph::Paste, cx), words.get(Slot::Paste), Fill::Plain, cx), Id::Paste)
                    .on_click(|_, window, cx| window.dispatch_action(Box::new(PasteLink), cx)),
            ),
            Target::Paste,
            marks,
        ))
        .child(tour::mark(
            h_flex()
                .gap(px(SPACING))
                .child(
                    tip(button("pause-all", glyph(Glyph::Pause, cx), words.get(Slot::Pause), Fill::Tint(amber), cx), Id::PauseAll)
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.engine.pause_all();
                            cx.notify();
                        })),
                )
                .child(
                    tip(button("resume-all", glyph(Glyph::Play, cx), words.get(Slot::Resume), Fill::Tint(green), cx), Id::ResumeAll)
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.engine.resume_all();
                            cx.notify();
                        })),
                ),
            Target::PauseResume,
            marks,
        ))
}

/// Just ask, Search, Stream, Help, Theme and Settings, then Add link as the
/// filled key button.
fn tools(app: &RustiumApp, window: &Window, words: &Words, marks: &tour::Targets, cx: &mut Context<RustiumApp>) -> Div {
    let dark = cx.theme().is_dark();
    let add = cx.listener(|this, _, window, cx| add_dialog::open(this, window, cx));
    h_flex()
        .gap(px(SPACING))
        // Just ask: the orb opens the command bar.
        .child(
            tip(button("ask", crate::ask::toolbar_face(dark), words.get(Slot::Ask), Fill::Plain, cx), Id::Ask)
                .on_click(cx.listener(|this, _, window, cx| crate::ask::open(this, window, cx))),
        )
        .child(tour::mark(div().child(search(app, window, words, cx)), Target::Search, marks))
        .child(tour::mark(div().child(stream(app, words, cx)), Target::Tv, marks))
        .child(tour::mark(
            div().child(
                tip(button("help", glyph(Glyph::Help, cx), words.get(Slot::Help), Fill::Plain, cx), Id::Tour)
                    .on_click(cx.listener(|this, _, _, cx| tour::start(this, cx))),
            ),
            Target::Help,
            marks,
        ))
        .child(
            button("theme", glyph(if dark { Glyph::Today } else { Glyph::Moon }, cx), words.get(Slot::Theme), Fill::Plain, cx)
                .tooltip(shortcuts::labelled(if dark { t!("toolbar-light-appearance") } else { t!("toolbar-dark-appearance") }, Id::Theme))
                .on_click(|_, _, cx| theme::toggle(cx)),
        )
        // The sliders open Settings.
        .child(
            tip(button("settings", glyph(Glyph::Control, cx), words.get(Slot::Settings), Fill::Plain, cx), Id::Settings)
                .on_click(cx.listener(|this, _, window, cx| crate::settings::open(this, None, window, cx))),
        )
        .child(div().w(px(KEY_ROOM)))
        .child(tour::mark(div().child(key_button(words.get(Slot::Add), add)), Target::AddLink, marks))
}

/// How a button fills: grey under the pointer, tinted under the pointer, or
/// lit with its tint all the time (a mode that is on).
#[derive(Clone, Copy)]
enum Fill {
    Plain,
    Tint(Hsla),
    Lit(Hsla),
}

/// An icon at the buttons' size.
fn glyph(glyph: Glyph, cx: &App) -> Img {
    icons::sized(glyph, ICON, cx)
}

/// One flat button: its icon, then its word when there is room. Nothing
/// behind it at rest; a soft fill under the pointer and a firmer one while
/// pressed. The icon keeps its own colours.
fn button(id: &'static str, icon: impl IntoElement, word: Option<SharedString>, fill: Fill, cx: &App) -> Stateful<Div> {
    let t = cx.theme();
    let dark = t.is_dark();
    let (rest_bg, hover_bg, press_bg) = match fill {
        Fill::Plain if dark => (transparent_black(), white().opacity(0.08), white().opacity(0.12)),
        Fill::Plain => (transparent_black(), black().opacity(0.055), black().opacity(0.085)),
        Fill::Tint(c) => (transparent_black(), c.opacity(0.16), c.opacity(0.26)),
        Fill::Lit(c) if dark => (c.opacity(0.2), c.opacity(0.28), c.opacity(0.34)),
        Fill::Lit(c) => (c.opacity(0.28), c.opacity(0.36), c.opacity(0.42)),
    };
    let ink = t.foreground;
    div()
        .id(id)
        .h(px(BUTTON))
        .flex_shrink_0()
        .flex()
        .items_center()
        .justify_center()
        .gap(px(GAP))
        .map(|this| if word.is_some() { this.px(px(PAD)) } else { this.w(px(BUTTON)) })
        .bg(rest_bg)
        .rounded(px(RADIUS))
        .cursor_pointer()
        .hover(move |s| s.bg(hover_bg))
        .active(move |s| s.bg(press_bg))
        .child(icon)
        .when_some(word, |this, word| this.child(label(word).text_color(ink)))
}

/// A flat button for a page, drawn like the title bar's: an icon and its
/// word, a soft fill only under the pointer.
pub fn flat(id: &'static str, icon: Glyph, word: impl Into<SharedString>, cx: &App) -> Stateful<Div> {
    button(id, glyph(icon, cx), Some(word.into()), Fill::Plain, cx)
}

/// A button's word: one line, never wrapped.
fn label(word: SharedString) -> Div {
    div().flex_shrink_0().whitespace_nowrap().text_size(px(WORD)).line_height(px(16.)).font_weight(FontWeight::MEDIUM).child(word)
}

/// A tooltip naming the button, with its shortcut (from `shortcuts::ALL`).
fn tip(el: Stateful<Div>, id: Id) -> Stateful<Div> {
    el.tooltip(shortcuts::tooltip(id))
}

/// A thin upright line between the two groups.
fn hairline(cx: &App) -> Div {
    let line = if cx.theme().is_dark() { white().opacity(0.1) } else { black().opacity(0.08) };
    div().w(px(1.)).h(px(16.)).mx(px(HAIR_ROOM - SPACING)).bg(line)
}

/// The key action, Add link, as a filled neon button: lavender lit from the
/// top, deepening into the ramp's violet, with a soft glow of its own colour.
fn key_button(word: Option<SharedString>, on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Stateful<Div> {
    let lav = palette::lavender();
    let violet = palette::download_ramp()[4];
    let lit = move |c: Hsla| {
        linear_gradient(180., linear_color_stop(c.blend(white().opacity(0.2)), 0.), linear_color_stop(c.blend(violet.opacity(0.45)), 1.))
    };
    let hover = lav.blend(white().opacity(0.1));
    let pressed = lav.blend(black().opacity(0.08));
    tip(
        div()
            .id("add-link")
            .h(px(BUTTON))
            .flex_shrink_0()
            .flex()
            .items_center()
            .justify_center()
            .gap(px(GAP))
            .map(|this| if word.is_some() { this.px(px(Slot::Add.pad())) } else { this.w(px(BUTTON)) })
            .rounded(px(RADIUS))
            .cursor_pointer()
            .text_color(rgb(KEY_INK))
            .bg(lit(lav))
            .shadow(vec![
                BoxShadow { color: white().opacity(0.45), offset: point(px(0.), px(1.)), blur_radius: px(0.), spread_radius: px(0.), inset: true },
                BoxShadow { color: violet.opacity(0.5), offset: point(px(0.), px(2.)), blur_radius: px(10.), spread_radius: px(-3.), inset: false },
            ])
            .hover(move |s| s.bg(lit(hover)))
            .active(move |s| s.bg(pressed))
            .on_click(on_click)
            .child(Icon::new(IconName::Plus).size(px(ICON)))
            .when_some(word, |this, word| this.child(label(word).font_semibold())),
        Id::AddLink,
    )
}

/// Whether the search field is open: it has the focus or holds text.
fn search_open(app: &RustiumApp, window: &Window, cx: &App) -> bool {
    let state = app.search.read(cx);
    state.focus_handle(cx).is_focused(window) || !state.value().is_empty()
}

/// Search: a button at rest that opens into a field while it has the focus
/// or holds text. Ctrl+F opens it too.
fn search(app: &RustiumApp, window: &Window, words: &Words, cx: &mut Context<RustiumApp>) -> AnyElement {
    let dark = cx.theme().is_dark();
    let focused = app.search.read(cx).focus_handle(cx).is_focused(window);
    if !search_open(app, window, cx) {
        return tip(button("search", glyph(Glyph::Search, cx), words.get(Slot::Search), Fill::Plain, cx), Id::Search)
            .on_click(cx.listener(|this, _, window, cx| this.search.update(cx, |state, cx| state.focus(window, cx))))
            .into_any_element();
    }
    let field = if dark { white().opacity(0.06) } else { white().opacity(0.9) };
    // The focus line is the sprint's lavender.
    let edge = if focused { palette::lavender().opacity(0.7) } else { transparent_black() };
    div()
        .id("search-open")
        .h(px(BUTTON))
        .w(px(SEARCH_WIDTH))
        .flex_shrink_0()
        .rounded(px(RADIUS))
        .border_1()
        .border_color(edge)
        .bg(field)
        .overflow_hidden()
        .child(
            Input::new(&app.search)
                .appearance(false)
                .small()
                .h(px(BUTTON - 2.))
                .cleanable(true)
                .prefix(glyph(Glyph::Search, cx)),
        )
        // Opens with a short ease-out, no overshoot.
        .with_animation(
            "search-opening",
            Animation::new(Duration::from_millis(180)).with_easing(ease_out_quint()),
            |el, t| el.w(px(BUTTON + (SEARCH_WIDTH - BUTTON) * t)),
        )
        .into_any_element()
}

/// Stream: shares finished media on the home network. It stays lit while
/// the list is in stream mode, and a green dot on the TV shows while sharing
/// is on.
fn stream(app: &RustiumApp, words: &Words, cx: &mut Context<RustiumApp>) -> Stateful<Div> {
    let sharing = app.cast.is_some();
    let choosing = app.stream_select;
    let lav = palette::lavender();
    let icon = div().relative().flex_shrink_0().child(glyph(Glyph::Tv, cx)).when(sharing, |this| {
        this.child(div().absolute().top(px(-2.)).right(px(-3.)).size(px(5.)).rounded_full().bg(palette::done()))
    });
    button("tv", icon, words.get(Slot::Stream), if choosing { Fill::Lit(lav) } else { Fill::Plain }, cx)
        .tooltip(shortcuts::labelled(
            if choosing {
                t!("toolbar-tv-stop-choosing")
            } else if sharing {
                t!("toolbar-tv-sharing")
            } else {
                t!("toolbar-tv-choose")
            },
            Id::StreamMode,
        ))
        .on_click(cx.listener(|this, _, window, cx| tv::open(this, window, cx)))
}
