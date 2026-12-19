//! Finished downloads' speed over time (kept by `speed_log`), as the phone shows it: as a graph
//! in a download's details, and the latest few on the dashboard, each opening its download.

use gpui_kit::component::{ActiveTheme as _, h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use rustium_engine::DownloadId;

use crate::app::{Filter, RustiumApp};
use crate::dash_parts::{card, note, title};
use crate::details::DetailsTab;
use crate::icons::{self, Glyph};
use crate::plot::Ink;
use crate::speed_log::SpeedTrace;
use crate::trace_chart::{self, Trace, elapsed, kind_color};
use crate::{format, palette};

fn trace_of(t: &SpeedTrace, labels: bool) -> Trace {
    let nets = t.networks();
    let lines = if nets.len() > 1 { nets.into_iter().map(|(kind, _, v)| (kind_color(kind), v)).collect() } else { Vec::new() };
    Trace { total: t.total_bps(), lines, seconds: t.seconds(), labels }
}

/// The graph that takes the chunk map's place once a download has finished.
pub fn details_graph(t: &SpeedTrace, ink: Ink, cx: &App) -> Div {
    v_flex()
        .gap_1p5()
        .child(div().id("details-speed").h(px(84.)).w_full().child(trace_chart::chart("details-trace", trace_of(t, true), ink)))
        .child(legend(t, cx))
}

/// Under the graph: the fastest moment, each network's colour and best, and how long it ran.
fn legend(t: &SpeedTrace, cx: &App) -> Div {
    let muted = cx.theme().muted_foreground;
    let ramp = palette::download_ramp();
    let item = |swatch: Background, name: String, peak: u64| {
        h_flex()
            .gap_1p5()
            .child(div().w(px(12.)).h(px(2.)).rounded_full().bg(swatch))
            .child(div().text_color(muted).child(name))
            .child(div().child(format::speed(peak)))
    };
    let nets = t.networks();
    h_flex()
        .gap_4()
        .text_xs()
        .child(item(linear_gradient(90., linear_color_stop(ramp[0], 0.), linear_color_stop(ramp[4], 1.)), t!("history-fastest"), t.peak_bps()))
        .when(nets.len() > 1, |this| {
            this.children(nets.into_iter().map(|(kind, name, values)| {
                let peak = values.iter().copied().fold(0.0, f32::max) as u64;
                item(kind_color(kind).into(), name, peak)
            }))
        })
        .child(div().text_color(muted).child(t!("history-ran", time = elapsed(t.seconds()))))
}

/// Shows a download in the list with its details open.
fn open(app: &mut RustiumApp, id: DownloadId, cx: &mut Context<RustiumApp>) {
    app.set_filter(Filter::All, cx);
    app.selected = Some(id);
    app.details_tab = DetailsTab::Overview;
    app.refresh(cx);
}

/// The dashboard's card: the latest finished downloads, each with the shape of its speed.
pub fn dashboard_card(app: &RustiumApp, ink: Ink, cx: &mut Context<RustiumApp>) -> Option<Div> {
    let recent = app.speed_log.recent(&app.downloads, 4);
    if recent.is_empty() {
        return None;
    }
    let hover = cx.theme().muted.opacity(0.5);
    let rows: Vec<Stateful<Div>> = recent
        .into_iter()
        .enumerate()
        .map(|(ix, (d, t))| {
            let id = d.id;
            h_flex()
                .id(("speed-history", ix))
                .gap_3()
                .px_2()
                .py_1p5()
                .rounded(px(8.))
                .cursor_pointer()
                .hover(move |s| s.bg(hover))
                .child(
                    v_flex()
                        .flex_1()
                        .min_w_0()
                        .child(div().text_size(px(12.5)).font_weight(FontWeight::MEDIUM).truncate().child(d.file_name.clone()))
                        .child(note(t!("history-row", speed = format::speed(t.peak_bps()), time = elapsed(t.seconds())), cx)),
                )
                .child(div().id(("speed-history-chart", ix)).w(relative(0.42)).h(px(30.)).flex_shrink_0().child(trace_chart::chart(
                    "speed-history-trace",
                    trace_of(t, false),
                    ink,
                )))
                .on_click(cx.listener(move |this, _, _, cx| open(this, id, cx)))
        })
        .collect();
    Some(
        card(cx)
            .gap_1()
            .child(
                h_flex()
                    .gap_2()
                    .px_2()
                    .child(icons::sized(Glyph::Curves, 14., cx))
                    .child(title(t!("history-title")).flex_1())
                    .child(note(t!("history-hint"), cx)),
            )
            .children(rows),
    )
}
