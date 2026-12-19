//! When data arrives: a small grid with a row per day and a cell per hour,
//! glowing brighter the more was downloaded.

use gpui_kit::*;

use crate::plot::{Ink, hover_canvas, pill, rect, snap, write};
use crate::{format, palette};

pub struct Heat {
    /// Day name and bytes for each of its 24 hours, oldest day first.
    pub days: Vec<(String, [u64; 24])>,
    /// The hour running now; later cells of the last day are still to come.
    pub hour: usize,
    pub ink: Ink,
}

/// Brightness of a cell, 0 to 1. The root keeps quiet hours visible next to
/// one very busy one.
fn warmth(bytes: u64, most: u64) -> f32 {
    if bytes == 0 || most == 0 { 0.0 } else { (bytes as f32 / most as f32).sqrt().clamp(0.12, 1.0) }
}

pub fn heat(chart: Heat) -> impl IntoElement {
    hover_canvas("heat-chart", move |b, mouse, window, cx| {
        let Heat { days, hour, ink } = chart;
        let (left, top) = (f32::from(b.left()) + 30.0, f32::from(b.top()) + 26.0);
        let (right, bottom) = (f32::from(b.right()), f32::from(b.bottom()) - 18.0);
        let (step_x, step_y) = ((right - left) / 24.0, (bottom - top) / days.len().max(1) as f32);
        let (w, h) = (snap(step_x - 3.0, window), snap(step_y - 3.0, window));
        let most = days.iter().flat_map(|d| d.1).max().unwrap_or(0);
        let lavender = ink.tone(palette::lavender());
        let deep = ink.tone(palette::download_ramp()[4]);
        let quiet = if ink.dark { white().opacity(0.05) } else { black().opacity(0.045) };
        let hovered = mouse.and_then(|m| {
            let (x, y) = ((f32::from(m.x) - left) / step_x, (f32::from(m.y) - top) / step_y);
            (x >= 0.0 && y >= 0.0 && x < 24.0 && (y as usize) < days.len()).then_some((y as usize, x as usize))
        });
        for (row, (name, hours)) in days.iter().enumerate() {
            let y = snap(top + step_y * row as f32, window);
            write(name.clone(), 10., FontWeight::NORMAL, ink.muted, (left - 8.0, y + h / 2.0), (1.0, 0.5), window, cx);
            for (i, bytes) in hours.iter().enumerate() {
                let to_come = row + 1 == days.len() && i > hour;
                let glow = warmth(*bytes, most);
                let fill: Background = if glow > 0.0 {
                    // From violet to lavender as it gets busier.
                    let color = deep.blend(lavender.opacity(glow)).opacity(0.25 + 0.75 * glow);
                    linear_gradient(180., linear_color_stop(color, 0.), linear_color_stop(color.opacity(0.72), 1.))
                } else {
                    quiet.opacity(if to_come { 0.45 } else { 1.0 }).into()
                };
                let cell = rect(snap(left + step_x * i as f32, window), y, w, h);
                let edge = if hovered == Some((row, i)) { ink.text.opacity(0.7) } else { transparent_black() };
                window.paint_quad(quad(cell, px(2.5), fill, px(1.), edge, BorderStyle::Solid));
            }
        }
        for i in (0..24).step_by(6) {
            let at = (left + step_x * i as f32, bottom + 10.0);
            write(format!("{i:02}:00"), 10., FontWeight::NORMAL, ink.muted, at, (0.0, 0.5), window, cx);
        }
        if let Some((row, i)) = hovered {
            let text = t!("chart-heat-readout", day = days[row].0.as_str(), hour = format!("{i:02}:00"), size = format::bytes(days[row].1[i]));
            let x = left + step_x * (i as f32 + 0.5);
            pill(text, x, top + step_y * row as f32 - 4.0, (left, right), ink, window, cx);
        }
    })
}

#[cfg(test)]
mod tests {
    // Named one by one: GPUI's own `test` would hide the standard one.
    use super::warmth;

    #[test]
    fn any_download_shows_and_only_silence_is_dark() {
        assert_eq!(warmth(0, 100), 0.0);
        assert_eq!(warmth(5, 0), 0.0);
        assert_eq!(warmth(100, 100), 1.0);
        assert_eq!(warmth(25, 100), 0.5);
        assert!(warmth(1, 1_000_000_000) > 0.1);
    }
}
