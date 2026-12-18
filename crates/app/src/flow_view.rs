//! The Flow tab: where a download's bytes come from, live, drawn as bundles of fine glowing
//! strands on a near-black card. Web downloads: networks, the connections on them, the file.
//! Torrents: the busiest peers, the pieces they fill, the files, with what goes back out to
//! peers mirrored underneath in the upload colours. A bundle's width is the bytes it carried
//! in this run; tiny sparks drift slowly along the bundles carrying data right now, paced by
//! the speed, and rest when the download does.

use std::cell::Cell;
use std::time::Instant;

use gpui_kit::component::{StyledExt as _, h_flex};
use gpui_kit::*;
use rustium_engine::{DownloadDetails, DownloadSnapshot, DownloadState, NetworkInfo, Source};

use crate::flow_graph::{self, Caption, Region, AXIS_GAP, CHART_H};
use crate::palette;
use crate::sankey::{self, Layout, Node, Ribbon};

/// Height of the column captions above the picture.
const CAPTION_H: f32 = 18.;
/// Where the three columns stand, as a share of the width.
const COL_X: [f32; 3] = [0.0, 0.42, 0.79];
/// A node's mark: a hairline where its strands gather.
const BAR_W: f32 = 1.5;
const GAP: f32 = 4.;
const MIN_NODE: f32 = 1.5;
/// A one-line label.
const LABEL_H: f32 = 13.;
/// Strands in one bundle at most.
const MAX_STRANDS: usize = 16;
/// Share of its span a bundle's strands use, leaving dark between bundles.
const SPREAD: f32 = 0.6;
/// Where many bundles meet one lone node, they gather this much closer.
const PINCH: f32 = 0.5;

thread_local! {
    /// Distance the packets have drifted, kept between frames so a speed change only changes
    /// the pace and never makes them jump.
    static PHASE: Cell<(Option<Instant>, f64)> = const { Cell::new((None, 0.0)) };
}

/// Ribbon lengths per second: a crossing takes about ten seconds at a trickle and about five
/// at 100 MB/s.
fn pace(bps: u64) -> f64 {
    let mb = bps as f64 / 1_000_000.0;
    (0.10 + 0.05 * (1.0 + mb).log10()).min(0.22)
}

fn advance(bps: u64) -> f64 {
    PHASE.with(|p| {
        let (last, phase) = p.get();
        let now = Instant::now();
        // A long gap (the tab was hidden) restarts the clock instead of leaping ahead.
        let dt = last.map(|l| now.duration_since(l).as_secs_f64()).filter(|dt| *dt < 0.5).unwrap_or(0.0);
        let phase = phase + dt * pace(bps);
        p.set((Some(now), phase));
        phase
    })
}

/// A stable pseudo-random value in 0..1.
fn noise(a: u64, b: u64) -> f32 {
    let mut x = a.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ b.wrapping_mul(0xC2B2_AE3D_27D4_EB4F);
    x ^= x >> 31;
    x = x.wrapping_mul(0xBF58_476D_1CE4_E5B9);
    x ^= x >> 29;
    (x >> 40) as f32 / (1u64 << 24) as f32
}

/// The column's left edge in pixels, inside `bounds`.
fn col_x(bounds: &Bounds<Pixels>, c: usize) -> f32 {
    bounds.origin.x.as_f32() + COL_X[c] * bounds.size.width.as_f32()
}

/// A brighter, whiter version of a colour, for where strands merge.
fn glow(c: Hsla) -> Hsla {
    c.blend(white().opacity(0.42))
}

/// The point at `u` along the S-curve from `(x0, y0)` to `(x1, y1)`, whose middle is pushed
/// `wob` pixels off the straight S (so strands of one bundle weave a little).
fn strand_at(x0: f32, y0: f32, x1: f32, y1: f32, wob: f32, u: f32) -> (f32, f32) {
    let (x, y) = sankey::along(x0, y0, x1, y1, u);
    (x, y + wob * 3.0 * u * (1.0 - u) * (1.0 - 2.0 * u))
}

fn strand_path(x0: f32, y0: f32, x1: f32, y1: f32, wob: f32, width: f32) -> Option<Path> {
    let p = |x: f32, y: f32| point(px(x), px(y));
    let xm = (x0 + x1) / 2.0;
    let mut b = PathBuilder::stroke(px(width));
    b.move_to(p(x0, y0));
    b.cubic_bezier_to(p(x1, y1), p(xm, y0 + wob), p(xm, y1 - wob));
    b.build().ok()
}

/// Paints one bundle: a faint halo, then its strands, then (while data moves) its sparks.
#[allow(clippy::too_many_arguments)]
fn paint_bundle(rb: &Ribbon, k: &sankey::Link, x0: f32, x1: f32, top: f32, seed: u64, phase: Option<f64>, reverse: bool, lone_from: bool, rest: f32, window: &mut Window) {
    let thick = ((rb.from.1 - rb.from.0) + (rb.to.1 - rb.to.0)) / 2.0;
    let n = sankey::strand_count(thick, MAX_STRANDS);
    let strand_color = |i: usize| match k.across {
        Some(c2) => sankey::ramp_at(&[k.color, c2], if n > 1 { i as f32 / (n - 1) as f32 } else { 0.5 }),
        None => k.color,
    };
    // Strands gather colour towards the column they feed; into the last column they also
    // turn whiter, as light does where it merges.
    let into_last = rb.col == 1;
    let (cy0, cy1) = ((rb.from.0 + rb.from.1) / 2.0 + top, (rb.to.0 + rb.to.1) / 2.0 + top);
    // A soft glow along the bundle's core, never wider than a few strands.
    if let Some(halo) = strand_path(x0, cy0, x1, cy1, 0.0, (thick * 0.5).min(8.0) + 3.0) {
        let (a, b) = if into_last { (0.03, 0.07) } else { (0.0, 0.06) };
        window.paint_path(halo, linear_gradient(90., linear_color_stop(k.color.opacity(a * rest), 0.), linear_color_stop(k.color.opacity(b * rest), 1.)));
    }
    let weave = (thick * 0.5 + 3.0).min(9.0);
    for i in 0..n {
        let (ya, yb) = sankey::strand_ends(rb, i, n, SPREAD);
        let (ya, yb) = (ya + top, yb + top);
        let r = noise(seed, i as u64);
        let wob = (noise(seed + 3, i as u64) - 0.5) * 2.0 * weave;
        let alpha = (0.45 + 0.55 * r) * rest;
        let width = 0.6 + 0.6 * noise(seed + 5, i as u64);
        let c = strand_color(i);
        // Strands leaving a labelled column start dim so its labels stay clear; the merged
        // stream leaving a lone node glows all the way.
        let start = match (into_last, lone_from) {
            (true, true) => 0.8,
            (true, false) => 0.3,
            (false, _) => 0.12,
        };
        let (from, to) = if into_last { (glow(c).opacity(alpha * start), glow(c).opacity(alpha)) } else { (c.opacity(alpha * start), c.opacity(alpha)) };
        if let Some(path) = strand_path(x0, ya, x1, yb, wob, width) {
            window.paint_path(path, linear_gradient(90., linear_color_stop(from, 0.), linear_color_stop(to, 1.)));
        }
    }
    let Some(phase) = phase.filter(|_| k.activity > 0.0) else { return };
    let count = (1.0 + k.activity * 5.0).round().min(6.0) as usize;
    for j in 0..count {
        let s = noise(seed + 11, j as u64);
        let i = ((noise(seed + 13, j as u64) * n as f32) as usize).min(n - 1);
        let mut u = ((phase * (0.85 + 0.3 * s as f64) + j as f64 / count as f64 + s as f64) % 1.0) as f32;
        if reverse {
            u = 1.0 - u;
        }
        let (ya, yb) = sankey::strand_ends(rb, i, n, SPREAD);
        let wob = (noise(seed + 3, i as u64) - 0.5) * 2.0 * weave;
        let (x, y) = strand_at(x0, ya + top, x1, yb + top, wob, u);
        let fade = (std::f32::consts::PI * u).sin().powf(0.7);
        let spark = Bounds::centered_at(point(px(x), px(y)), size(px(1.6), px(1.6)));
        window.paint_quad(fill(spark, glow(strand_color(i)).blend(white().opacity(0.4)).opacity(0.9 * fade)));
    }
}

/// Past the last column the merged stream runs on to the edge, narrowing a little and
/// fading out, with a few sparks drifting along it while data moves.
#[allow(clippy::too_many_arguments)]
fn paint_tail(rb: &Ribbon, k: &sankey::Link, x0: f32, x1: f32, top: f32, centre: f32, seed: u64, phase: Option<f64>, rest: f32, window: &mut Window) {
    let thick = rb.to.1 - rb.to.0;
    let n = sankey::strand_count(thick, MAX_STRANDS);
    for i in 0..n {
        let (_, y) = sankey::strand_ends(rb, i, n, SPREAD);
        let y = y + top;
        let end = y + (centre - y) * 0.3;
        let c = match k.across {
            Some(c2) => sankey::ramp_at(&[k.color, c2], if n > 1 { i as f32 / (n - 1) as f32 } else { 0.5 }),
            None => k.color,
        };
        let alpha = (0.4 + 0.5 * noise(seed + 17, i as u64)) * rest;
        if let Some(path) = strand_path(x0, y, x1, end, 0.0, 0.6 + 0.5 * noise(seed + 19, i as u64)) {
            window.paint_path(path, linear_gradient(90., linear_color_stop(glow(c).opacity(alpha), 0.), linear_color_stop(glow(c).opacity(0.), 1.)));
        }
        let Some(phase) = phase.filter(|_| k.activity > 0.0 && noise(seed + 23, i as u64) < 0.35) else { continue };
        let u = ((phase * 1.4 + noise(seed + 29, i as u64) as f64) % 1.0) as f32;
        let (x, yy) = (x0 + (x1 - x0) * u, y + (end - y) * u);
        let spark = Bounds::centered_at(point(px(x), px(yy)), size(px(1.6), px(1.6)));
        window.paint_quad(fill(spark, white().opacity(0.85 * (1.0 - u))));
    }
}

fn paint(bounds: Bounds<Pixels>, regions: &[Region], layouts: &[Layout], phase: Option<f64>, window: &mut Window) {
    let (top, right) = (bounds.origin.y.as_f32(), bounds.origin.x.as_f32() + bounds.size.width.as_f32());
    // At rest the strands dim a little.
    let rest = if phase.is_some() { 1.0 } else { 0.75 };
    let p = |x: f32, y: f32| point(px(x), px(y));
    for (ri, (r, l)) in regions.iter().zip(layouts).enumerate() {
        if r.note.is_some() {
            continue;
        }
        let y0 = top + r.top;
        let centre = l.nodes[2].first().map(|b| y0 + b.y + b.h / 2.0).unwrap_or(y0 + r.height / 2.0);
        // Bundles meeting a lone node (one network, the pieces, one file) gather closer.
        let pinch = |col: usize, span: (f32, f32)| match l.nodes[col].as_slice() {
            [b] => sankey::squeeze(span, b.centre(), PINCH),
            _ => span,
        };
        for rb in &l.ribbons {
            let k = &r.graph.links[rb.col][rb.link];
            let rb = &Ribbon { from: pinch(rb.col, rb.from), to: pinch(rb.col + 1, rb.to), ..*rb };
            let seed = (ri * 1000 + rb.col * 100 + rb.link) as u64;
            let (x0, x1) = (col_x(&bounds, rb.col) + BAR_W, col_x(&bounds, rb.col + 1));
            let lone_from = l.nodes[rb.col].len() == 1;
            paint_bundle(rb, k, x0, x1, y0, seed, phase, r.reverse, lone_from, rest, window);
            if rb.col == 1 {
                paint_tail(rb, k, x1 + BAR_W, right, y0, centre, seed, phase, rest, window);
            }
        }
        for (c, boxes) in l.nodes.iter().enumerate() {
            let lone = boxes.len() == 1;
            for (b, n) in boxes.iter().zip(&r.graph.columns[c]) {
                let x = col_x(&bounds, c);
                let (ya, yb) = if lone { sankey::squeeze((b.y, b.y + b.h), b.centre(), PINCH) } else { (b.y, b.y + b.h) };
                let bar = Bounds::from_corners(p(x, y0 + ya), p(x + BAR_W, y0 + yb));
                let color = if lone { n.color.opacity(0.45) } else { n.color.opacity(0.9) };
                window.paint_quad(fill(bar, color).corner_radii(px(0.75)));
            }
        }
    }
    if regions.len() > 1 {
        // The axis between what arrives (above) and what is sent (below).
        let y = top + regions[1].top - AXIS_GAP / 2.0;
        window.paint_quad(fill(Bounds::from_corners(p(bounds.origin.x.as_f32(), y), p(right, y + 1.0)), white().opacity(0.07)));
    }
}

/// A small one-line label beside a node: its name, then its figure.
fn label(n: &Node, c: usize, y: f32, fg: Hsla, muted: Hsla) -> AnyElement {
    let span = if c + 1 < COL_X.len() { COL_X[c + 1] - COL_X[c] } else { 1.0 - COL_X[c] };
    let text = |s: String, color: Hsla| div().text_size(px(10.5)).line_height(px(LABEL_H)).text_color(color).child(s);
    let row = h_flex()
        .gap_1p5()
        .min_w_0()
        .child(text(n.name.clone(), fg).min_w_0().truncate().font_medium())
        .child(text(n.figure.clone(), muted).flex_shrink_0());
    div().absolute().left(relative(COL_X[c])).w(relative(span)).top(px(y - LABEL_H / 2.0)).pl(px(BAR_W + 7.)).pr_3().child(row).into_any_element()
}

/// Labels for the sources, and for the other columns where they hold more than one node.
/// A lone pieces node or file carries no label: its figures are in the captions, and no
/// text sits across the merged stream. What is sent to peers names its speed.
fn labels(regions: &[Region], layouts: &[Layout], fg: Hsla, muted: Hsla) -> Vec<AnyElement> {
    let mut out = Vec::new();
    for (r, l) in regions.iter().zip(layouts) {
        if r.note.is_some() {
            continue;
        }
        let (lo, hi) = (r.top, r.top + r.height);
        for (c, boxes) in l.nodes.iter().enumerate() {
            let nodes = &r.graph.columns[c];
            if !(c == 0 || nodes.len() > 1 || (r.reverse && c == 2)) {
                continue;
            }
            let centres: Vec<f32> = boxes.iter().map(|b| r.top + b.centre()).collect();
            let sizes: Vec<f64> = boxes.iter().map(|b| b.h as f64).collect();
            for (i, y) in sankey::fit_labels(&centres, &sizes, LABEL_H, lo, hi).into_iter().enumerate() {
                if let Some(y) = y {
                    out.push(label(&nodes[i], c, y, fg, muted));
                }
            }
        }
    }
    out
}

/// A caption over a column: a small name, the key figure, a few words after it.
fn caption(c: usize, (name, value, suffix): Caption, fg: Hsla, muted: Hsla) -> impl IntoElement {
    let small = |s: String| div().text_size(px(10.5)).text_color(muted).child(s);
    h_flex()
        .absolute()
        .left(relative(COL_X[c]))
        .bottom_0()
        .gap_1p5()
        .items_baseline()
        .child(small(name.to_string()))
        .child(div().text_size(px(14.)).line_height(px(CAPTION_H)).font_family(palette::FIGURES_FONT).text_color(fg).child(value))
        .child(small(suffix))
}

/// The near-black card the picture sits on, in either theme: neon reads best on black.
fn card() -> Div {
    div()
        .w_full()
        .rounded(px(10.))
        .bg(palette::card())
        .border_1()
        .border_color(white().opacity(0.06))
        .px_3()
        .pt_1p5()
        .pb_2()
        .flex()
        .flex_col()
        .gap_1p5()
}

pub fn render(d: &DownloadSnapshot, x: &DownloadDetails, networks: &[NetworkInfo], window: &mut Window, _cx: &App) -> AnyElement {
    let running = d.state == DownloadState::Downloading;
    let flow = match d.source {
        Source::Http => flow_graph::web_flow(d, x, networks, running),
        Source::Torrent => flow_graph::torrent_flow(d, x, running),
        // [video] One connection on one network, drawn like a web download.
        #[cfg(feature = "video-sites")]
        Source::Video => flow_graph::web_flow(d, x, networks, running),
    };
    let (fg, muted) = (white().opacity(0.88), white().opacity(0.46));
    let Some(flow) = flow else {
        let note = match (matches!(d.state, DownloadState::Downloading | DownloadState::Connecting), d.source) {
            (true, Source::Torrent) => "The flow appears as soon as peers start sending data.",
            (true, Source::Http) => "The flow appears as soon as data starts arriving.",
            #[cfg(feature = "video-sites")]
            (true, Source::Video) => "Video downloads use one network, so there is no split to show.",
            (false, _) => "The flow shows while this download runs.",
        };
        let empty = div().h(px(CHART_H + CAPTION_H)).flex().items_center().justify_center().text_xs().text_color(muted).child(note);
        return card().child(empty).into_any_element();
    };
    let bps = d.speed_bps + d.upload_bps;
    let phase = (running && bps > 0).then(|| {
        window.request_animation_frame();
        advance(bps)
    });
    let layouts: Vec<Layout> = flow.regions.iter().map(|r| sankey::layout(&r.graph, r.height, GAP, MIN_NODE)).collect();
    let notes: Vec<AnyElement> = flow
        .regions
        .iter()
        .filter_map(|r| r.note.map(|n| (r, n)))
        .map(|(r, n)| {
            div().absolute().left_0().right_0().top(px(r.top)).h(px(r.height)).flex().items_center().justify_center().text_size(px(10.5)).text_color(muted).child(n).into_any_element()
        })
        .collect();
    let texts = labels(&flow.regions, &layouts, fg, muted);
    let regions = flow.regions;
    let chart = div()
        .relative()
        .w_full()
        .h(px(CHART_H))
        .child(canvas(|_, _, _| (), move |bounds, _, window, _| paint(bounds, &regions, &layouts, phase, window)).absolute().size_full())
        .children(notes)
        .children(texts);
    let captions = div().relative().w_full().h(px(CAPTION_H)).children(flow.captions.into_iter().enumerate().map(|(c, cap)| caption(c, cap, fg, muted)));
    card().child(captions).child(chart).into_any_element()
}

#[cfg(test)]
mod tests {
    use super::{noise, pace};

    #[test]
    fn drift_is_slow_and_rises_with_speed() {
        assert!(pace(0) >= 0.1);
        assert!(pace(50_000_000) > pace(1_000_000));
        assert!(pace(u64::MAX) <= 0.22, "never faster than about five seconds a crossing");
    }

    #[test]
    fn noise_stays_in_range() {
        for a in 0..50 {
            for b in 0..20 {
                assert!((0.0..1.0).contains(&noise(a, b)));
            }
        }
    }
}
