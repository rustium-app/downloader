//! The main pane: a large title with a live summary, then the downloads,
//! or a friendly empty state when there is nothing to show.

use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::{ActiveTheme as _, h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use gpui_kit::component::StyledExt as _;
use gpui_kit::assets::IconName;

use crate::app::{Filter, PasteLink, RustiumApp, is_active};
use crate::tour::{self, Target};
use crate::icons::{self, Glyph};
use crate::{add_dialog, format, row};

pub fn render(app: &RustiumApp, window: &mut Window, cx: &mut Context<RustiumApp>) -> impl IntoElement {
    let visible = app.visible();
    let active = app.downloads.iter().filter(|d| is_active(&d.state)).count();
    let speed = app.total_speed();
    let t = cx.theme();
    let muted = t.muted_foreground;

    let summary = if app.stream_select {
        t!("list-stream-order-hint")
    } else if app.downloads.is_empty() {
        t!("list-ready")
    } else if active == 0 {
        t!("list-items", count = visible.len())
    } else {
        t!("list-downloading", count = active, speed = format::speed(speed))
    };

    let list = v_flex()
        .flex_1()
        .min_h_0()
        .child(
            h_flex()
                .px_6()
                .pt_5()
                .pb_3()
                .justify_between()
                .child(
                    v_flex()
                        .gap_0p5()
                        .child(div().text_xl().font_semibold().child(if app.stream_select {
                            t!("list-stream-title")
                        } else {
                            app.filter.title()
                        }))
                        .child(div().text_sm().text_color(muted).child(summary)),
                ),
        )
        .map(|this| {
            if visible.is_empty() {
                this.child(empty_state(app, cx))
            } else {
                let rows: Vec<AnyElement> = visible
                    .iter()
                    .map(|d| row::render(app, d, window, cx).into_any_element())
                    .collect();
                this.child(
                    div()
                        .id("downloads")
                        .flex_1()
                        .min_h_0()
                        .overflow_y_scroll()
                        .child(v_flex().px_4().pb_4().gap_1().children(rows)),
                )
            }
        });
    tour::mark(list, Target::List, &app.tour_targets)
}

fn empty_state(app: &RustiumApp, cx: &mut Context<RustiumApp>) -> impl IntoElement {
    let t = cx.theme();
    let filtered = app.filter != Filter::All || !app.query.is_empty() || app.stream_select;
    let (title, body) = if app.stream_select {
        (t!("list-empty-stream-title"), t!("list-empty-stream"))
    } else if filtered {
        (t!("list-empty-filtered-title"), t!("list-empty-filtered"))
    } else {
        (t!("list-empty-title"), t!("list-empty"))
    };
    let body = crate::menus::native_keys(&body);
    let dark = t.is_dark();
    let glow = crate::premium::ramp_at(0.5);
    v_flex()
        .flex_1()
        .items_center()
        .justify_center()
        .gap_3()
        .pb_12()
        .child(
            // An icon card, as on the brand board, with a faint neon glow.
            div()
                .size(px(72.))
                .rounded(px(20.))
                .bg(if dark { crate::palette::card() } else { white() })
                .border_1()
                .border_color(if dark { white().opacity(0.1) } else { black().opacity(0.08) })
                .shadow(vec![
                    BoxShadow { color: glow.opacity(if dark { 0.22 } else { 0.18 }), offset: point(px(0.), px(8.)), blur_radius: px(28.), spread_radius: px(-6.), inset: false },
                    BoxShadow { color: white().opacity(if dark { 0.06 } else { 0.7 }), offset: point(px(0.), px(1.)), blur_radius: px(0.), spread_radius: px(0.), inset: true },
                ])
                .flex()
                .items_center()
                .justify_center()
                .child(icons::sized(Glyph::Download, 36., cx)),
        )
        .child(div().text_lg().font_semibold().child(title))
        .child(div().text_sm().text_color(t.muted_foreground).child(body))
        .when(!filtered, |this| {
            this.child(
                h_flex()
                    .gap_2()
                    .pt_2()
                    .child(
                        Button::new("empty-paste")
                            .primary()
                            // On a filled button the icon stays a plain dark line.
                            .icon(IconName::ClipboardPaste)
                            .label(t!("list-paste-link"))
                            .tooltip_with_action(t!("list-paste-link"), &PasteLink, Some(crate::app::CONTEXT))
                            .on_click(|_, window, cx| window.dispatch_action(Box::new(PasteLink), cx)),
                    )
                    .child(
                        Button::new("empty-add")
                            .ghost()
                            .child(icons::with_label(Glyph::Plus, t!("list-add-link"), cx))
                            .tooltip_with_action(t!("list-add-link"), &crate::app::NewDownload, Some(crate::app::CONTEXT))
                            .on_click(cx.listener(|this, _, window, cx| add_dialog::open(this, window, cx))),
                    )
                    .child(
                        Button::new("empty-torrent")
                            .ghost()
                            .child(icons::with_label(Glyph::Magnet, t!("list-open-torrent"), cx))
                            .tooltip_with_action(t!("list-open-torrent-tip"), &crate::app::OpenTorrent, Some(crate::app::CONTEXT))
                            .on_click(cx.listener(|_, _, window, cx| crate::open_torrent::pick(window, cx))),
                    ),
            )
        })
}
