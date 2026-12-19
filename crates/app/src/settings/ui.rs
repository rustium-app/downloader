//! The parts every Settings page is made of: the page heading, cards of
//! rows, and the small controls at the end of a row (switch, choice pills,
//! number stepper, folder picker). Same materials as the dashboard: near
//! black cards on the black page, white ones on the light page.

use std::path::{Path, PathBuf};

use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::switch::Switch;
use gpui_kit::component::{ActiveTheme as _, Disableable as _, Sizable as _, StyledExt as _, h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use crate::dash_parts;
use crate::icons::{self, Glyph};
use crate::palette;

/// The page behind the cards: pure black in the dark look.
pub fn page_color(cx: &App) -> Hsla {
    if cx.theme().is_dark() { palette::page() } else { cx.theme().muted }
}

fn hairline(cx: &App) -> Hsla {
    if cx.theme().is_dark() { white().opacity(0.07) } else { black().opacity(0.07) }
}

/// A page's heading: its name, one quiet line under it and a short thread
/// of the download ramp's light.
pub fn heading(title: impl Into<SharedString>, line: impl Into<SharedString>, cx: &App) -> Div {
    let ramp = palette::download_ramp();
    v_flex()
        .gap(px(4.))
        .pb(px(8.))
        .child(div().text_size(px(20.)).line_height(px(26.)).font_semibold().child(title.into()))
        .child(div().text_size(px(12.5)).line_height(px(18.)).text_color(cx.theme().muted_foreground).child(line.into()))
        .child(
            div()
                .mt(px(6.))
                .w(px(56.))
                .h(px(1.5))
                .rounded_full()
                .bg(linear_gradient(90., linear_color_stop(ramp[0], 0.), linear_color_stop(ramp[4].opacity(0.), 1.))),
        )
}

/// A card holding rows, with an optional title row of its own.
pub fn card(title: Option<String>, cx: &App) -> Div {
    dash_parts::card(cx)
        .p(px(0.))
        .gap(px(0.))
        .when_some(title, |this, title| {
            this.child(
                div()
                    .px(px(14.))
                    .pt(px(12.))
                    .pb(px(4.))
                    .text_size(px(12.5))
                    .font_semibold()
                    .child(title),
            )
        })
}

/// One row of a card: what it is and a quieter line on the left, the control
/// on the right. Rows after the first get a hairline above.
pub fn row(first: bool, title: impl IntoElement, note: Option<SharedString>, control: impl IntoElement, cx: &App) -> Div {
    let muted = cx.theme().muted_foreground;
    h_flex()
        .px(px(14.))
        .py(px(10.))
        .gap(px(16.))
        .justify_between()
        .when(!first, |this| this.border_t_1().border_color(hairline(cx)))
        .child(
            v_flex()
                .flex_1()
                .min_w_0()
                .gap(px(2.))
                .child(div().text_size(px(13.)).line_height(px(18.)).child(title))
                .when_some(note, |this, note| {
                    this.child(div().text_size(px(11.5)).line_height(px(16.)).text_color(muted).child(note))
                }),
        )
        .child(h_flex().flex_shrink_0().gap(px(6.)).child(control))
}

/// A row with only words: an explanation inside a card.
pub fn text_row(first: bool, text: impl Into<SharedString>, cx: &App) -> Div {
    div()
        .px(px(14.))
        .py(px(10.))
        .when(!first, |this| this.border_t_1().border_color(hairline(cx)))
        .text_size(px(12.))
        .line_height(px(18.))
        .text_color(cx.theme().muted_foreground)
        .child(text.into())
}

/// An on/off switch that calls `on_change` with the new value.
pub fn switch(id: impl Into<ElementId>, on: bool, on_change: impl Fn(bool, &mut Window, &mut App) + 'static) -> Switch {
    Switch::new(id).small().checked(on).on_click(move |checked, window, cx| on_change(*checked, window, cx))
}

/// Choice pills: one of a few values, the chosen one lit.
pub fn choices<T: Copy + PartialEq + 'static>(
    id: &'static str,
    options: &[(T, SharedString)],
    current: T,
    on_pick: impl Fn(T, &mut Window, &mut App) + 'static,
    cx: &App,
) -> Div {
    let dark = cx.theme().is_dark();
    let (track, on_bg, hover) = if dark {
        (white().opacity(0.05), white().opacity(0.13), white().opacity(0.07))
    } else {
        (black().opacity(0.045), white(), black().opacity(0.04))
    };
    let (fg, muted) = (cx.theme().foreground, cx.theme().muted_foreground);
    let on_pick = std::rc::Rc::new(on_pick);
    h_flex().p(px(2.)).gap(px(2.)).rounded(px(8.)).bg(track).children(options.iter().enumerate().map(|(ix, (value, label))| {
        let value = *value;
        let chosen = value == current;
        let on_pick = on_pick.clone();
        div()
            .id((id, ix))
            .h(px(24.))
            .px(px(10.))
            .flex()
            .items_center()
            .rounded(px(6.))
            .text_size(px(12.))
            .cursor_pointer()
            .text_color(if chosen { fg } else { muted })
            .when(chosen, |this| {
                this.bg(on_bg).font_medium().shadow(vec![BoxShadow {
                    color: black().opacity(if dark { 0.4 } else { 0.08 }),
                    offset: point(px(0.), px(1.)),
                    blur_radius: px(2.),
                    spread_radius: px(0.),
                    inset: false,
                }])
            })
            .when(!chosen, |this| this.hover(move |s| s.bg(hover)))
            .on_click(move |_, window, cx| on_pick(value, window, cx))
            .child(label.clone())
    }))
}

/// A number with a minus and a plus button that step by one, kept within `min..=max`.
pub fn stepper(
    id: &'static str,
    value: u64,
    min: u64,
    max: u64,
    shown: impl Into<SharedString>,
    on_change: impl Fn(u64, &mut Window, &mut App) + 'static,
    cx: &App,
) -> Div {
    let on_change = std::rc::Rc::new(on_change);
    let button = |key: &'static str, label: &'static str, to: u64, enabled: bool| {
        let on_change = on_change.clone();
        Button::new((id, if key == "-" { 0usize } else { 1usize }))
            .ghost()
            .xsmall()
            .w(px(24.))
            .h(px(24.))
            .label(label)
            .disabled(!enabled)
            .on_click(move |_, window, cx| on_change(to, window, cx))
    };
    let dark = cx.theme().is_dark();
    let on_wheel = on_change.clone();
    h_flex()
        // The wheel turns the number one step a notch.
        .on_scroll(move |event, window, cx| {
            let steps = crate::wheel::steps(event);
            let to = crate::wheel::nudge(value as f64, steps, 1., (min as f64, max as f64)) as u64;
            if steps != 0 && to != value {
                cx.stop_propagation();
                on_wheel(to, window, cx);
            }
        })
        .h(px(28.))
        .p(px(2.))
        .gap(px(2.))
        .rounded(px(8.))
        .bg(if dark { white().opacity(0.05) } else { black().opacity(0.045) })
        .child(button("-", "\u{2212}", value.saturating_sub(1).max(min), value > min))
        .child(
            div()
                .min_w(px(44.))
                .text_center()
                .text_size(px(12.5))
                .font_medium()
                .font_features(crate::premium::tabular())
                .child(shown.into()),
        )
        .child(button("+", "+", (value + 1).min(max), value < max))
}

/// A folder: where it is, and buttons to choose another, open it, or (for a
/// kind's own folder) go back to the main one.
pub fn folder_control(
    id: &'static str,
    path: &Path,
    own: bool,
    on_pick: impl Fn(Option<PathBuf>, &mut Window, &mut App) + 'static,
    cx: &App,
) -> Div {
    let muted = cx.theme().muted_foreground;
    let on_pick = std::rc::Rc::new(on_pick);
    let shown = path.display().to_string();
    let reveal = path.to_path_buf();
    let choose = on_pick.clone();
    h_flex()
        .gap(px(6.))
        .child(
            div()
                .max_w(px(220.))
                .truncate()
                .text_size(px(12.))
                .text_color(muted)
                .child(shown),
        )
        .child(
            Button::new((id, 0usize))
                .xsmall()
                .outline()
                .label(t!("settings-folder-change"))
                .tooltip(t!("settings-folder-change-tip"))
                .on_click(move |_, window, cx| pick_folder(choose.clone(), window, cx)),
        )
        .child(
            icons::icon_button((id, 1usize), Glyph::Folder, cx)
                .tooltip(t!("settings-folder-open-tip"))
                .on_click(move |_, _, cx| cx.reveal_path(&reveal)),
        )
        .when(own, |this| {
            let reset = on_pick.clone();
            this.child(
                icons::icon_button((id, 2usize), Glyph::Close, cx)
                    .tooltip(t!("settings-folder-reset-tip"))
                    .on_click(move |_, window, cx| reset(None, window, cx)),
            )
        })
}

/// What runs once a folder is picked (None: the picker was closed).
type OnPicked = std::rc::Rc<dyn Fn(Option<PathBuf>, &mut Window, &mut App)>;

/// Asks the system for a folder, then hands it over.
fn pick_folder(done: OnPicked, window: &mut Window, cx: &mut App) {
    let paths = cx.prompt_for_paths(PathPromptOptions {
        files: false,
        directories: true,
        multiple: false,
        prompt: Some(t!("settings-folder-pick").into()),
    });
    window
        .spawn(cx, async move |cx| {
            if let Ok(Ok(Some(mut picked))) = paths.await {
                if let Some(path) = picked.pop() {
                    cx.update(|window, cx| done(Some(path), window, cx)).ok();
                }
            }
        })
        .detach();
}

/// A small button that opens a web page.
pub fn link_button(id: impl Into<ElementId>, label: impl Into<SharedString>, url: &'static str, cx: &App) -> Button {
    Button::new(id)
        .xsmall()
        .outline()
        .child(icons::with_label(Glyph::Link, label, cx))
        .tooltip(url)
        .on_click(move |_, _, cx| cx.open_url(url))
}
