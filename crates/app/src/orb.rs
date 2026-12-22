//! Overall progress as a glass orb filling with light. The glass (its rim,
//! colour fringes and highlights) is computed once per size into two small
//! images; the liquid between them is a pair of live GPUI paths, whose slow
//! swell only moves while something downloads.

use std::cell::{Cell, RefCell};
use std::sync::Arc;
use std::time::Instant;

use gpui_kit::*;
use image::{Frame, RgbaImage};

use crate::palette;
use crate::plot::{Ink, at, draw, in_view, pen};

/// The liquid's radius inside the glass wall, as a share of the orb's.
const INSIDE: f32 = 0.925;
/// Samples across the liquid's surface.
const WAVE_POINTS: usize = 64;

/// The two glass layers, for one size in device pixels and one theme.
struct Glass {
    key: (u32, bool),
    back: Arc<RenderImage>,
    front: Arc<RenderImage>,
}

#[derive(Clone, Copy, Default)]
struct Motion {
    last: Option<Instant>,
    phase: f32,
    /// The level shown, easing towards the real one.
    level: Option<f32>,
}

thread_local! {
    static GLASS: RefCell<Option<Glass>> = const { RefCell::new(None) };
    static MOTION: Cell<Motion> = const { Cell::new(Motion { last: None, phase: 0.0, level: None }) };
}

impl Motion {
    fn step(self, now: Instant, moving: bool, target: f32) -> Motion {
        // After a long gap (the dashboard was closed) the orb starts at its real level. It only
        // eases upward: a new batch starts lower than the last one ended, and draining from
        // full would show a fill that isn't true for a moment, so it goes straight there.
        let dt = self.last.map(|l| now.duration_since(l).as_secs_f32()).filter(|dt| *dt < 1.0);
        let level = match (self.level, dt) {
            (Some(level), Some(dt)) if target >= level => level + (target - level) * (1.0 - (-3.0 * dt).exp()),
            _ => target,
        };
        let phase = if moving { self.phase + dt.unwrap_or(0.0) * 1.1 } else { self.phase };
        Motion { last: Some(now), phase, level: Some(level) }
    }
}

/// Whether the orb still has somewhere to move to.
pub fn settling(target: f32) -> bool {
    MOTION.with(|m| m.get().level.is_some_and(|l| (l - target).abs() > 0.002))
}

/// `level`: how full it is, 0 to 1. `moving`: data is arriving.
pub fn orb(level: f32, moving: bool, ink: Ink) -> impl IntoElement {
    canvas(
        |_, _, _| (),
        move |b, _, window, _| {
            let motion = MOTION.with(|m| {
                let next = m.get().step(Instant::now(), moving, level);
                m.set(next);
                next
            });
            if !in_view(b, window) {
                return;
            }
            let side = f32::from(b.size.width.min(b.size.height));
            let radius = side / 2.0;
            let center = (f32::from(b.center().x), f32::from(b.center().y));
            let circle = Bounds::centered_at(b.center(), size(px(side), px(side)));
            let shown = motion.level.unwrap_or(level);

            // Light spilling from the liquid onto the card.
            let spill = |color: Hsla, strength: f32, y: f32, blur: f32| BoxShadow {
                color: color.opacity(strength * if ink.dark { 1.0 } else { 0.6 }),
                offset: point(px(0.), px(y)),
                blur_radius: px(blur),
                spread_radius: px(-radius * 0.3),
                inset: false,
            };
            let [_, _, _, blue, violet] = palette::download_ramp();
            let lit = 0.12 + 0.3 * shown;
            window.paint_drop_shadows(
                circle,
                Corners::all(px(radius)),
                &[spill(violet, lit, radius * 0.5, radius * 0.6), spill(blue, lit * 0.8, radius * 0.15, radius * 0.5)],
            );

            let pixels = (side * window.scale_factor()).round().max(8.0) as u32;
            let (back, front) = glass(pixels, ink.dark, window);
            let _ = window.paint_image(circle, circle, Corners::default(), back, 0, false);
            if shown > 0.001 {
                liquid(center, radius * INSIDE, shown, motion.phase, ink, window);
            }
            let _ = window.paint_image(circle, circle, Corners::default(), front, 0, false);
        },
    )
    .size_full()
}

/// Height of the liquid's surface at `x` (-1 to 1), as a share of the radius.
fn swell(x: f32, phase: f32, level: f32) -> f32 {
    // It settles flat as the orb runs empty or full.
    let room = (level * (1.0 - level) * 4.0).clamp(0.0, 1.0).sqrt();
    room * (0.045 * (2.4 * x + phase).sin() + 0.02 * (4.1 * x - 0.6 * phase + 1.1).sin())
}

/// The liquid's outline: its surface from left to right, then back along the glass.
#[allow(clippy::type_complexity)]
fn outline(level: f32, phase: f32) -> (Vec<(f32, f32)>, Vec<(f32, f32)>) {
    let wall = |x: f32| (1.0 - x * x).max(0.0).sqrt();
    let height = |x: f32| 1.0 - 2.0 * level + swell(x, phase, level);
    // Where the surface meets the glass on one side, found by halving.
    let meets = |side: f32| {
        let (mut wet, mut dry) = (0.0f32, side);
        if height(side) <= 0.0 {
            return side;
        }
        for _ in 0..16 {
            let x = (wet + dry) / 2.0;
            if height(x) < wall(x) { wet = x } else { dry = x }
        }
        wet
    };
    let (left, right) = (meets(-1.0), meets(1.0));
    let (middle, half) = ((left + right) / 2.0, (right - left) / 2.0);
    let (mut surface, mut glass) = (Vec::with_capacity(WAVE_POINTS + 1), Vec::with_capacity(WAVE_POINTS + 1));
    for i in 0..=WAVE_POINTS {
        // Closer together near the sides, where the glass is steep.
        let x = middle - half * (std::f32::consts::PI * i as f32 / WAVE_POINTS as f32).cos();
        surface.push((x, height(x).clamp(-wall(x), wall(x))));
        glass.push((x, wall(x)));
    }
    glass.reverse();
    (surface, glass)
}

fn liquid(center: (f32, f32), radius: f32, level: f32, phase: f32, ink: Ink, window: &mut Window) {
    let [mint, _, cyan, blue, violet] = palette::download_ramp();
    let on = |(x, y): (f32, f32)| at(center.0 + x * radius, center.1 + y * radius);
    let body = |phase: f32| {
        let (surface, wall) = outline(level, phase);
        let mut path = PathBuilder::fill();
        path.move_to(on(surface[0]));
        surface[1..].iter().chain(&wall).for_each(|p| path.line_to(on(*p)));
        path.close();
        path
    };
    // Colours belong to a depth below the surface, whatever the level: mint
    // at the top, then blue, and violet only where it is deep.
    let deep = (2.0 * level).max(0.05);
    let down = |from: Hsla, a: f32, to: Hsla, b: f32| {
        linear_gradient(180., linear_color_stop(from, a / deep), linear_color_stop(to, b / deep))
    };
    // A second swell behind the first gives the liquid its depth.
    draw(body(phase * 0.8 + 2.6), down(cyan.opacity(0.5), 0., violet.opacity(0.5), 1.6), window);
    let front = body(phase);
    if let Ok(front) = front.build() {
        window.paint_path(front.clone(), down(cyan.opacity(0.94), 0., blue.opacity(0.95), 0.9));
        window.paint_path(front.clone(), down(violet.opacity(0.), 0.6, violet, 1.8));
        // The light gathers just under the surface.
        window.paint_path(front, down(mint.opacity(0.85), 0., mint.opacity(0.), 0.5));
    }
    if level < 0.995 {
        let (surface, _) = outline(level, phase);
        // Only where the surface is clear of the glass.
        let open: Vec<_> = surface.into_iter().filter(|(x, y)| y.abs() < (1.0 - x * x).max(0.0).sqrt() - 1e-4).collect();
        if let Some(first) = open.first() {
            let mut line = pen(1.2);
            line.move_to(on(*first));
            open[1..].iter().for_each(|p| line.line_to(on(*p)));
            draw(line, white().opacity(if ink.dark { 0.75 } else { 0.9 }), window);
        }
    }
}

/// The glass for this size and theme, computed the first time it is needed.
fn glass(pixels: u32, dark: bool, window: &mut Window) -> (Arc<RenderImage>, Arc<RenderImage>) {
    GLASS.with(|cell| {
        let mut cell = cell.borrow_mut();
        if let Some(g) = cell.as_ref().filter(|g| g.key == (pixels, dark)) {
            return (g.back.clone(), g.front.clone());
        }
        if let Some(old) = cell.take() {
            let _ = window.drop_image(old.back);
            let _ = window.drop_image(old.front);
        }
        let back = bake(pixels, |x, y| back_glass(x, y, dark));
        let front = bake(pixels, |x, y| front_glass(x, y, dark));
        *cell = Some(Glass { key: (pixels, dark), back: back.clone(), front: front.clone() });
        (back, front)
    })
}

/// Colour with its strength already multiplied in, so layers simply add up.
#[derive(Clone, Copy, Default, Debug)]
struct Light {
    rgb: [f32; 3],
    a: f32,
}

impl Light {
    fn of(rgb: [f32; 3], a: f32) -> Light {
        Light { rgb: rgb.map(|c| c * a), a }
    }

    fn over(self, below: Light) -> Light {
        let k = 1.0 - self.a;
        Light { rgb: std::array::from_fn(|i| self.rgb[i] + below.rgb[i] * k), a: self.a + below.a * k }
    }
}

/// Runs a shader over a square image; positions go from -1 to 1 and the
/// orb's edge is softened over one pixel.
fn bake(pixels: u32, shade: impl Fn(f32, f32) -> Light) -> Arc<RenderImage> {
    let half = pixels as f32 / 2.0;
    let image = RgbaImage::from_fn(pixels, pixels, |px, py| {
        let (x, y) = ((px as f32 + 0.5) / half - 1.0, (py as f32 + 0.5) / half - 1.0);
        let edge = ((1.0 - x.hypot(y)) * half).clamp(0.0, 1.0);
        let light = shade(x, y);
        let byte = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round() as u8;
        let plain = |c: f32| if light.a > 0.0 { byte(c / light.a) } else { 0 };
        // GPUI takes images as blue, green, red.
        image::Rgba([plain(light.rgb[2]), plain(light.rgb[1]), plain(light.rgb[0]), byte(light.a * edge)])
    });
    Arc::new(RenderImage::new(vec![Frame::new(image)]))
}

fn smooth(from: f32, to: f32, v: f32) -> f32 {
    let t = ((v - from) / (to - from)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn bump(v: f32, center: f32, width: f32) -> f32 {
    let d = (v - center) / width;
    (-d * d).exp()
}

/// The inside of the empty orb, behind the liquid.
fn back_glass(x: f32, y: f32, dark: bool) -> Light {
    let r = x.hypot(y);
    let edge = smooth(0.55, 1.0, r);
    let (middle, rim, a) = if dark {
        ([0.035, 0.04, 0.075], [0.12, 0.13, 0.22], 0.9)
    } else {
        ([0.95, 0.96, 1.0], [0.74, 0.78, 0.92], 0.85)
    };
    let base = Light::of(std::array::from_fn(|i| middle[i] + (rim[i] - middle[i]) * edge), a);
    // Light falling in from the upper left lands on the far, lower right wall.
    let pool = bump(x, 0.35, 0.5) * bump(y, 0.55, 0.4) * if dark { 0.16 } else { 0.5 };
    Light::of(if dark { [0.5, 0.55, 1.0] } else { [1.0, 1.0, 1.0] }, pool).over(base)
}

/// The front of the glass: a darker edge where it curves away, colour
/// fringes where it bends the light, and the highlights.
fn front_glass(x: f32, y: f32, dark: bool) -> Light {
    let r = x.hypot(y);
    let angle = y.atan2(x);
    // 1 facing the light at the upper left, -1 opposite it.
    let facing = (angle + 2.25).cos();

    let shade_color = if dark { [0.0, 0.0, 0.02] } else { [0.2, 0.2, 0.5] };
    let curve = Light::of(shade_color, smooth(0.7, 1.0, r).powi(2) * if dark { 0.5 } else { 0.28 });

    // Glass bends each colour by a slightly different amount, so the bright
    // bands at the edge are white with a pink and a cyan side.
    let lit = facing.max(0.0).powi(2) + 0.8 * (-facing).max(0.0).powi(3);
    let split: [f32; 3] = [(0.958, 0.026), (0.936, 0.026), (0.947, 0.038)].map(|(at, width)| bump(r, at, width) * lit);
    let strongest = split.iter().copied().fold(0.0, f32::max);
    let fringe = if strongest > 1e-3 { Light::of(split.map(|c| c / strongest), strongest * 0.95) } else { Light::default() };

    let rim = Light::of([1.0; 3], bump(r, 0.985, 0.012) * if dark { 0.34 } else { 0.8 });
    // A window reflected in the upper left, following the curve.
    let window = bump(r, 0.77, 0.07) * smooth(0.72, 0.98, facing);
    let glint = bump(x, 0.42, 0.1) * bump(y, 0.66, 0.05);
    let shine = Light::of([1.0; 3], (window * 0.75 + glint * 0.28).min(0.9));
    // Light gathered by the orb, spread across its lower half.
    let gathered = Light::of([0.75, 0.95, 1.0], bump(x, 0.2, 0.55) * bump(y, 0.72, 0.22) * 0.16);

    shine.over(rim).over(fringe).over(gathered).over(curve)
}

#[cfg(test)]
mod tests {
    // Named one by one: GPUI's own `test` would hide the standard one.
    use super::{Motion, WAVE_POINTS, back_glass, bake, front_glass, outline, swell};
    use std::time::{Duration, Instant};

    #[test]
    fn liquid_stays_inside_the_glass() {
        for level in [0.0, 0.02, 0.3, 0.5, 0.97, 1.0] {
            let (surface, wall) = outline(level, 1.7);
            for (x, y) in surface.iter().chain(&wall) {
                assert!(x.hypot(*y) <= 1.0001, "{level}: {x} {y}");
            }
            // The middle of the surface sits at the level, give or take the swell.
            let middle = surface[WAVE_POINTS / 2].1;
            assert!((middle - (1.0 - 2.0 * level)).abs() < 0.07, "{level}: {middle}");
        }
        assert_eq!(swell(0.3, 1.0, 1.0), 0.0);
    }

    #[test]
    fn the_orb_is_still_when_nothing_arrives() {
        let t = Instant::now();
        let a = Motion::default().step(t, false, 0.4);
        assert_eq!(a.level, Some(0.4));
        let b = a.step(t + Duration::from_millis(33), false, 0.4);
        assert_eq!((a.phase, a.level), (b.phase, b.level));
        let c = b.step(t + Duration::from_millis(66), true, 0.6);
        assert!(c.phase > b.phase);
        assert!(c.level.unwrap() > 0.4 && c.level.unwrap() < 0.6);
    }

    #[test]
    fn a_new_batch_starts_at_its_own_level() {
        let t = Instant::now();
        let full = Motion::default().step(t, false, 1.0);
        // The last batch ended full; a new download starts at 2%: no draining down from 100%.
        let next = full.step(t + Duration::from_millis(33), true, 0.02);
        assert_eq!(next.level, Some(0.02));
        // From there it rises smoothly.
        let rising = next.step(t + Duration::from_millis(66), true, 0.2);
        assert!(rising.level.unwrap() > 0.02 && rising.level.unwrap() < 0.2);
    }

    #[test]
    fn glass_is_clear_in_the_middle_and_gone_outside() {
        assert!(front_glass(0.0, 0.0, true).a < 0.06);
        assert!(front_glass(-0.6, -0.75, true).a > 0.5);
        let image = bake(40, |x, y| back_glass(x, y, true));
        let bytes = image.as_bytes(0).unwrap();
        assert_eq!(bytes[3], 0);
        assert!(bytes[(20 * 40 + 20) * 4 + 3] > 200);
    }
}
