//! Bottom status bar: every network with its colour and live speed, the
//! combined speed and Speed limits, all together on the right; the corner on
//! the left is the sidebar's, where Settings sits.

use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::{ActiveTheme as _, Sizable as _, h_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use gpui_kit::component::StyledExt as _;

use crate::app::RustiumApp;
use crate::icons::{self, Glyph};
use crate::{format, limits, palette, premium, theme};

/// Height of the status bar, and of the Settings corner at the foot of the
/// sidebar beside it.
pub const HEIGHT: f32 = 38.;

pub fn render(app: &RustiumApp, _: &mut Window, cx: &mut Context<RustiumApp>) -> impl IntoElement {
    let t = cx.theme();
    let (down, up) = (app.total_speed(), app.total_upload());
    let global = app.engine.global_limits();
    let limit_label = match (global.down_bps, global.up_bps) {
        (0, 0) => t!("status-speed-limits"),
        (d, 0) => t!("status-limit-down", down = format::limit(d)),
        (0, u) => t!("status-limit-up", up = format::limit(u)),
        (d, u) => t!("status-limit-both", down = format::limit(d), up = format::limit(u)),
    };
    h_flex()
        .h(px(HEIGHT))
        .px_4()
        .gap_4()
        .flex_shrink_0()
        .justify_end()
        .border_t_1()
        .border_color(t.status_bar_border)
        // On glass the bar sits on the content layer, so it takes the layer's fill.
        // Under the dashboard it joins that view's black page.
        .bg(if (app.on_dashboard() || app.on_speed_test()) && t.is_dark() { palette::page() } else { premium::on_glass(t.status_bar, t.is_dark()) })
        .font_features(premium::tabular())
        .text_xs()
        .text_color(t.muted_foreground)
        .child(
            h_flex()
                .gap_4()
                .when(app.networks.is_empty(), |this| this.child(t!("status-no-network")))
                .children(app.networks.iter().enumerate().map(|(ix, net)| {
                    let color = theme::network_color(ix, cx);
                    h_flex()
                        .gap_1p5()
                        .when(!net.enabled, |this| this.opacity(0.5))
                        .child(div().size(px(7.)).rounded_full().bg(color))
                        .child(icons::sized(theme::network_icon(net.kind), 13., cx))
                        .child(net.name.clone())
                        .when(net.speed_bps > 0, |this| this.child(format::speed(net.speed_bps)))
                })),
        )
        .child(
            h_flex()
                .gap_3()
                .flex_shrink_0()
                // Everything coming in and going out, side by side.
                .when(down > 0 || up > 0, |this| {
                    this.child(
                        h_flex()
                            .gap_3()
                            .text_color(t.foreground)
                            .font_medium()
                            .child(h_flex().gap_1().child(icons::sized(Glyph::Download, 13., cx)).child(format::speed(down)))
                            .child(h_flex().gap_1().child(icons::sized(Glyph::Upload, 13., cx)).child(format::speed(up))),
                    )
                })
                // Platform branch: "Restart to update" once an update is ready.
                .children(crate::updates::status_chip(cx))
                .child(
                    Button::new("speed-limits")
                        .xsmall()
                        .ghost()
                        .child(h_flex().gap_1().child(icons::sized(Glyph::Speed, 13., cx)).child(limit_label))
                        .tooltip_with_action(t!("status-speed-limits-tip"), &crate::shortcuts::SpeedLimits, Some(crate::app::CONTEXT))
                        .on_click(cx.listener(|this, _, window, cx| limits::open(this, limits::Target::All, window, cx))),
                ),
        )
}
