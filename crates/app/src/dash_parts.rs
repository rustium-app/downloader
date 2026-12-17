//! The building blocks of the dashboard: cards, figures in the Rustium block
//! font, stat tiles and the fine lines of light.

use gpui_kit::component::{ActiveTheme as _, StyledExt as _, h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use crate::charts;
use crate::icons::{self, Glyph};
use crate::palette;
use crate::plot::{Ink, light_strands};

/// The card's own colour, also used inside charts to cut lines into a fill.
fn card_color(dark: bool) -> Hsla {
    if dark { palette::card() } else { white() }
}

pub fn ink(cx: &App) -> Ink {
    let t = cx.theme();
    Ink { dark: t.is_dark(), text: t.foreground, muted: t.muted_foreground, card: card_color(t.is_dark()) }
}

/// A card's shadow: a soft drop and a fine line of light along the top edge.
pub fn card_shadows(dark: bool) -> Vec<BoxShadow> {
    vec![
        BoxShadow {
            color: black().opacity(if dark { 0.3 } else { 0.05 }),
            offset: point(px(0.), px(2.)),
            blur_radius: px(8.),
            spread_radius: px(0.),
            inset: false,
        },
        BoxShadow {
            color: white().opacity(if dark { 0.06 } else { 0.9 }),
            offset: point(px(0.), px(1.)),
            blur_radius: px(0.),
            spread_radius: px(0.),
            inset: true,
        },
    ]
}

/// A card: near black on the black page, white on the light one.
pub fn card(cx: &App) -> Div {
    let dark = cx.theme().is_dark();
    v_flex()
        .relative()
        .min_w_0()
        .p(px(14.))
        .rounded(px(14.))
        .bg(card_color(dark))
        .border_1()
        .border_color(if dark { white().opacity(0.09) } else { black().opacity(0.07) })
        .shadow(card_shadows(dark))
}

pub fn title(text: impl Into<SharedString>) -> Div {
    div().text_size(px(12.5)).line_height(px(17.)).font_medium().truncate().child(text.into())
}

/// A quieter line under a title or figure.
pub fn note(text: impl Into<SharedString>, cx: &App) -> Div {
    div().text_size(px(11.)).line_height(px(15.)).truncate().text_color(cx.theme().muted_foreground).child(text.into())
}

/// Text whose colour runs from one end to the other, letter by letter.
fn blend_text(text: String, from: Hsla, to: Hsla) -> StyledText {
    let letters = text.chars().count().max(2) - 1;
    let colors: Vec<_> = text
        .char_indices()
        .enumerate()
        .map(|(i, (at, c))| {
            let color = from.blend(to.opacity(i as f32 / letters as f32));
            (at..at + c.len_utf8(), HighlightStyle { color: Some(color), ..Default::default() })
        })
        .collect();
    StyledText::new(text).with_highlights(colors)
}

/// Numbers in the block font with their units small beside them: "12.4 GB",
/// "2 min 5 s". `glow`: two colours the numbers run between.
pub fn figure(text: &str, size: f32, glow: Option<(Hsla, Hsla)>, cx: &App) -> Div {
    let muted = cx.theme().muted_foreground;
    let numbers = text.split(' ').filter(|w| is_number(w)).count();
    let mut seen = 0;
    let words = text.split(' ').map(|word| {
        // A lone word such as "None" takes the number's place.
        if !is_number(word) && numbers > 0 {
            return div().text_size(px((size * 0.52).max(11.))).font_medium().text_color(muted).child(word.to_string());
        }
        let word_style = div().text_size(px(size)).line_height(relative(1.2)).font_bold();
        let word_style = if numbers > 0 { word_style.font_family(palette::FIGURES_FONT) } else { word_style };
        seen += 1;
        match glow {
            Some((from, to)) => {
                // The colours run on from one number to the next.
                let along = |n: usize| from.blend(to.opacity(n as f32 / numbers.max(1) as f32));
                word_style.child(blend_text(word.to_string(), along(seen - 1), along(seen)))
            }
            None => word_style.child(word.to_string()),
        }
    });
    h_flex().items_baseline().gap(px(2.)).whitespace_nowrap().children(words)
}

fn is_number(word: &str) -> bool {
    word.starts_with(|c: char| c.is_ascii_digit())
}

/// One statistic in the bento grid.
pub struct Tile {
    pub icon: Glyph,
    pub label: &'static str,
    pub value: String,
    pub note: String,
    pub color: Hsla,
    /// Second colour, for the few numbers that stand out.
    pub glow: Option<Hsla>,
    /// Recent values, drawn as a tiny line beside the number.
    pub trend: Vec<f32>,
}

pub fn tile(t: Tile, cx: &App) -> Div {
    let trend = t.trend.iter().any(|v| *v > 0.0).then(|| charts::trend(t.trend, t.color));
    card(cx)
        .flex_1()
        .h(px(86.))
        .p(px(12.))
        .rounded(px(12.))
        .justify_between()
        .child(
            h_flex()
                .gap_1p5()
                .child(icons::sized(t.icon, 14., cx))
                .child(note(t.label, cx).min_w_0()),
        )
        .child(
            v_flex()
                .child(
                    h_flex()
                        .justify_between()
                        .gap_2()
                        .overflow_hidden()
                        .child(figure(&t.value, 18., t.glow.map(|g| (t.color, g)), cx).flex_shrink_0())
                        .when_some(trend, |this, trend| this.child(div().h(px(18.)).flex_1().min_w_0().max_w(px(46.)).child(trend))),
                )
                .child(note(t.note, cx)),
        )
}

/// A number over its share drawn as fine lines of light.
pub fn stack(value: String, label: &'static str, share: f64, ramp: [Hsla; 3], cx: &App) -> Div {
    let ink = ink(cx);
    v_flex()
        .flex_1()
        .min_w_0()
        .child(figure(&value, 20., None, cx))
        .child(note(label, cx))
        .child(div().flex_1().min_h_0().pt_2().child(light_strands(share, ramp, ink)))
}

/// A short plain sentence about a card's numbers, set apart at its foot.
pub fn remark(icon: Glyph, text: String, cx: &App) -> Div {
    h_flex()
        .mt_2()
        .gap_1p5()
        .child(icons::sized(icon, 14., cx))
        .child(note(text, cx).min_w_0())
}

/// A name, its amount and a thin bar for its share.
pub fn share_row(name: String, amount: String, share: f32, color: Hsla, cx: &App) -> Div {
    let muted = cx.theme().muted_foreground;
    let bar = linear_gradient(90., linear_color_stop(color.opacity(0.35), 0.), linear_color_stop(color, 1.));
    v_flex()
        .gap_1()
        .child(
            h_flex()
                .justify_between()
                .gap_2()
                .text_size(px(11.5))
                .line_height(px(16.))
                .child(div().min_w_0().truncate().child(name))
                .child(div().flex_shrink_0().text_color(muted).child(amount)),
        )
        .child(
            div()
                .w_full()
                .h(px(3.))
                .rounded_full()
                .bg(muted.opacity(0.16))
                .child(div().h_full().w(relative(share.clamp(0.012, 1.0))).rounded_full().bg(bar)),
        )
}
