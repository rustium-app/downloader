//! The bar on screen: the orb at the left with the field and its answer
//! beside it, the suggestions under them, and a line about voice at the foot.

use std::time::Duration;

use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::input::Input;
use gpui_kit::component::kbd::Kbd;
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::component::{ActiveTheme as _, Sizable as _, StyledExt as _, h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use super::face::{Cue, Mood};
use super::intent::Intent;
use super::model::{ARCHIVE_BYTES, Status};
use super::CONTEXT;
use crate::app::RustiumApp;
use crate::icons::{self, Glyph};
use crate::palette;

const WIDTH: f32 = 560.;
const ORB: f32 = 56.;

/// The voice model's size as the bar gives it: "29 MB".
fn model_size() -> String {
    t!("unit-mb", value = ARCHIVE_BYTES / 1_000_000)
}

fn glyph(intent: Intent) -> Glyph {
    match intent {
        Intent::PauseAll | Intent::Pause(_) => Glyph::Pause,
        Intent::ResumeAll | Intent::Resume(_) => Glyph::Play,
        Intent::Cancel(_) => Glyph::Close,
        Intent::Finish(_) => Glyph::Hourglass,
        Intent::Left => Glyph::Left,
        Intent::DownloadCopied => Glyph::Paste,
        Intent::Stream(_) | Intent::PickStream => Glyph::Tv,
        Intent::OpenFolder(_) => Glyph::Folder,
        Intent::Limit(_) => Glyph::Speed,
        Intent::OnlyWifi => Glyph::Wifi,
        Intent::EveryNetwork => Glyph::Connections,
        Intent::Help => Glyph::Help,
    }
}

/// The bar, over the whole window.
pub fn render(app: &mut RustiumApp, window: &mut Window, cx: &mut Context<RustiumApp>) -> impl IntoElement {
    let dark = cx.theme().is_dark();
    let (mood, stamp) = super::mood(app, cx);
    let level = app.ask.speech.read(cx).levels().last().unwrap_or(0.0);
    app.ask.cue.set(Cue { mood, level, stamp, well: !dark });

    let theme = cx.theme();
    let (fg, muted) = (theme.foreground, theme.muted_foreground);
    let (panel_bg, edge, rule, lit) = if dark {
        (palette::card().opacity(0.97), white().opacity(0.09), white().opacity(0.07), white().opacity(0.06))
    } else {
        (white().opacity(0.97), black().opacity(0.08), black().opacity(0.07), white())
    };

    let orb = div()
        .id("ask-orb")
        .size(px(ORB))
        .flex_shrink_0()
        .rounded_full()
        .cursor_pointer()
        .child(app.ask.orb.clone())
        // The pointer stays on the face after a press, so the tip would sit over
        // "Listening": it shows only while the face waits to be pressed.
        .when(!matches!(mood, Mood::Listening | Mood::Thinking), |orb| {
            orb.tooltip(|window, cx| Tooltip::new(t!("ask-orb-tip", keys = super::talk_keys())).build(window, cx))
        })
        // One press listens, the next answers: nothing waits for the button to come up.
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(|app, _, window, cx| {
                cx.stop_propagation();
                super::press_orb(app, window, cx);
            }),
        );

    let status_line = match (mood, &app.ask.reply) {
        (Mood::Listening, _) => Some((t!("ask-listening"), true)),
        (Mood::Thinking, _) if app.ask.speech.read(cx).status().is_active() => Some((t!("ask-thinking"), true)),
        (_, Some(reply)) => Some(reply.clone()),
        _ => None,
    };
    let reply = status_line.map(|(text, ok)| {
        let color = if ok { fg.opacity(0.82) } else if dark { palette::spark_amber() } else { palette::spark_amber().blend(black().opacity(0.35)) };
        div()
            .id("ask-reply")
            // Lines up with the input's text, past its own padding.
            .pl(px(11.))
            .text_size(px(12.5))
            .text_color(color)
            .truncate()
            .child(text)
            .with_animation("ask-reply-in", Animation::new(Duration::from_millis(220)).with_easing(ease_out_quint()), |el, t| {
                el.opacity(t)
            })
    });

    let head = h_flex()
        .gap(px(14.))
        .p(px(14.))
        .items_center()
        .child(orb)
        .child(
            v_flex()
                .flex_1()
                .min_w_0()
                .gap(px(4.))
                .child(Input::new(&app.ask.input).appearance(false).large())
                .children(reply),
        );

    // The offer stands until the user says yes; while the model comes, the footer shows it.
    let body = if app.ask.offer && matches!(app.ask.model.status(), Status::Missing | Status::Failed(_)) {
        offer(app, muted, cx).into_any_element()
    } else {
        suggestions(app, dark, fg, cx).into_any_element()
    };

    let panel = v_flex()
        .id("ask-bar")
        .key_context(CONTEXT)
        .on_action(cx.listener(super::on_up))
        .on_action(cx.listener(super::on_down))
        .on_action(cx.listener(super::on_run))
        .on_action(cx.listener(super::on_close))
        .on_key_up(cx.listener(|app, event: &KeyUpEvent, window, cx| {
            if event.keystroke.key == "k" {
                super::key_up(app, window, cx);
            }
        }))
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .occlude()
        .w(px(WIDTH))
        .max_w(relative(0.92))
        .mt(px(72.))
        .rounded(px(14.))
        .bg(panel_bg)
        .border_1()
        .border_color(edge)
        .shadow(vec![
            BoxShadow { color: lit, offset: point(px(0.), px(1.)), blur_radius: px(0.), spread_radius: px(0.), inset: true },
            BoxShadow { color: black().opacity(if dark { 0.6 } else { 0.18 }), offset: point(px(0.), px(18.)), blur_radius: px(48.), spread_radius: px(-12.), inset: false },
        ])
        .overflow_hidden()
        .child(head)
        .child(div().h(px(1.)).bg(rule))
        .child(body)
        .child(div().h(px(1.)).bg(rule))
        .child(footer(app, muted, cx))
        .with_animation("ask-open", Animation::new(Duration::from_millis(180)).with_easing(ease_out_quint()), |el, t| {
            el.opacity(t).mt(px(72. + 8. * (1. - t)))
        });

    let _ = window;
    div()
        .id("ask-scrim")
        .absolute()
        .top_0()
        .left_0()
        .size_full()
        .flex()
        .flex_col()
        .items_center()
        .bg(black().opacity(if dark { 0.45 } else { 0.16 }))
        .occlude()
        .on_mouse_down(MouseButton::Left, cx.listener(|app, _, window, cx| super::close(app, window, cx)))
        .child(panel)
}

/// The suggestions: what the words mean, then what fits them.
fn suggestions(app: &RustiumApp, dark: bool, fg: Hsla, cx: &mut Context<RustiumApp>) -> impl IntoElement {
    let lit = if dark { palette::lavender().opacity(0.14) } else { palette::lavender().opacity(0.2) };
    let hover = if dark { white().opacity(0.05) } else { black().opacity(0.04) };
    let rows = app.ask.suggestions.iter().enumerate().map(|(ix, command)| {
        let chosen = ix == app.ask.highlight;
        let intent = command.intent;
        h_flex()
            .id(("ask-row", ix))
            .h(px(34.))
            .px(px(10.))
            .gap(px(10.))
            .rounded(px(8.))
            .cursor_pointer()
            .when(chosen, |this| this.bg(lit))
            .when(!chosen, |this| this.hover(move |s| s.bg(hover)))
            .on_click(cx.listener(move |app, _, window, cx| super::perform(app, intent, window, cx)))
            .child(icons::sized(glyph(intent), 14., cx))
            .child(div().flex_1().min_w_0().truncate().text_size(px(13.)).text_color(fg).child(command.label.clone()))
            .when(chosen, |this| this.child(Kbd::label(t!("key-enter"))))
    });
    v_flex()
        .p(px(6.))
        .gap(px(1.))
        .children(rows)
        .when(app.ask.suggestions.is_empty(), |this| {
            this.child(
                div()
                    .px(px(10.))
                    .py(px(9.))
                    .text_size(px(12.5))
                    .text_color(fg.opacity(0.6))
                    // The reply already gives the hint after a command that didn't fit.
                    .child(if app.ask.reply.is_some() {
                        t!("ask-no-fit")
                    } else {
                        t!("ask-no-fit-try", first = t!("ask-example-pause-all"), second = t!("ask-example-what-is-left"))
                    }),
            )
        })
}

/// The card that asks before fetching the voice model.
fn offer(app: &RustiumApp, muted: Hsla, cx: &mut Context<RustiumApp>) -> impl IntoElement {
    let size = model_size();
    let failed = matches!(app.ask.model.status(), Status::Failed(_));
    v_flex()
        .p(px(16.))
        .gap(px(10.))
        .child(div().text_size(px(14.)).font_semibold().child(t!("ask-offer-title")))
        .child(div().text_size(px(12.5)).text_color(muted).child(t!("ask-offer-text", size = size.as_str())))
        .child(
            h_flex()
                .gap(px(8.))
                .child(
                    Button::new("ask-get-voice")
                        .primary()
                        .small()
                        .label(if failed { t!("ask-offer-retry", size = size.as_str()) } else { t!("ask-offer-turn-on", size = size.as_str()) })
                        .tooltip(t!("ask-offer-turn-on-tip"))
                        .on_click(cx.listener(|app, _, _, cx| super::get_voice(app, cx))),
                )
                .child(
                    Button::new("ask-not-now")
                        .ghost()
                        .small()
                        .label(t!("ask-offer-not-now"))
                        .tooltip(t!("ask-offer-not-now-tip", key = t!("key-esc")))
                        .on_click(cx.listener(|app, _, _, cx| {
                            app.ask.offer = false;
                            cx.notify();
                        })),
                ),
        )
}

/// The foot: how to talk (or turn voice on) and the keys.
fn footer(app: &RustiumApp, muted: Hsla, cx: &mut Context<RustiumApp>) -> impl IntoElement {
    let link = |id: &'static str, text: String, tip: String| {
        div()
            .id(id)
            .text_color(palette::lavender())
            .cursor_pointer()
            .hover(|s| s.opacity(0.8))
            .tooltip(move |window, cx| Tooltip::new(tip.clone()).build(window, cx))
            .child(text)
    };
    let listening = app.ask.talk.is_some();
    let voice: AnyElement = match app.ask.model.status() {
        // While it listens: how to finish.
        Status::Ready if listening => div().child(t!("ask-voice-stop")).into_any_element(),
        Status::Ready => h_flex()
            .gap(px(10.))
            .child(t!("ask-voice-how", keys = super::talk_keys()))
            .child(
                link("ask-voice-off", t!("ask-voice-off"), t!("ask-voice-off-tip"))
                    .on_click(cx.listener(|app, _, _, cx| super::remove_voice(app, cx))),
            )
            .into_any_element(),
        Status::Getting(done) => {
            let share = (done as f32 / ARCHIVE_BYTES as f32).clamp(0.0, 1.0);
            h_flex()
                .gap(px(10.))
                .child(t!("ask-voice-getting", percent = (share * 100.0).round() as u64))
                .child(
                    div().w(px(120.)).h(px(3.)).rounded_full().bg(muted.opacity(0.2)).child(
                        div().h_full().w(relative(share)).rounded_full().bg(linear_gradient(
                            90.,
                            linear_color_stop(palette::download_ramp()[0], 0.),
                            linear_color_stop(palette::download_ramp()[4], 1.),
                        )),
                    ),
                )
                .into_any_element()
        }
        Status::Checking => div().child(t!("ask-voice-checking")).into_any_element(),
        Status::Missing | Status::Failed(_) => link("ask-voice-on", t!("ask-voice-on", size = model_size()), t!("ask-voice-on-tip"))
            .on_click(cx.listener(|app, _, _, cx| {
                app.ask.offer = true;
                cx.notify();
            }))
            .into_any_element(),
    };
    h_flex()
        .px(px(14.))
        .py(px(8.))
        .gap(px(12.))
        .justify_between()
        .text_size(px(11.5))
        .text_color(muted)
        .child(voice)
        .child(
            h_flex()
                .gap(px(10.))
                .flex_shrink_0()
                .child(t!("ask-keys-choose", keys = "\u{2191}\u{2193}"))
                .child(t!("ask-keys-run", key = t!("key-enter")))
                .child(if listening { t!("ask-keys-cancel", key = t!("key-esc")) } else { t!("ask-keys-close", key = t!("key-esc")) }),
        )
}

/// Glim on the title bar's Just ask button: its small drawing (a ring, two
/// crossed lines and the eyes), turning slowly as the window draws (see
/// `OrbView::riding`).
pub fn toolbar_face(app: &RustiumApp, dark: bool) -> impl IntoElement {
    app.ask.toolbar_cue.set(Cue { well: !dark, ..Cue::default() });
    div().size(px(18.)).rounded_full().child(app.ask.toolbar_orb.clone())
}
