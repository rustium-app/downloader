//! The title bar: the app's name on the left, then two glass pills on the
//! right (Paste, Pause all and Resume all; then search, TV, help,
//! appearance and Add link, the one filled tile). The title and the empty
//! space move the window.
//!
//! The window buttons follow the platform: on Windows the bar draws
//! Windows 11 caption buttons in the right corner (`premium::window_controls`);
//! on macOS the system's own traffic lights sit at the left, in the room the
//! bar's start padding leaves for them; on Linux the title bar's built-in
//! buttons are used.

use std::time::Duration;

use gpui_kit::assets::IconName;
use gpui_kit::component::input::Input;
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::component::StyledExt as _;
use gpui_kit::component::{ActiveTheme as _, Icon, Sizable as _, TitleBar, h_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use crate::app::{CONTEXT, FocusSearch, NewDownload, PasteLink, PauseAll, ResumeAll, RustiumApp, ToggleTheme};
use crate::tour::{self, Target};
use crate::icons::{self, Glyph};
use crate::{add_dialog, palette, premium, theme, tv};

/// Height of the unified title bar.
const BAR_HEIGHT: f32 = 40.;
/// Side of one icon tile inside a pill: small, as on a Mac toolbar.
const TILE: f32 = 26.;
/// Corner radius of a tile.
const TILE_RADIUS: f32 = 8.;
/// Size of the icons on the tiles.
const ICON: f32 = 14.;
/// Space between a pill's edge and its tiles.
const INSET: f32 = 2.;
/// Width of the search field while it is open.
const SEARCH_WIDTH: f32 = 168.;
/// Ink on the lavender key tile, dark enough to read on it.
const KEY_INK: u32 = 0x1B1535;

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
                        .child(app_mark(window))
                        .child(
                            // "Rustium" is always the brand's wordmark.
                            h_flex()
                                .min_w_0()
                                .gap(px(5.))
                                .child(icons::wordmark(13., cx))
                                .child(div().min_w_0().truncate().font_semibold().text_size(px(13.)).child("Downloader")),
                        ),
                )
                .child(
                    h_flex()
                        .h_full()
                        .flex_shrink_0()
                        .child(
                            h_flex()
                                .gap(px(8.))
                                // On Windows the title bar is a window-drag (caption) region and a
                                // press anywhere inside it starts a native move that swallows the
                                // release, so the buttons never see a click. Occluding the controls
                                // keeps the drag region out of the hit test here; the title and the
                                // empty space still move the window.
                                .occlude()
                                .child(transfer_pill(&marks, cx))
                                .child(tools_pill(app, window, &marks, cx)),
                        )
                        // Breathing room before the caption buttons (or the window's
                        // edge on macOS); it still moves the window.
                        .child(div().w(px(12.)).h_full())
                        .child(premium::window_controls(window, cx)),
                ),
        )
}

/// A glass pill holding a row of tiles.
fn pill(cx: &App) -> Div {
    premium::glass_pill(
        h_flex()
            .flex_shrink_0()
            .items_center()
            .p(px(INSET))
            .gap(px(INSET))
            // Concentric with the tiles inside: their radius plus the inset and edge.
            .rounded(px(TILE_RADIUS + INSET + 1.)),
        cx,
    )
}

/// Paste, then Pause all and Resume all.
fn transfer_pill(marks: &tour::Targets, cx: &mut Context<RustiumApp>) -> Div {
    let t = cx.theme();
    let dark = t.is_dark();
    // Under the pointer, pausing tints its tile neon amber and resuming
    // neon mint (the colour of incoming data); deeper in the light theme.
    let deepen = |c: Hsla| if dark { c } else { c.blend(black().opacity(0.3)) };
    let (amber, green) = (deepen(palette::spark_amber()), deepen(palette::download_ramp()[0]));
    pill(cx)
        .child(tour::mark(
            div().child(
                tip(tile("paste-link", Glyph::Paste, Fill::Plain, cx), "Paste link", Some(Box::new(PasteLink)))
                    .on_click(|_, window, cx| window.dispatch_action(Box::new(PasteLink), cx)),
            ),
            Target::Paste,
            marks,
        ))
        .child(hairline(cx))
        .child(tour::mark(
            h_flex()
                .gap(px(INSET))
                .child(
                    tip(tile("pause-all", Glyph::Pause, Fill::Tint(amber), cx), "Pause all", Some(Box::new(PauseAll)))
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.engine.pause_all();
                            cx.notify();
                        })),
                )
                .child(
                    tip(tile("resume-all", Glyph::Play, Fill::Tint(green), cx), "Resume all", Some(Box::new(ResumeAll)))
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.engine.resume_all();
                            cx.notify();
                        })),
                ),
            Target::PauseResume,
            marks,
        ))
}

/// Search, TV, the tour, appearance, then Add link as the filled key tile.
fn tools_pill(app: &RustiumApp, window: &Window, marks: &tour::Targets, cx: &mut Context<RustiumApp>) -> Div {
    let dark = cx.theme().is_dark();
    let add = cx.listener(|this, _, window, cx| add_dialog::open(this, window, cx));
    pill(cx)
        // Just ask: the orb opens the command bar.
        .child(
            tip(ask_tile(cx), "Just ask", Some(Box::new(crate::ask::OpenAsk)))
                .on_click(cx.listener(|this, _, window, cx| crate::ask::open(this, window, cx))),
        )
        .child(tour::mark(div().child(search(app, window, cx)), Target::Search, marks))
        .child(tour::mark(div().child(tv_tile(app, cx)), Target::Tv, marks))
        .child(tour::mark(
            div().child(
                tip(tile("help", Glyph::Help, Fill::Plain, cx), "Take the tour", None)
                    .on_click(cx.listener(|this, _, _, cx| tour::start(this, cx))),
            ),
            Target::Help,
            marks,
        ))
        .child(
            tip(
                tile("theme", if dark { Glyph::Today } else { Glyph::Moon }, Fill::Plain, cx),
                if dark { "Light appearance" } else { "Dark appearance" },
                Some(Box::new(ToggleTheme)),
            )
            .on_click(|_, _, cx| theme::toggle(cx)),
        )
        .child(tour::mark(div().child(key_tile(add)), Target::AddLink, marks))
}

/// How a tile fills: grey under the pointer, tinted under the pointer, or
/// lit with its tint all the time (a mode that is on).
#[derive(Clone, Copy)]
enum Fill {
    Plain,
    Tint(Hsla),
    Lit(Hsla),
}

/// One icon tile: a soft fill under the pointer and a firmer one while
/// pressed, on top of its resting fill. The icon keeps its own colours.
fn tile(id: &'static str, glyph: Glyph, fill: Fill, cx: &App) -> Stateful<Div> {
    let dark = cx.theme().is_dark();
    let (rest_bg, hover_bg, press_bg) = match fill {
        Fill::Plain if dark => (transparent_black(), white().opacity(0.08), white().opacity(0.12)),
        Fill::Plain => (transparent_black(), black().opacity(0.055), black().opacity(0.085)),
        Fill::Tint(c) => (transparent_black(), c.opacity(0.16), c.opacity(0.26)),
        Fill::Lit(c) if dark => (c.opacity(0.2), c.opacity(0.28), c.opacity(0.34)),
        Fill::Lit(c) => (c.opacity(0.28), c.opacity(0.36), c.opacity(0.42)),
    };
    div()
        .id(id)
        .size(px(TILE))
        .flex_shrink_0()
        .flex()
        .items_center()
        .justify_center()
        .bg(rest_bg)
        .rounded(px(TILE_RADIUS))
        .cursor_pointer()
        .hover(move |s| s.bg(hover_bg))
        .active(move |s| s.bg(press_bg))
        .child(icons::sized(glyph, ICON, cx))
}

/// Just ask's tile: the orb, still, where other tiles have an icon.
fn ask_tile(cx: &App) -> Stateful<Div> {
    let dark = cx.theme().is_dark();
    let (hover_bg, press_bg) =
        if dark { (white().opacity(0.08), white().opacity(0.12)) } else { (black().opacity(0.055), black().opacity(0.085)) };
    div()
        .id("ask")
        .size(px(TILE))
        .flex_shrink_0()
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(TILE_RADIUS))
        .cursor_pointer()
        .hover(move |s| s.bg(hover_bg))
        .active(move |s| s.bg(press_bg))
        .child(crate::ask::toolbar_face(dark))
}

/// A tooltip naming the tile, with its shortcut when it has one.
fn tip(el: Stateful<Div>, text: &'static str, action: Option<Box<dyn Action>>) -> Stateful<Div> {
    el.tooltip(move |window, cx| {
        let tooltip = Tooltip::new(text);
        match &action {
            Some(action) => tooltip.action(action.as_ref(), Some(CONTEXT)),
            None => tooltip,
        }
        .build(window, cx)
    })
}

/// A thin upright line between groups inside a pill.
fn hairline(cx: &App) -> Div {
    let line = if cx.theme().is_dark() { white().opacity(0.1) } else { black().opacity(0.08) };
    div().w(px(1.)).h(px(14.)).mx(px(3.)).bg(line)
}

/// The key action, Add link, as a filled neon tile: lavender lit from the
/// top, deepening into the ramp's violet, with a soft glow of its own colour.
fn key_tile(on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Stateful<Div> {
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
            .size(px(TILE))
            .flex_shrink_0()
            .flex()
            .items_center()
            .justify_center()
            .rounded(px(TILE_RADIUS))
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
            .child(Icon::new(IconName::Plus).size(px(15.))),
        "Add link",
        Some(Box::new(NewDownload)),
    )
}

/// Search: a tile at rest that opens into a field while it has the focus
/// or holds text. Ctrl+F opens it too.
fn search(app: &RustiumApp, window: &Window, cx: &mut Context<RustiumApp>) -> AnyElement {
    let dark = cx.theme().is_dark();
    let state = app.search.read(cx);
    let focused = state.focus_handle(cx).is_focused(window);
    if !focused && state.value().is_empty() {
        return tip(tile("search", Glyph::Search, Fill::Plain, cx), "Search", Some(Box::new(FocusSearch)))
            .on_click(cx.listener(|this, _, window, cx| this.search.update(cx, |state, cx| state.focus(window, cx))))
            .into_any_element();
    }
    let field = if dark { white().opacity(0.06) } else { white().opacity(0.9) };
    // The focus line is the sprint's lavender.
    let edge = if focused { palette::lavender().opacity(0.7) } else { transparent_black() };
    div()
        .id("search-open")
        .h(px(TILE))
        .w(px(SEARCH_WIDTH))
        .flex_shrink_0()
        .rounded(px(TILE_RADIUS))
        .border_1()
        .border_color(edge)
        .bg(field)
        .overflow_hidden()
        .child(
            Input::new(&app.search)
                .appearance(false)
                .small()
                .h(px(TILE - 2.))
                .cleanable(true)
                .prefix(icons::sized(Glyph::Search, 14., cx)),
        )
        // Opens with a short ease-out, no overshoot.
        .with_animation(
            "search-opening",
            Animation::new(Duration::from_millis(180)).with_easing(ease_out_quint()),
            |el, t| el.w(px(TILE + (SEARCH_WIDTH - TILE) * t)),
        )
        .into_any_element()
}

/// The Downloader's own mark: the block R from gold to burgundy with a rose
/// foot, on its dark tile, 24 px across. The pictures are copies of the brand
/// kit's icons/rustium-downloader/icon-<size>.png, one drawn for each common
/// Windows scale (100% 24, 125% 30, 150% 36, 200% 48, 250% 60, 300% 72), so
/// the mark takes the one made for this screen and is never stretched.
fn app_mark(window: &Window) -> impl IntoElement {
    const MARK: f32 = 24.;
    const SIZES: [(u32, &[u8]); 6] = [
        (24, include_bytes!("../assets/brand/downloader/icon-24.png")),
        (30, include_bytes!("../assets/brand/downloader/icon-30.png")),
        (36, include_bytes!("../assets/brand/downloader/icon-36.png")),
        (48, include_bytes!("../assets/brand/downloader/icon-48.png")),
        (60, include_bytes!("../assets/brand/downloader/icon-60.png")),
        (72, include_bytes!("../assets/brand/downloader/icon-72.png")),
    ];
    static MARKS: std::sync::OnceLock<Vec<std::sync::Arc<Image>>> = std::sync::OnceLock::new();
    let marks = MARKS.get_or_init(|| {
        SIZES.iter().map(|(_, bytes)| std::sync::Arc::new(Image::from_bytes(ImageFormat::Png, bytes.to_vec()))).collect()
    });
    let pixels = MARK * window.scale_factor();
    let nearest = SIZES
        .iter()
        .enumerate()
        .min_by(|a, b| (a.1.0 as f32 - pixels).abs().total_cmp(&(b.1.0 as f32 - pixels).abs()))
        .map_or(0, |(i, _)| i);
    img(marks[nearest].clone()).size(px(MARK)).flex_shrink_0()
}

/// The TV tile: shares finished media on the home network. It stays lit
/// while the list is in stream mode, and a green dot shows while sharing is on.
fn tv_tile(app: &RustiumApp, cx: &mut Context<RustiumApp>) -> Stateful<Div> {
    let sharing = app.cast.is_some();
    let choosing = app.stream_select;
    let lav = palette::lavender();
    tip(
        tile("tv", Glyph::Tv, if choosing { Fill::Lit(lav) } else { Fill::Plain }, cx),
        if choosing {
            "Stop choosing what to stream"
        } else if sharing {
            "Sharing on your Wi-Fi. Click for the address"
        } else {
            "Choose what to watch on a TV or phone"
        },
        None,
    )
    .relative()
    .on_click(cx.listener(|this, _, window, cx| tv::open(this, window, cx)))
    .when(sharing, |this| {
        this.child(
            div()
                .absolute()
                .top(px(4.))
                .right(px(4.))
                .size(px(5.))
                .rounded_full()
                .bg(palette::done()),
        )
    })
}
