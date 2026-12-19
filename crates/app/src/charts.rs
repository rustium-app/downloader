//! The dashboard's charts, drawn natively with GPUI paths: the mirrored speed
//! curves, the stepped line with its hover readout and the gradient bars.

use gpui_kit::*;

use crate::plot::{
    Ink, at, curve_through, dot, draw, frosted_column, hairline, hover_canvas, in_view, pen, pill, rect, round_up, rounded_line,
    short, snap, soften, upright, write,
};
use crate::{format, palette};

// The mirrored speed chart.

/// Seconds the speed chart looks back.
pub const LOOK_BACK: usize = 180;
/// One curve point every few seconds keeps the line calm.
const STEP: i64 = 3;
/// Seconds on either side that a point is averaged with.
const REACH: usize = 6;
/// The brightest line is the speed; the others echo it at these heights.
const LAYERS: [f32; 5] = [1.0, 0.8, 0.58, 0.37, 0.17];
/// Fine threads woven just under each line, like strands of light: how far
/// they sink at most, where their wave starts and how bright they are.
const THREADS: [(f32, f32, f32); 3] = [(0.07, 0.0, 0.55), (0.12, 2.1, 0.4), (0.18, 4.2, 0.28)];

/// Curve points (seconds on the stats clock, [down, up]) from the second by
/// second history, ending at the live speed.
pub fn speed_points(history: &[(i64, [f32; 2])], clock: f64, live: [f32; 2]) -> Vec<(f64, [f32; 2])> {
    // The live speed ends the series, so the curve runs smoothly up to it.
    let side = |ix: usize| soften(&history.iter().map(|(_, v)| v[ix]).chain([live[ix]]).collect::<Vec<_>>(), REACH);
    let (down, up) = (side(0), side(1));
    let mut points: Vec<(f64, [f32; 2])> = history
        .iter()
        .enumerate()
        // Always the same seconds, so the curve slides along without changing shape.
        .filter(|(_, (s, _))| s.rem_euclid(STEP) == 0)
        .map(|(i, (s, _))| (*s as f64 + 0.5, [down[i], up[i]]))
        .filter(|(t, _)| *t < clock - 1.0)
        .collect();
    points.push((clock, live));
    points
}

/// How much of a line's height a thread keeps at second `t`. Tied to the
/// clock, so the weave slides along with the curve. Never above the line.
fn thread(t: f64, (sink, start, _): (f32, f32, f32), layer: usize) -> f32 {
    let wave = (t * 0.11) as f32 + start + layer as f32 * 1.3;
    1.0 - sink * (0.5 + 0.5 * wave.sin())
}

/// The speeds at time `t`, between the two nearest curve points.
fn speeds_at(points: &[(f64, [f32; 2])], t: f64) -> [f32; 2] {
    let i = points.partition_point(|p| p.0 < t);
    match (i.checked_sub(1).and_then(|i| points.get(i)), points.get(i)) {
        (Some(a), Some(b)) => {
            let k = ((t - a.0) / (b.0 - a.0).max(1e-6)) as f32;
            [a.1[0] + (b.1[0] - a.1[0]) * k, a.1[1] + (b.1[1] - a.1[1]) * k]
        }
        (Some(p), None) | (None, Some(p)) => p.1,
        (None, None) => [0.0, 0.0],
    }
}

pub fn mirrored_speed(points: Vec<(f64, [f32; 2])>, ink: Ink) -> impl IntoElement {
    hover_canvas("speed-chart", move |b, mouse, window, cx| {
        let (left, top) = (f32::from(b.left()) + 52.0, f32::from(b.top()) + 27.0);
        let (right, bottom) = (f32::from(b.right()) - 6.0, f32::from(b.bottom()) - 5.0);
        // The time labels sit between the two halves.
        let band = 24.0;
        let height = bottom - top - band;
        let axis_down = (top + height * 0.6).round();
        let axis_up = axis_down + band;
        let now = points.last().map_or(0.0, |p| p.0);
        let x_of = |t: f64| right - ((now - t) / LOOK_BACK as f64) as f32 * (right - left);

        let halves = [(0, axis_down, top, palette::download_ramp()), (1, axis_up, bottom, palette::upload_ramp())];
        for (side, axis, far, ramp) in halves {
            let most = points.iter().map(|p| p.1[side]).fold(0.0, f32::max) as f64;
            let scale = round_up(most * 1.06, 100_000.0) as f32;
            for i in 0..=4 {
                let share = i as f32 / 4.0;
                let y = axis + (far - axis) * share;
                hairline(left, y, right - left, ink.grid(), window);
                let text = if i == 0 { "0".into() } else { short(format::speed((scale * share) as u64)) };
                if i % 2 == 0 {
                    write(text, 10., FontWeight::NORMAL, ink.muted, (left - 9.0, y), (1.0, 0.5), window, cx);
                }
            }
            let mask = ContentMask { bounds: rect(left, top - 6.0, right - left + 6.0, bottom - top + 12.0) };
            window.with_content_mask(Some(mask), |window| {
                for (layer, (share, color)) in LAYERS.iter().zip(ramp).enumerate() {
                    let color = ink.tone(color);
                    let line: Vec<(f32, f32)> = points
                        .iter()
                        .map(|(t, v)| (x_of(*t), axis + (far - axis) * share * (v[side] / scale).min(1.0)))
                        .collect();
                    let trace = |mut path: PathBuilder, line: &[(f32, f32)]| {
                        path.move_to(at(line[0].0, line[0].1));
                        curve_through(&mut path, line);
                        path
                    };
                    let traced = |path: PathBuilder| trace(path, &line);
                    for strand in THREADS.iter().filter(|_| most > 0.0) {
                        let woven: Vec<(f32, f32)> = points
                            .iter()
                            .zip(&line)
                            .map(|((t, _), (x, y))| (*x, axis + (y - axis) * thread(*t, *strand, layer)))
                            .collect();
                        draw(trace(pen(0.7), &woven), color.opacity(strand.2), window);
                    }
                    if layer == 0 && most > 0.0 {
                        let mut area = traced(PathBuilder::fill());
                        area.line_to(at(line[line.len() - 1].0, axis));
                        area.line_to(at(line[0].0, axis));
                        area.close();
                        let (from, to) = if side == 0 { (180., 0.2) } else { (0., 0.16) };
                        let wash = linear_gradient(
                            from,
                            linear_color_stop(color.opacity(to), 0.),
                            linear_color_stop(color.opacity(0.0), 1.),
                        );
                        draw(area, wash, window);
                        // A soft glow under the brightest line.
                        draw(traced(pen(7.0)), color.opacity(0.1), window);
                        draw(traced(pen(3.5)), color.opacity(0.2), window);
                    }
                    draw(traced(pen(1.4)), color, window);
                }
            });
            if let Some((_, v)) = points.last() {
                let y = axis + (far - axis) * (v[side] / scale).min(1.0);
                if v[side] > 0.0 {
                    dot(right, y, 3.2, ink.tone(ramp[0]), window);
                    dot(right, y, 1.3, if ink.dark { black() } else { white() }, window);
                }
            }
        }

        let middle = axis_down + band / 2.0;
        let hovered = mouse.map(|m| f32::from(m.x)).filter(|x| *x >= left && *x <= right);
        let marks = [
            (180.0, t!("chart-time-ago", time = t!("time-minutes", m = 3))),
            (120.0, t!("time-minutes", m = 2)),
            (60.0, t!("time-minutes", m = 1)),
            (0.0, t!("chart-now")),
        ];
        for (ago, text) in marks {
            let x = x_of(now - ago);
            let anchor = if ago == 0.0 { 1.0 } else if ago == 180.0 { 0.0 } else { 0.5 };
            if hovered.is_none_or(|h| (h - x).abs() > 64.0) {
                write(text, 10., FontWeight::NORMAL, ink.muted, (x, middle), (anchor, 0.5), window, cx);
            }
        }
        if let Some(x) = hovered {
            let t = now - ((right - x) / (right - left)) as f64 * LOOK_BACK as f64;
            let v = speeds_at(&points, t);
            frosted_column(x, top, axis_down, 14.0, ink, window);
            frosted_column(x, axis_up, bottom, 14.0, ink, window);
            let text = t!("chart-speed-readout", down = format::speed(v[0] as u64), up = format::speed(v[1] as u64));
            // Above the plot, where it covers nothing.
            pill(text, x, top - 6.0, (left, right), ink, window, cx);
            let ago = match (now - t).round() as u64 {
                0 => t!("chart-now"),
                s => t!("chart-time-ago", time = format::duration(s)),
            };
            let x = x.clamp(left + 36.0, right - 36.0);
            write(ago, 10., FontWeight::MEDIUM, ink.text, (x, middle), (0.5, 0.5), window, cx);
        }
    })
}

/// The tiny line in a stat tile: recent values, no axes.
pub fn trend(values: Vec<f32>, color: Hsla) -> impl IntoElement {
    canvas(
        |_, _, _| (),
        move |b, _, window, _| {
            let most = values.iter().copied().fold(0.0, f32::max);
            if values.len() < 2 || most <= 0.0 || !in_view(b, window) {
                return;
            }
            let (x0, width) = (f32::from(b.left()), f32::from(b.size.width) - 2.0);
            let (low, height) = (f32::from(b.bottom()) - 2.0, f32::from(b.size.height) - 4.0);
            let line: Vec<(f32, f32)> = soften(&values, 1)
                .iter()
                .enumerate()
                .map(|(i, v)| (x0 + width * i as f32 / (values.len() - 1) as f32, low - height * v / most))
                .collect();
            let traced = |mut path: PathBuilder| {
                path.move_to(at(line[0].0, line[0].1));
                curve_through(&mut path, &line);
                path
            };
            draw(traced(pen(3.5)), color.opacity(0.18), window);
            draw(traced(pen(1.1)), color.opacity(0.9), window);
            let last = line[line.len() - 1];
            dot(last.0, last.1, 1.6, color, window);
        },
    )
    .size_full()
}

// The stepped line with a soft fill.

pub struct StepLine {
    /// One value per step, in bytes.
    pub values: Vec<f64>,
    pub labels: Vec<String>,
    pub ink: Ink,
}

pub fn step_line(chart: StepLine) -> impl IntoElement {
    hover_canvas("hour-chart", move |b, mouse, window, cx| {
        let StepLine { values, labels, ink } = chart;
        let (left, top) = (f32::from(b.left()) + 46.0, f32::from(b.top()) + 28.0);
        let (right, bottom) = (f32::from(b.right()) - 2.0, f32::from(b.bottom()) - 20.0);
        let most = values.iter().copied().fold(0.0, f64::max);
        let scale = round_up(most * 1.02, 1_000_000.0);
        for i in 0..=4 {
            let y = bottom + (top - bottom) * i as f32 / 4.0;
            hairline(left, y, right - left, ink.grid(), window);
            let text = if i == 0 { "0".into() } else { short(format::bytes((scale * i as f64 / 4.0) as u64)) };
            write(text, 10., FontWeight::NORMAL, ink.muted, (left - 9.0, y), (1.0, 0.5), window, cx);
        }

        let step = (right - left) / values.len().max(1) as f32;
        let x_of = |i: usize| left + step * (i as f32 + 0.5);
        let y_of = |v: f64| bottom + (top - bottom) * (v / scale) as f32;
        if let (Some(first), Some(last)) = (values.first(), values.last()) {
            // Each value holds level for a moment, then moves on to the next.
            let mut line = vec![(left, y_of(*first))];
            for (i, v) in values.iter().enumerate() {
                line.push((x_of(i) - step * 0.22, y_of(*v)));
                line.push((x_of(i) + step * 0.22, y_of(*v)));
            }
            line.push((right, y_of(*last)));
            let radius = (step * 0.3).min(7.0);
            let traced = |mut path: PathBuilder| {
                path.move_to(at(line[0].0, line[0].1));
                rounded_line(&mut path, &line, radius);
                path
            };
            let lavender = ink.tone(palette::lavender());
            let mut area = traced(PathBuilder::fill());
            area.line_to(at(line[line.len() - 1].0, bottom));
            area.line_to(at(line[0].0, bottom));
            area.close();
            let wash = linear_gradient(
                180.,
                linear_color_stop(lavender.opacity(if ink.dark { 0.5 } else { 0.34 }), 0.),
                linear_color_stop(lavender.opacity(0.03), 1.),
            );
            draw(area, wash, window);
            // Fine lines in the card's own colour cut the fill into a soft mosaic.
            let cut = ink.card.opacity(0.3);
            let cell = step / (step / 8.0).round().max(1.0);
            for i in 1..((right - left) / cell) as usize {
                upright(left + i as f32 * cell, top, bottom - top, cut, window);
            }
            for i in 1..((bottom - top) / 8.0) as usize {
                hairline(left, bottom - i as f32 * 8.0, right - left, cut, window);
            }
            draw(traced(pen(6.0)), lavender.opacity(0.16), window);
            draw(traced(pen(1.5)), if ink.dark { lavender.blend(white().opacity(0.45)) } else { lavender }, window);
        }

        let hovered = mouse
            .map(|m| ((f32::from(m.x) - left) / step).floor())
            .filter(|i| *i >= 0.0)
            .map(|i| i as usize)
            .filter(|i| *i < values.len());
        let label_y = bottom + 12.0;
        let every = ((38.0 / step).ceil() as usize).max(1);
        for (i, label) in labels.iter().enumerate().filter(|(i, _)| i % every == 0 && Some(*i) != hovered) {
            if hovered.is_none_or(|h| h.abs_diff(i) as f32 * step > 42.0) {
                write(label.clone(), 10., FontWeight::NORMAL, ink.muted, (x_of(i), label_y), (0.5, 0.5), window, cx);
            }
        }
        if let Some(i) = hovered {
            let (x, y) = (x_of(i), y_of(values[i]));
            let width = step.clamp(11.0, 24.0);
            frosted_column(x, y - 10.0, bottom, width, ink, window);
            dot(x, y, 2.75, if ink.dark { white() } else { ink.tone(palette::lavender()) }, window);
            pill(format::bytes(values[i] as u64), x, y - 14.0, (left, right), ink, window, cx);
            let edge = if ink.dark { white().opacity(0.28) } else { black().opacity(0.22) };
            let b = rect(x - 19.0, label_y - 8.0, 38.0, 16.0);
            window.paint_quad(quad(b, px(8.), transparent_black(), px(1.), edge, BorderStyle::Solid));
            write(labels[i].clone(), 10., FontWeight::MEDIUM, ink.text, (x, label_y), (0.5, 0.5), window, cx);
        }
    })
}

// Gradient bars, one thin bar per series in each group.

pub struct Bars {
    pub groups: Vec<(String, Vec<u32>)>,
    pub colors: Vec<Hsla>,
    pub ink: Ink,
}

pub fn bars(chart: Bars) -> impl IntoElement {
    hover_canvas("kind-chart", move |b, mouse, window, cx| {
        let Bars { groups, colors, ink } = chart;
        let (left, top) = (f32::from(b.left()) + 18.0, f32::from(b.top()) + 24.0);
        let (right, bottom) = (f32::from(b.right()), f32::from(b.bottom()) - 18.0);
        let most = groups.iter().flat_map(|g| &g.1).copied().max().unwrap_or(0).max(1);
        // Whole downloads on the axis, in four even steps.
        let scale = most.div_ceil(4) * 4;
        for i in 0..=4 {
            let y = bottom + (top - bottom) * i as f32 / 4.0;
            hairline(left, y, right - left, ink.grid(), window);
            let text = (scale / 4 * i).to_string();
            write(text, 10., FontWeight::NORMAL, ink.muted, (left - 9.0, y), (1.0, 0.5), window, cx);
        }
        let group_width = (right - left) / groups.len().max(1) as f32;
        let hovered = mouse.map(|m| ((f32::from(m.x) - left) / group_width).floor()).filter(|g| *g >= 0.0).map(|g| g as usize);
        let count = colors.len().max(1) as f32;
        let bar = (group_width * 0.68 / (count * 2.0 - 1.0)).clamp(1.6, 5.0);
        let gap = (group_width * 0.68 / count - bar).clamp(1.6, 8.0);
        let (bar, gap) = (snap(bar, window), snap(gap, window));
        let track = if ink.dark { white().opacity(0.1) } else { black().opacity(0.055) };
        for (g, (label, values)) in groups.iter().enumerate() {
            let middle = left + group_width * (g as f32 + 0.5);
            let mut x = snap(middle - (count * (bar + gap) - gap) / 2.0, window);
            for (value, color) in values.iter().zip(&colors) {
                window.paint_quad(quad(rect(x, top, bar, bottom - top), px(bar / 2.0), track, px(0.), transparent_black(), BorderStyle::Solid));
                if *value > 0 {
                    let height = ((bottom - top) * *value as f32 / scale as f32).max(bar);
                    // White-hot at the tip, full colour towards the foot.
                    let tip = if ink.dark { color.blend(white().opacity(0.92)) } else { color.blend(white().opacity(0.45)) };
                    let lit = linear_gradient(180., linear_color_stop(tip, 0.08), linear_color_stop(*color, 0.8));
                    window.paint_quad(quad(rect(x, bottom - height, bar, height), px(bar / 2.0), lit, px(0.), transparent_black(), BorderStyle::Solid));
                }
                x += bar + gap;
            }
            let on = hovered == Some(g);
            let (color, weight) = if on { (ink.text, FontWeight::MEDIUM) } else { (ink.muted, FontWeight::NORMAL) };
            write(label.clone(), 10., weight, color, (middle, bottom + 11.0), (0.5, 0.5), window, cx);
        }
        if let Some((g, (_, values))) = hovered.and_then(|g| groups.get(g).map(|v| (g, v))) {
            let text = match values.iter().sum::<u32>() {
                0 => t!("chart-bars-none"),
                n => t!("chart-bars-count", count = n),
            };
            pill(text, left + group_width * (g as f32 + 0.5), top - 4.0, (left, right), ink, window, cx);
        }
    })
}

#[cfg(test)]
mod tests {
    // Named one by one: GPUI's own `test` would hide the standard one.
    use super::{THREADS, speed_points, speeds_at, thread};

    #[test]
    fn speed_curve_slides_without_changing_shape() {
        let history: Vec<(i64, [f32; 2])> = (0..60).map(|s| (s, [(s * s % 37) as f32, 1.0])).collect();
        let a = speed_points(&history, 60.2, [1.0, 1.0]);
        let b = speed_points(&history, 60.7, [9.0, 1.0]);
        // Only the last few seconds still settle.
        let settled = |p: &[(f64, [f32; 2])]| p.iter().copied().filter(|p| p.0 < 53.0).collect::<Vec<_>>();
        assert_eq!(settled(&a), settled(&b));
        assert_eq!(settled(&a).len(), 18);
        assert_eq!(b.last(), Some(&(60.7, [9.0, 1.0])));
    }

    #[test]
    fn threads_never_rise_above_the_real_line() {
        for second in 0..200 {
            for (layer, strand) in THREADS.iter().enumerate() {
                let kept = thread(second as f64, *strand, layer);
                assert!(kept <= 1.0 && kept >= 1.0 - strand.0 - 1e-6);
            }
        }
    }

    #[test]
    fn hover_reads_between_points() {
        let p = [(0.0, [0.0, 4.0]), (2.0, [10.0, 8.0])];
        assert_eq!(speeds_at(&p, 1.0), [5.0, 6.0]);
        assert_eq!(speeds_at(&p, 9.0), [10.0, 8.0]);
        assert_eq!(speeds_at(&[], 1.0), [0.0, 0.0]);
    }
}
