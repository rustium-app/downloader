//! A 3D view of how speed behaved over the last ten minutes: one ridge per
//! twenty seconds, newest in front. Along a ridge runs the speed; the higher
//! it rises, the more of that time was spent at that speed.

use gpui_kit::*;

use crate::plot::{Ink, at, curve_through, draw, in_view, pen, round_up, short, soften, write};
use crate::{format, palette, stats};

/// Seconds in one ridge.
const SLICE: i64 = 20;
/// Points along a ridge.
const BINS: usize = 36;

#[derive(Clone, Debug, PartialEq)]
pub struct Ridge {
    /// Seconds between now and the middle of the slice.
    pub age: f64,
    /// Share of time at each speed, slowest first; 1.0 is the tallest ridge.
    pub shape: Vec<f32>,
    /// Average speed, 0 to 1 of the scale.
    pub mean: f32,
}

pub struct Ridges {
    pub ridges: Vec<Ridge>,
    /// The speed at the far end of each ridge, bytes per second.
    pub scale: f64,
}

/// Works out the ridges, oldest first. Slices without any data are left out.
pub fn ridges(history: &[(i64, [f32; 2])], clock: f64) -> Ridges {
    let most = history.iter().map(|(_, v)| v[0]).fold(0.0, f32::max) as f64;
    let scale = round_up(most * 1.1, 100_000.0);
    let mut ridges: Vec<Ridge> = Vec::new();
    // Slices start at the same seconds every time, so a ridge keeps its shape as it moves back.
    for slice in history.chunk_by(|a, b| a.0.div_euclid(SLICE) == b.0.div_euclid(SLICE)) {
        let sum: f32 = slice.iter().map(|(_, v)| v[0]).sum();
        if sum <= 0.0 {
            continue;
        }
        let mut shape = vec![0.0f32; BINS];
        for (_, v) in slice {
            let pos = (v[0] as f64 / scale) as f32 * (BINS - 1) as f32;
            for (i, s) in shape.iter_mut().enumerate() {
                let d = (i as f32 - pos) / 2.0;
                *s += (-0.5 * d * d).exp();
            }
        }
        let start = slice[0].0.div_euclid(SLICE) * SLICE;
        ridges.push(Ridge {
            age: clock - (start as f64 + SLICE as f64 / 2.0),
            shape,
            mean: sum / slice.len() as f32 / scale as f32,
        });
    }
    // Neighbouring slices lean on each other a little, so the surface reads as one landscape.
    for bin in 0..BINS {
        let across: Vec<f32> = ridges.iter().map(|r| r.shape[bin]).collect();
        for (r, v) in ridges.iter_mut().zip(soften(&across, 2)) {
            r.shape[bin] = v;
        }
    }
    let tallest = ridges.iter().flat_map(|r| &r.shape).copied().fold(0.0, f32::max).max(1e-3);
    ridges.iter_mut().flat_map(|r| &mut r.shape).for_each(|v| *v /= tallest);
    Ridges { ridges, scale }
}

/// Slow is violet, fast is mint.
fn speed_color(share: f32) -> Hsla {
    let ramp = palette::download_ramp();
    let pos = (1.0 - share.clamp(0.0, 1.0)) * (ramp.len() - 1) as f32;
    let i = (pos as usize).min(ramp.len() - 2);
    ramp[i].blend(ramp[i + 1].opacity(pos - i as f32))
}

pub fn landscape(data: Ridges, ink: Ink) -> impl IntoElement {
    canvas(
        |_, _, _| (),
        move |b, _, window, cx| {
            if !in_view(b, window) {
                return;
            }
            let (w, h) = (f32::from(b.size.width), f32::from(b.size.height));
            let (bx, by) = (f32::from(b.left()), f32::from(b.top()));
            // The floor is a tilted square: `along` is the speed axis, coming
            // towards the viewer; `away` is time, going back.
            let wide = (w - 90.0).min(h * 2.5);
            let along = (wide * 0.44, h * 0.3);
            let away = (wide * 0.56, -h * 0.2);
            let tall = h * 0.42;
            let left = bx + (w - wide) / 2.0 - 10.0;
            let origin = (left, by + h * 0.64);
            let place = |speed: f32, age: f32, up: f32| {
                (origin.0 + along.0 * speed + away.0 * age, origin.1 + along.1 * speed + away.1 * age - tall * up)
            };
            let wire = |from: (f32, f32), to: (f32, f32), window: &mut Window| {
                let mut line = PathBuilder::stroke(px(1.));
                line.move_to(at(from.0, from.1));
                line.line_to(at(to.0, to.1));
                draw(line, ink.grid(), window);
            };
            // The two back walls and the floor's edges.
            for i in 0..=4 {
                let s = i as f32 / 4.0;
                wire(place(0.0, 0.0, s), place(0.0, 1.0, s), window);
                wire(place(0.0, 1.0, s), place(1.0, 1.0, s), window);
                wire(place(0.0, s, 0.0), place(0.0, s, 1.0), window);
                wire(place(s, 1.0, 0.0), place(s, 1.0, 1.0), window);
            }
            wire(place(0.0, 0.0, 0.0), place(1.0, 0.0, 0.0), window);
            wire(place(1.0, 0.0, 0.0), place(1.0, 1.0, 0.0), window);

            let reach = stats::HISTORY as f32;
            for ridge in data.ridges.iter().filter(|r| (0.0..=reach as f64).contains(&r.age)) {
                let age = ridge.age as f32 / reach;
                let top: Vec<(f32, f32)> =
                    ridge.shape.iter().enumerate().map(|(i, v)| place(i as f32 / (BINS - 1) as f32, age, *v)).collect();
                let (from, to) = (place(0.0, age, 0.0), place(1.0, age, 0.0));
                let traced = |mut path: PathBuilder| {
                    path.move_to(at(top[0].0, top[0].1));
                    curve_through(&mut path, &top);
                    path
                };
                // Older ridges sink back into the dark.
                let color = ink.tone(speed_color(ridge.mean));
                let near = 1.0 - 0.45 * age;
                let face = color.blend(ink.card.opacity(1.0 - near));
                // A gap in the card's colour keeps each ridge apart from the one behind it.
                draw(traced(pen(3.5)), ink.card, window);
                let mut body = traced(PathBuilder::fill());
                body.line_to(at(to.0, to.1));
                body.line_to(at(from.0, from.1));
                body.close();
                let shade = face.blend(ink.card.opacity(0.72));
                draw(body, linear_gradient(180., linear_color_stop(face, 0.1), linear_color_stop(shade, 1.)), window);
                draw(traced(pen(1.0)), face.blend(white().opacity(if ink.dark { 0.35 } else { 0.2 })), window);
            }

            let mut label = |text: String, pos: (f32, f32), shift: (f32, f32), anchor: (f32, f32)| {
                let pos = (pos.0 + shift.0, pos.1 + shift.1);
                write(text, 10., FontWeight::NORMAL, ink.muted, pos, anchor, window, cx);
            };
            for s in [0.0f32, 0.5, 1.0] {
                let text = if s == 0.0 { "0".to_string() } else { short(format::speed((data.scale * s as f64) as u64)) };
                label(text, place(s, 0.0, 0.0), (-8.0, 8.0), (1.0, 0.3));
            }
            let ages = [
                (0.0, t!("chart-now")),
                (0.5, t!("time-minutes", m = 5)),
                (1.0, t!("chart-time-ago", time = t!("time-minutes", m = 10))),
            ];
            for (s, text) in ages {
                label(text, place(1.0, s, 0.0), (8.0, 8.0), (0.0, 0.3));
            }
        },
    )
    .size_full()
}

#[cfg(test)]
mod tests {
    // Named one by one: GPUI's own `test` would hide the standard one.
    use super::{BINS, ridges, speed_color};
    use crate::palette;

    #[test]
    fn a_steady_speed_makes_one_peak_in_the_right_place() {
        let history: Vec<(i64, [f32; 2])> = (0..60).map(|s| (s, [5_000_000.0, 0.0])).collect();
        let r = ridges(&history, 60.0);
        assert_eq!(r.ridges.len(), 3);
        assert_eq!(r.scale, 6_000_000.0);
        let shape = &r.ridges[1].shape;
        let peak = (0..BINS).max_by(|a, b| shape[*a].total_cmp(&shape[*b])).unwrap();
        assert_eq!(peak, (5.0 / 6.0 * (BINS - 1) as f32).round() as usize);
        assert!((shape[peak] - 1.0).abs() < 1e-3);
        assert_eq!(r.ridges[2].age, 10.0);
    }

    #[test]
    fn quiet_stretches_have_no_ridge() {
        let history: Vec<(i64, [f32; 2])> = (0..80).map(|s| (s, [if s < 40 { 0.0 } else { 100.0 }, 0.0])).collect();
        assert_eq!(ridges(&history, 80.0).ridges.len(), 2);
        assert!(ridges(&[], 0.0).ridges.is_empty());
    }

    #[test]
    fn colours_run_from_violet_to_mint() {
        let ramp = palette::download_ramp();
        assert_eq!(speed_color(1.0), ramp[0]);
        assert_eq!(speed_color(2.0), ramp[0]);
        assert!((speed_color(0.0).h - ramp[4].h).abs() < 0.01);
    }
}
