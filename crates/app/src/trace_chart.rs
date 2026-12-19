//! A speed over time drawn as flowing light: the total as the brightest line, running through
//! the brand's neon from left to right with a soft wash under it, and each network as a thin
//! line in its own colour. The speed test, a finished download's details and the dashboard's
//! speed history all draw with it.

use gpui_kit::*;
use rustium_engine::NetworkKind;

use crate::plot::{
    Ink, at, curve_through, dot, draw, hairline, hover_canvas, in_view, pen, pill, round_up, short, soften, upright, write,
};
use crate::{format, palette};

/// What to draw.
#[derive(Clone)]
pub struct Trace {
    /// Bytes per second, evenly spaced in time.
    pub total: Vec<f32>,
    /// Each network's own speed at the same moments, in its colour.
    pub lines: Vec<(Hsla, Vec<f32>)>,
    /// Seconds the whole line covers; with labels, the time axis says it.
    pub seconds: u64,
    /// Speeds on the left and times along the foot, and a readout under the mouse.
    pub labels: bool,
}

/// Each kind of network keeps one colour everywhere in the light.
pub fn kind_color(kind: Option<NetworkKind>) -> Hsla {
    let ramp = palette::download_ramp();
    match kind {
        Some(NetworkKind::WiFi) => ramp[1],
        Some(NetworkKind::Ethernet) => ramp[2],
        Some(NetworkKind::Phone) => ramp[4],
        Some(NetworkKind::Other) => ramp[0],
        None => ramp[3],
    }
}

/// "12 s", "4 min", "1 h 5 min".
pub fn elapsed(seconds: u64) -> String {
    match seconds {
        0..=59 => t!("time-seconds", s = seconds),
        60..=3599 => t!("time-minutes", m = (seconds as f64 / 60.0).round() as u64),
        _ => match (seconds / 3600, (seconds % 3600) / 60) {
            (h, 0) => t!("time-hours", h = h),
            (h, m) => t!("time-hours-minutes", h = h, m = m),
        },
    }
}

pub fn chart(id: &'static str, trace: Trace, ink: Ink) -> impl IntoElement {
    hover_canvas(id, move |b, mouse, window, cx| {
        if trace.total.len() < 2 || !in_view(b, window) {
            return;
        }
        let labels = trace.labels;
        let left = f32::from(b.left()) + if labels { 58.0 } else { 1.0 };
        let right = f32::from(b.right()) - if labels { 8.0 } else { 1.0 };
        let top = f32::from(b.top()) + if labels { 8.0 } else { 3.0 };
        let bottom = f32::from(b.bottom()) - if labels { 22.0 } else { 1.0 };
        let most = trace.total.iter().copied().fold(0.0, f32::max).max(1.0);
        let scale = if labels { round_up(most as f64 * 1.05, 100_000.0) as f32 } else { most * 1.08 };
        let count = trace.total.len();
        let x_of = |i: usize| left + (right - left) * i as f32 / (count - 1) as f32;
        let y_of = |v: f32| bottom - (bottom - top) * (v / scale).clamp(0.0, 1.0);

        if labels {
            for i in 0..=2 {
                let share = i as f32 / 2.0;
                let y = bottom - (bottom - top) * share;
                hairline(left, y, right - left, ink.grid(), window);
                let text = if i == 0 { "0".into() } else { short(format::speed((scale * share) as u64)) };
                write(text, 10., FontWeight::NORMAL, ink.muted, (left - 9.0, y), (1.0, 0.5), window, cx);
            }
            let half = elapsed(trace.seconds / 2);
            for (x, text, anchor) in [(left, t!("trace-start"), 0.0), ((left + right) / 2.0, half, 0.5), (right, elapsed(trace.seconds), 1.0)] {
                write(text, 10., FontWeight::NORMAL, ink.muted, (x, bottom + 12.0), (anchor, 0.5), window, cx);
            }
        }

        let smooth = |values: &[f32]| soften(values, (values.len() / 40).clamp(1, 6));
        let points = |values: &[f32]| -> Vec<(f32, f32)> {
            smooth(values).iter().enumerate().map(|(i, v)| (x_of(i), y_of(*v))).collect()
        };
        let traced = |line: &[(f32, f32)], mut path: PathBuilder| {
            path.move_to(at(line[0].0, line[0].1));
            curve_through(&mut path, line);
            path
        };

        // Each network, thin and quiet under the total.
        for (color, values) in trace.lines.iter().filter(|(_, v)| v.len() == count && v.iter().any(|x| *x > 0.0)) {
            let line = points(values);
            draw(traced(&line, pen(1.0)), ink.tone(*color).opacity(0.75), window);
        }

        let ramp = palette::download_ramp().map(|c| ink.tone(c));
        let line = points(&trace.total);
        let along = |from: Hsla, to: Hsla| linear_gradient(90., linear_color_stop(from, 0.), linear_color_stop(to, 1.));
        let mut area = traced(&line, PathBuilder::fill());
        area.line_to(at(line[count - 1].0, bottom));
        area.line_to(at(line[0].0, bottom));
        area.close();
        let wash = linear_gradient(180., linear_color_stop(ramp[2].opacity(0.2), 0.), linear_color_stop(ramp[2].opacity(0.0), 1.));
        draw(area, wash, window);
        draw(traced(&line, pen(6.0)), along(ramp[0].opacity(0.10), ramp[4].opacity(0.12)), window);
        draw(traced(&line, pen(3.0)), along(ramp[0].opacity(0.22), ramp[4].opacity(0.22)), window);
        draw(traced(&line, pen(if labels { 1.6 } else { 1.3 })), along(ramp[0], ramp[4]), window);

        if let Some(x) = mouse.map(|m| f32::from(m.x)).filter(|x| labels && *x >= left && *x <= right) {
            let i = (((x - left) / (right - left)) * (count - 1) as f32).round() as usize;
            let (hx, hy) = line[i.min(count - 1)];
            upright(hx, top, bottom - top, ink.grid(), window);
            dot(hx, hy, 3.4, ramp[1], window);
            dot(hx, hy, 1.4, if ink.dark { black() } else { white() }, window);
            let at_secs = (trace.seconds as f64 * i as f64 / (count - 1) as f64).round() as u64;
            let text = t!("trace-readout", speed = format::speed(trace.total[i.min(count - 1)] as u64), time = elapsed(at_secs));
            pill(text, hx, top + 22.0, (left, right), ink, window, cx);
        }
    })
}

#[cfg(test)]
mod tests {
    use super::elapsed;

    #[test]
    fn times_read_plainly() {
        assert_eq!(elapsed(12), "12 s");
        assert_eq!(elapsed(240), "4 min");
        assert_eq!(elapsed(3900), "1 h 5 min");
        assert_eq!(elapsed(7200), "2 h");
    }
}
