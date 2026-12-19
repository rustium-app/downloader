//! Shared pieces for the dashboard's charts: round axis steps, smooth curves,
//! pens, labels and the hover readout. The small maths functions are pure;
//! the painting helpers below them draw on a GPUI canvas.

use gpui_kit::*;

use crate::palette;

/// Everything a chart needs to know about the surface it is drawn on.
#[derive(Clone, Copy)]
pub struct Ink {
    pub dark: bool,
    pub text: Hsla,
    pub muted: Hsla,
    /// The card under the chart.
    pub card: Hsla,
}

impl Ink {
    /// The sprint palette is made for dark surfaces; on light ones its
    /// colours are deepened so thin lines still stand out.
    pub fn tone(&self, c: Hsla) -> Hsla {
        if self.dark {
            c
        } else if (0.1..0.53).contains(&c.h) {
            // Yellow to cyan look lighter than other colours do.
            Hsla { l: (c.l * 0.78).min(0.45), ..c }
        } else {
            Hsla { l: (c.l * 0.86).min(0.66), s: c.s * 0.85, ..c }
        }
    }

    pub fn grid(&self) -> Hsla {
        if self.dark { white().opacity(0.08) } else { black().opacity(0.07) }
    }
}

/// The smallest round number at or above `v` that quarters cleanly, so the
/// axis can carry four even steps.
pub fn round_up(v: f64, least: f64) -> f64 {
    let v = v.max(least);
    let unit = 10f64.powf(v.log10().floor());
    [1.0, 1.2, 1.6, 2.0, 2.4, 3.2, 4.0, 6.0, 8.0].iter().map(|s| s * unit).find(|s| *s >= v * 0.999_999).unwrap_or(10.0 * unit)
}

/// Axis labels drop digits that say nothing: "16 MB", not "16.0 MB".
pub fn short(text: String) -> String {
    let mark = t!("format-decimal");
    match text.split_once(' ') {
        Some((n, unit)) if n.contains(mark.as_str()) => format!("{} {unit}", n.trim_end_matches('0').trim_end_matches(mark.as_str())),
        _ => text,
    }
}

/// Averages each value with its neighbours, nearest counting most. Towards
/// the ends fewer neighbours count, so the first and last value stay as they are.
pub fn soften(values: &[f32], reach: usize) -> Vec<f32> {
    let spread = (reach as f32 / 2.0).max(0.5);
    (0..values.len())
        .map(|i| {
            let reach = reach.min(i).min(values.len() - 1 - i);
            let (from, to) = (i - reach, i + reach + 1);
            let (mut sum, mut weights) = (0.0, 0.0);
            for (j, v) in values.iter().enumerate().take(to).skip(from) {
                let d = (j as f32 - i as f32) / spread;
                let w = (-0.5 * d * d).exp();
                sum += v * w;
                weights += w;
            }
            sum / weights
        })
        .collect()
}

/// A slope at every point for a smooth curve that passes through all of them
/// and never swings above or below its neighbours.
pub fn slopes(p: &[(f32, f32)]) -> Vec<f32> {
    let n = p.len();
    if n < 2 {
        return vec![0.0; n];
    }
    let secant: Vec<f32> = p.windows(2).map(|w| (w[1].1 - w[0].1) / (w[1].0 - w[0].0).max(1e-3)).collect();
    let mut m = vec![0.0; n];
    (m[0], m[n - 1]) = (secant[0], secant[n - 2]);
    for i in 1..n - 1 {
        // Flat at peaks and dips; elsewhere the middle of both sides, held
        // back where that would be steep enough to overshoot.
        let (a, b) = (secant[i - 1], secant[i]);
        let most = 3.0 * a.abs().min(b.abs());
        m[i] = if a * b <= 0.0 { 0.0 } else { ((a + b) / 2.0).clamp(-most, most) };
    }
    m
}

pub fn at(x: f32, y: f32) -> Point<Pixels> {
    point(px(x), px(y))
}

/// Adds a smooth curve through `p` to a path that is already at its first point.
pub fn curve_through(path: &mut PathBuilder, p: &[(f32, f32)]) {
    let m = slopes(p);
    for i in 1..p.len() {
        let ((x0, y0), (x1, y1)) = (p[i - 1], p[i]);
        let third = (x1 - x0) / 3.0;
        path.cubic_bezier_to(at(x1, y1), at(x0 + third, y0 + m[i - 1] * third), at(x1 - third, y1 - m[i] * third));
    }
}

/// Adds straight lines through `p` with their corners rounded off.
pub fn rounded_line(path: &mut PathBuilder, p: &[(f32, f32)], radius: f32) {
    for i in 1..p.len() {
        let Some(next) = p.get(i + 1) else {
            path.line_to(at(p[i].0, p[i].1));
            break;
        };
        let cut = |to: (f32, f32)| {
            let (dx, dy) = (to.0 - p[i].0, to.1 - p[i].1);
            let len = (dx * dx + dy * dy).sqrt().max(1e-3);
            let k = radius.min(len / 2.0) / len;
            at(p[i].0 + dx * k, p[i].1 + dy * k)
        };
        path.line_to(cut(p[i - 1]));
        path.curve_to(cut(*next), at(p[i].0, p[i].1));
    }
}

/// A round-ended line of the given width.
pub fn pen(width: f32) -> PathBuilder {
    PathBuilder::default().with_style(PathStyle::Stroke(StrokeOptions {
        line_width: width,
        line_cap: LineCap::Round,
        line_join: LineJoin::Round,
        ..Default::default()
    }))
}

pub fn draw(path: PathBuilder, color: impl Into<Background>, window: &mut Window) {
    if let Ok(path) = path.build() {
        window.paint_path(path, color);
    }
}

/// Paints one line of text; `anchor` is the point of the text (0 to 1 across
/// and down) that lands on `pos`.
#[allow(clippy::too_many_arguments)]
pub fn write(
    text: impl Into<SharedString>,
    size: f32,
    weight: FontWeight,
    color: Hsla,
    pos: (f32, f32),
    anchor: (f32, f32),
    window: &mut Window,
    cx: &mut App,
) -> f32 {
    let text = text.into();
    let mut run = window.text_style().to_run(text.len());
    (run.color, run.font.weight) = (color, weight);
    let line = window.text_system().shape_line(text, px(size), &[run], None);
    let (width, height) = (f32::from(line.width), size * 1.4);
    let origin = at(pos.0 - width * anchor.0, pos.1 - height * anchor.1);
    let _ = line.paint(origin, px(height), TextAlign::Left, None, window, cx);
    width
}

pub fn rect(x: f32, y: f32, w: f32, h: f32) -> Bounds<Pixels> {
    Bounds::new(at(x, y), size(px(w), px(h)))
}

/// Moves a position onto the screen's own pixel grid, so fine lines and thin
/// bars come out equally sharp at any display scale.
pub fn snap(v: f32, window: &Window) -> f32 {
    let scale = window.scale_factor();
    (v * scale).round() / scale
}

/// One crisp horizontal line, as thick as a single pixel of the screen (two
/// on very dense ones).
pub fn hairline(x: f32, y: f32, w: f32, color: Hsla, window: &mut Window) {
    let thick = window.scale_factor().round().max(1.0) / window.scale_factor();
    window.paint_quad(fill(rect(x, snap(y, window), w, thick), color));
}

/// The same, top to bottom.
pub fn upright(x: f32, y: f32, h: f32, color: Hsla, window: &mut Window) {
    let thick = window.scale_factor().round().max(1.0) / window.scale_factor();
    window.paint_quad(fill(rect(snap(x, window), y, thick, h), color));
}

/// The frosted column behind the point under the mouse, after the reference:
/// clear at the top, milky at the bottom.
pub fn frosted_column(x: f32, top: f32, bottom: f32, width: f32, ink: Ink, window: &mut Window) {
    let (tint, strong) = if ink.dark { (white(), 0.42) } else { (palette::lavender(), 0.55) };
    let glass = linear_gradient(
        180.,
        linear_color_stop(tint.opacity(0.05), 0.),
        linear_color_stop(tint.opacity(strong), 1.),
    );
    let b = rect(x - width / 2.0, top, width, (bottom - top).max(width));
    window.paint_quad(quad(b, px(width / 2.0), glass, px(1.), tint.opacity(0.14), BorderStyle::Solid));
}

/// The value under the mouse, in a pill that stays inside `within`.
pub fn pill(text: String, x: f32, bottom: f32, within: (f32, f32), ink: Ink, window: &mut Window, cx: &mut App) {
    let (bg, fg) = if ink.dark { (white(), hsla(0., 0., 0.07, 1.)) } else { (hsla(0., 0., 0.11, 1.), white()) };
    let mut run = window.text_style().to_run(text.len());
    run.font.weight = FontWeight::SEMIBOLD;
    let probe = window.text_system().shape_line(text.clone().into(), px(11.), &[run], None);
    let width = f32::from(probe.width) + 18.0;
    let left = (x - width / 2.0).clamp(within.0, (within.1 - width).max(within.0));
    let b = rect(left, bottom - 21.0, width, 21.0);
    let shadow = BoxShadow {
        color: black().opacity(0.28),
        offset: point(px(0.), px(4.)),
        blur_radius: px(12.),
        spread_radius: px(0.),
        inset: false,
    };
    window.paint_drop_shadows(b, Corners::all(px(10.5)), &[shadow]);
    window.paint_quad(quad(b, px(10.5), bg, px(0.), transparent_black(), BorderStyle::Solid));
    write(text, 11., FontWeight::SEMIBOLD, fg, (left + width / 2.0, bottom - 10.5), (0.5, 0.5), window, cx);
}

pub fn dot(x: f32, y: f32, r: f32, color: Hsla, window: &mut Window) {
    window.paint_quad(quad(rect(x - r, y - r, r * 2.0, r * 2.0), px(r), color, px(0.), transparent_black(), BorderStyle::Solid));
}

/// Where the light ends for a share of `width`: nothing for none, and any
/// share at all reaches far enough to be seen.
pub fn head_at(share: f64, width: f32) -> f32 {
    match share {
        s if s <= 0.0 => 0.0,
        s if s >= 1.0 => width,
        s => (s as f32 * width).clamp(6.0_f32.min(width), width),
    }
}

/// A share as fine lines of light, after the flowing-light film: a few
/// hair-thin strands fan in from the left and meet in a bright head where
/// the share ends, over a faint track. `ramp` colours them from start to head.
pub fn light_strands(share: f64, ramp: [Hsla; 3], ink: Ink) -> impl IntoElement {
    canvas(
        |_, _, _| (),
        move |b, _, window, _| {
            if !in_view(b, window) {
                return;
            }
            let (left, width, height) = (f32::from(b.left()), f32::from(b.size.width), f32::from(b.size.height));
            let mid = snap(f32::from(b.top()) + height * 0.5, window);
            hairline(left, mid, width, ink.grid(), window);
            let reach = head_at(share, width);
            if reach <= 0.0 {
                return;
            }
            let head = left + reach;
            let colour = |at: f32| {
                let c = if at < 0.5 { ramp[0].blend(ramp[1].opacity(at * 2.0)) } else { ramp[1].blend(ramp[2].opacity(at * 2.0 - 1.0)) };
                ink.tone(c)
            };
            let along = |from: Hsla, to: Hsla| linear_gradient(90., linear_color_stop(from, 0.), linear_color_stop(to, 1.));
            // The strands fan over most of the room at the start and meet at the
            // head. A short reach fans out less, so its strands still meet gently.
            let spread = height * 0.46 / 4.0 * (reach / 90.0).min(1.0);
            let glow = if ink.dark { 1.0 } else { 0.6 };
            for (k, (offset, thick, strength)) in [
                (-4.0, 0.8, 0.42),
                (-3.0, 0.9, 0.54),
                (-2.1, 1.0, 0.66),
                (-1.3, 1.1, 0.8),
                (-0.6, 1.2, 0.95),
                (0.6, 1.2, 0.9),
                (1.3, 1.1, 0.76),
                (2.1, 1.0, 0.62),
                (3.0, 0.9, 0.5),
                (4.0, 0.8, 0.38),
            ]
            .into_iter()
            .enumerate()
            {
                let points: Vec<(f32, f32)> = (0..=20)
                    .map(|i| {
                        let u = i as f32 / 20.0;
                        let weave = 1.0 + 0.16 * (u * std::f32::consts::TAU + k as f32 * 1.3).sin();
                        (left + reach * u, mid + offset * spread * (1.0 - u).powf(1.3) * weave)
                    })
                    .collect();
                let traced = |mut path: PathBuilder| {
                    path.move_to(at(points[0].0, points[0].1));
                    curve_through(&mut path, &points);
                    path
                };
                if strength >= 0.6 {
                    let haze = strength * 0.18 * glow;
                    draw(traced(pen(thick * 3.0)), along(colour(0.0).opacity(0.0), colour(1.0).opacity(haze)), window);
                }
                draw(traced(pen(thick)), along(colour(0.0).opacity(strength * 0.68), colour(1.0).opacity((strength * 1.2).min(1.0))), window);
            }
            // The bright core, with the same two soft glows as the speed chart.
            let core = |width: f32| {
                let mut path = pen(width);
                path.move_to(at(left, mid));
                path.line_to(at(head, mid));
                path
            };
            draw(core(7.0), along(colour(0.0).opacity(0.0), colour(1.0).opacity(0.1 * glow)), window);
            draw(core(3.5), along(colour(0.0).opacity(0.04 * glow), colour(1.0).opacity(0.22 * glow)), window);
            draw(core(1.4), along(colour(0.0).opacity(0.45), colour(1.0)), window);
            // The white-hot head.
            let hot = if ink.dark { white() } else { colour(1.0) };
            dot(head, mid, 6.5, colour(1.0).opacity(0.16 * glow), window);
            dot(head, mid, 3.4, colour(1.0).opacity(0.5), window);
            dot(head, mid, 2.0, hot, window);
        },
    )
    .size_full()
}


/// Whether any of a chart is inside the visible part of the dashboard. What
/// is scrolled away isn't worth drawing.
pub fn in_view(bounds: Bounds<Pixels>, window: &Window) -> bool {
    bounds.intersects(&window.content_mask().bounds)
}

/// A canvas that repaints while the mouse moves over it and tells the painter
/// where the mouse is.
pub fn hover_canvas(
    id: &'static str,
    paint: impl FnOnce(Bounds<Pixels>, Option<Point<Pixels>>, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    div()
        .id(id)
        .size_full()
        .on_mouse_move(|_, window, _| window.refresh())
        .on_hover(|_, window, _| window.refresh())
        .child(
            canvas(
                |bounds, window, _| window.insert_hitbox(bounds, HitboxBehavior::Normal),
                move |bounds, hitbox, window, cx| {
                    if in_view(bounds, window) {
                        let mouse = hitbox.is_hovered(window).then(|| window.mouse_position());
                        paint(bounds, mouse, window, cx)
                    }
                },
            )
            .size_full(),
        )
}

#[cfg(test)]
mod tests {
    // Named one by one: GPUI's own `test` would hide the standard one.
    use super::{Ink, head_at, round_up, short, slopes, soften};
    use crate::palette;

    #[test]
    fn scales_are_round_and_never_too_small() {
        assert_eq!(round_up(0.0, 100.0), 100.0);
        assert_eq!(round_up(101.0, 1.0), 120.0);
        assert_eq!(round_up(17_300_000.0, 1.0), 20_000_000.0);
        assert_eq!(round_up(9.1, 1.0), 10.0);
        assert_eq!(round_up(4_000.0, 1.0), 4_000.0);
    }

    #[test]
    fn colours_deepen_only_on_light_surfaces() {
        let grey = gpui::hsla(0., 0., 0.5, 1.);
        let ink = |dark| Ink { dark, text: grey, muted: grey, card: grey };
        for c in palette::download_ramp().into_iter().chain(palette::upload_ramp()).chain([palette::lavender()]) {
            assert_eq!(ink(true).tone(c), c);
            let light = ink(false).tone(c);
            assert!(light.l < c.l && light.l <= 0.66 && light.h == c.h);
        }
    }

    #[test]
    fn the_light_never_hides_or_overstates_a_share() {
        assert_eq!(head_at(0.0, 120.0), 0.0);
        assert_eq!(head_at(0.001, 120.0), 6.0, "any share at all shows");
        assert_eq!(head_at(0.5, 120.0), 60.0);
        assert_eq!(head_at(1.0, 120.0), 120.0);
        assert_eq!(head_at(2.0, 120.0), 120.0);
        assert_eq!(head_at(0.01, 4.0), 4.0, "never past the end");
    }

    #[test]
    fn axis_labels_are_short() {
        assert_eq!(short("16.0 MB/s".into()), "16 MB/s");
        assert_eq!(short("3.20 GB".into()), "3.2 GB");
        assert_eq!(short("100 KB".into()), "100 KB");
        assert_eq!(short("0".into()), "0");
    }

    #[test]
    fn softening_keeps_level_stretches_level() {
        assert!(soften(&[5.0; 20], 4).iter().all(|v| (v - 5.0).abs() < 1e-4));
        let spike = soften(&[0.0, 0.0, 0.0, 9.0, 0.0, 0.0, 0.0], 2);
        assert!(spike[3] < 9.0 && spike[3] > spike[2] && spike[2] > 0.0);
        let end = soften(&[1.0, 2.0, 8.0], 2);
        assert_eq!((end[0], end[2]), (1.0, 8.0));
    }

    #[test]
    fn curves_do_not_overshoot() {
        let m = slopes(&[(0.0, 0.0), (1.0, 5.0), (2.0, 5.0), (3.0, 0.0)]);
        // Level along the plateau, so it can't bulge above it.
        assert_eq!((m[1], m[2]), (0.0, 0.0));
        assert_eq!(slopes(&[(0.0, 1.0)]), vec![0.0]);
    }
}
