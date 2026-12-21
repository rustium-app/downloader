//! The face of Just ask: the website's "Stream" orb, a ball wound from thirty
//! thin rings of neon light (rustium-site static/js/panels.js, P.orb), drawn
//! with GPUI paths. Its moods are slow changes to the same drawing: idle
//! turns gently, listening breathes with the voice, thinking turns faster
//! with a light running round it, done brightens once and settles. It is lit
//! from inside: a soft light at its heart, a neon glow round it and a lit rim,
//! brightest at the top left, its colour drifting slowly.

use std::cell::Cell;
use std::f32::consts::{PI, TAU};
use std::rc::Rc;
use std::time::Instant;

use gpui_kit::*;

use crate::palette;
use crate::plot::{at, draw, in_view, pen};

/// Rings in the ball, as on the website.
const RINGS: usize = 30;
/// Points around each ring.
const STEPS: usize = 44;
/// Where the light comes from: the top left.
const LIGHT: f32 = -0.75 * PI;

/// What the face is doing.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Mood {
    #[default]
    Idle,
    Listening,
    Thinking,
    Done,
    /// Something went wrong: a short warm tint, then idle.
    Unsure,
}

/// How the face looks in one frame; eases from mood to mood.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Look {
    /// The clock the rings turn by, in seconds of idle motion.
    pub t: f32,
    /// Brightness, 1 at rest.
    pub glow: f32,
    /// How far the rings swell from round, 1 at rest.
    pub swell: f32,
    /// The size of the ball, 1 at rest.
    pub size: f32,
    /// A light running round the rings (thinking), 0 to 1.
    pub sweep: f32,
    /// Warm tint for an unsure answer, 0 to 1.
    pub warm: f32,
}

impl Look {
    /// The frame an orb starts from.
    pub fn still() -> Look {
        Look { t: 4.2, glow: 1.0, swell: 1.0, size: 1.0, sweep: 0.0, warm: 0.0 }
    }
}

/// The answer's mood: done or unsure for a moment after a command, then idle.
pub struct Answer {
    mood: Mood,
    since: Instant,
    /// Counts answers, so a second "done" brightens again.
    stamp: u32,
}

impl Default for Answer {
    fn default() -> Self {
        Answer { mood: Mood::Idle, since: Instant::now(), stamp: 0 }
    }
}

impl Answer {
    pub fn set(&mut self, mood: Mood) {
        self.mood = mood;
        self.since = Instant::now();
        self.stamp = self.stamp.wrapping_add(1);
    }

    /// Holds a mood for screenshots, starting it over every few seconds so a
    /// done brightening comes back.
    pub fn hold(&mut self, mood: Mood) {
        if mood != self.mood || self.since.elapsed().as_secs_f32() > 2.5 {
            self.set(mood);
        }
    }

    /// The mood now, and which answer it is: done and unsure last a moment,
    /// then it is idle again.
    pub fn now(&mut self) -> (Mood, u32) {
        if matches!(self.mood, Mood::Done | Mood::Unsure) && self.since.elapsed().as_secs_f32() > 1.6 {
            self.mood = Mood::Idle;
        }
        (self.mood, self.stamp)
    }
}

/// What the orb is told each time the bar draws: the mood, the voice's
/// loudness (0 to 1), which answer it shows, and whether to draw the dark round.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Cue {
    pub mood: Mood,
    pub level: f32,
    pub stamp: u32,
    pub well: bool,
}

impl Default for Cue {
    fn default() -> Self {
        Cue { mood: Mood::Idle, level: 0.0, stamp: 0, well: false }
    }
}

/// The orb's clock and its eased look.
pub struct Face {
    cue: Option<Cue>,
    since: Instant,
    last: Option<Instant>,
    look: Look,
    /// The longest step the clock takes between two frames, in seconds, so
    /// the orb never jumps after a pause.
    longest: f32,
}

impl Default for Face {
    fn default() -> Self {
        Face { cue: None, since: Instant::now(), last: None, look: Look::still(), longest: 0.1 }
    }
}

impl Face {
    /// The next frame's look for this cue.
    pub fn frame(&mut self, cue: Cue) -> Look {
        if self.cue.is_none_or(|c| c.mood != cue.mood || c.stamp != cue.stamp) {
            self.since = Instant::now();
        }
        self.cue = Some(cue);
        let now = Instant::now();
        let dt = self.last.map_or(0.0, |l| now.duration_since(l).as_secs_f32()).min(self.longest);
        self.last = Some(now);
        let held = self.since.elapsed().as_secs_f32();
        let level = cue.level.clamp(0.0, 1.0);
        // Where each mood wants the look to be.
        let (speed, glow, swell, size, sweep, warm) = match cue.mood {
            Mood::Idle => (0.6, 1.0, 1.0, 1.0, 0.0, 0.0),
            Mood::Listening => (0.7, 1.18 + 0.35 * level, 1.4 + 2.2 * level, 1.02 + 0.05 * level, 0.0, 0.0),
            Mood::Thinking => (1.5, 1.15, 1.2, 0.98, 1.0, 0.0),
            // One soft brightening that fades, the rings drawn in close.
            Mood::Done => (0.6, 1.0 + 0.55 * (-2.2 * held).exp(), 0.55, 1.0, 0.0, 0.0),
            Mood::Unsure => (0.6, 0.9, 0.8, 0.99, 0.0, (-1.5 * held).exp()),
        };
        // Ease towards it: quick enough to follow a voice, never a jump.
        let ease = 1.0 - (-dt * 7.0).exp();
        let toward = |from: f32, to: f32| from + (to - from) * ease;
        let l = self.look;
        self.look = Look {
            t: l.t + dt * speed,
            glow: toward(l.glow, glow),
            swell: toward(l.swell, swell),
            size: toward(l.size, size),
            sweep: toward(l.sweep, sweep),
            warm: toward(l.warm, warm),
        };
        self.look
    }
}

/// The orb as a view of its own, so its motion redraws only the orb and not
/// the whole window.
pub struct OrbView {
    face: Face,
    cue: Rc<Cell<Cue>>,
    /// Asks for every frame (the open bar), or none of its own (the title bar).
    frames: bool,
}

impl OrbView {
    /// An orb that draws every frame, for the open bar.
    pub fn new(cue: Rc<Cell<Cue>>) -> OrbView {
        OrbView { face: Face::default(), cue, frames: true }
    }

    /// The title bar's orb: it asks for no frames of its own and moves on
    /// with the time whenever the window draws. Asking for frames would draw
    /// the whole window again each time (a notified view's parents are drawn
    /// again too), several times the window's idle cost. The window already
    /// draws four times a second at rest, as it reads the download list, and
    /// the orb turns so slowly that a quarter second's step is under a pixel
    /// at this size, so it still turns steadily, at no cost.
    pub fn riding(cue: Rc<Cell<Cue>>) -> OrbView {
        OrbView { face: Face { longest: 0.5, ..Face::default() }, cue, frames: false }
    }
}

impl Render for OrbView {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let cue = self.cue.get();
        let look = self.face.frame(cue);
        div().size_full().child(orb(look, cue.well, self.frames))
    }
}

fn rgb_of(c: Hsla) -> [f32; 3] {
    let c = c.to_rgb();
    [c.r, c.g, c.b]
}

fn mix(a: [f32; 3], b: [f32; 3], m: f32) -> [f32; 3] {
    std::array::from_fn(|i| a[i] + (b[i] - a[i]) * m)
}

/// The website's cool ramp at `u` (0 to 1): mint, aqua, sky, blue, violet.
fn ramp(u: f32) -> [f32; 3] {
    let set = palette::download_ramp().map(rgb_of);
    let u = u.clamp(0.0, 0.9999) * (set.len() - 1) as f32;
    let i = u.floor() as usize;
    mix(set[i], set[i + 1], u - i as f32)
}

fn color(rgb: [f32; 3], alpha: f32) -> Hsla {
    Rgba { r: rgb[0], g: rgb[1], b: rgb[2], a: alpha.clamp(0.0, 1.0) }.into()
}

/// The points of ring `i` at this look, around a centre, radius `r`.
fn ring(i: usize, look: &Look, center: (f32, f32), r: f32) -> Vec<(f32, f32)> {
    let t = look.t;
    let fi = i as f32;
    let tilt = fi / RINGS as f32 * PI + t * 0.2;
    let lean = 0.5 * (fi * 1.7 + t * 0.26).sin();
    (0..=STEPS)
        .map(|k| {
            let a = k as f32 / STEPS as f32 * TAU;
            let rr = r * (1.0 + 0.035 * look.swell * (a * 3.0 + fi + t * 0.8).sin());
            let (x, y) = (a.cos() * rr, a.sin() * rr * tilt.cos());
            (center.0 + x * lean.cos() - y * lean.sin(), center.1 + x * lean.sin() + y * lean.cos())
        })
        .collect()
}

/// A smooth line through the points, as the website's L.path draws them:
/// each point only bends the line.
fn smooth(points: &[(f32, f32)], width: f32) -> PathBuilder {
    let mut path = pen(width);
    path.move_to(at(points[0].0, points[0].1));
    for i in 1..points.len() - 1 {
        let (p, q) = (points[i], points[i + 1]);
        path.curve_to(at((p.0 + q.0) / 2.0, (p.1 + q.1) / 2.0), at(p.0, p.1));
    }
    let last = points[points.len() - 1];
    path.line_to(at(last.0, last.1));
    path
}

/// Paints the orb filling `bounds` (a square fits best). `well`: draw the
/// dark round it sits in, so it reads the same on the light theme.
pub fn paint(bounds: Bounds<Pixels>, look: Look, well: bool, window: &mut Window) {
    if !in_view(bounds, window) {
        return;
    }
    let side = f32::from(bounds.size.width.min(bounds.size.height));
    let center = (f32::from(bounds.center().x), f32::from(bounds.center().y));
    let r = side * 0.4 * look.size;
    let disc = |radius: f32, dx: f32, dy: f32| {
        Bounds::centered_at(
            point(px(center.0 + dx), px(center.1 + dy)),
            size(px(radius * 2.0), px(radius * 2.0)),
        )
    };
    if well {
        window.paint_quad(fill(disc(side / 2.0, 0.0, 0.0), rgb(0x050507)).corner_radii(px(side / 2.0)));
    }
    // Soft light behind the ball: violet all round, pink low on the left.
    let haze = |c: Hsla, a: f32, radius: f32, dx: f32, dy: f32, window: &mut Window| {
        window.paint_drop_shadows(
            disc(radius * 0.5, dx, dy),
            Corners::all(px(radius * 0.5)),
            &[BoxShadow {
                color: c.opacity(a),
                offset: point(px(0.), px(0.)),
                blur_radius: px(radius * 0.9),
                spread_radius: px(0.),
                inset: false,
            }],
        );
    };
    let [_, aqua, _, _, violet] = palette::download_ramp();
    let pink = palette::spark_pink();
    let glow = look.glow.min(1.6);
    // Neon round the ball: violet all round, aqua where the light falls,
    // pink low on the other side.
    haze(violet, 0.55 * glow, r * 2.0, 0.0, 0.0, window);
    haze(aqua, 0.3 * glow, r * 1.15, -r * 0.4, -r * 0.4, window);
    haze(pink, 0.2 * glow, r * 1.0, r * 0.35, r * 0.45, window);
    // The light inside: a soft white-aqua heart the rings wind round.
    haze(aqua.blend(white().opacity(0.55)), 0.62 * glow, r * 0.8, -r * 0.08, -r * 0.1, window);

    let pink_rgb = rgb_of(pink);
    let amber_rgb = rgb_of(palette::spark_amber());
    let t = look.t;
    for i in 0..RINGS {
        let fi = i as f32;
        let points = ring(i, &look, center, r);
        let accent = i % 5 == 0;
        let mut rgb = if accent { pink_rgb } else { ramp((fi / RINGS as f32 + t * 0.02) % 1.0) };
        if look.warm > 0.01 {
            rgb = mix(rgb, amber_rgb, 0.6 * look.warm);
        }
        let pulse = (0.5 + 0.5 * (t * 0.7 + fi * 0.9).sin()).powi(3);
        // Thinking: a light running round, brightest on the rings it passes.
        let sweep = look.sweep * (0.5 + 0.5 * (t * 2.4 - fi * 0.42).sin()).powi(6);
        let alpha = ((0.2 + 0.36 * pulse) * look.glow + 0.45 * sweep).min(1.0);
        let core = mix(rgb, [1.0; 3], 0.12 + 0.4 * sweep);
        if accent {
            // The accent rings carry a faint halo, as on the website.
            draw(smooth(&points, 0.8 * 11.0 * 0.5), color(rgb, alpha * 0.055 * 1.4), window);
            draw(smooth(&points, 0.8 * 4.5), color(rgb, alpha * 0.14 * 1.4), window);
        }
        draw(smooth(&points, 0.8), color(core, alpha), window);
    }
    rim(center, r * 1.05, t, glow, window);
}

/// The lit edge, as if the light inside catches the rim: a thin violet line
/// all round; a brighter one where the light falls (top left), fading out to
/// each side, its colour drifting slowly between aqua and sky; and a faint
/// pink back-light opposite. Each is one unbroken line with a soft halo.
fn rim(center: (f32, f32), r: f32, t: f32, glow: f32, window: &mut Window) {
    let arc = |from: f32, to: f32| -> Vec<(f32, f32)> {
        let n = ((to - from) / TAU * 64.0).ceil().max(4.0) as usize;
        (0..=n)
            .map(|k| {
                let a = from + (to - from) * k as f32 / n as f32;
                (center.0 + a.cos() * r, center.1 + a.sin() * r)
            })
            .collect()
    };
    let (thin, halo) = ((r * 0.08).clamp(0.6, 1.2), (r * 0.28).clamp(1.6, 4.0));
    let violet = rgb_of(palette::download_ramp()[4]);
    let ring = arc(0.0, TAU);
    draw(smooth(&ring, halo), color(violet, 0.12 * glow), window);
    draw(smooth(&ring, thin), color(violet, 0.5 * glow), window);
    // Three arcs, each narrower and brighter, fade the light out to the sides.
    let lit = mix(ramp(0.15 + 0.35 * (0.5 - 0.5 * (t * 0.04).cos())), [1.0; 3], 0.35);
    for (span, a) in [(1.3, 0.22), (0.85, 0.28), (0.45, 0.34)] {
        let piece = arc(LIGHT - span, LIGHT + span);
        draw(smooth(&piece, halo), color(lit, a * 0.4 * glow), window);
        draw(smooth(&piece, thin), color(lit, a * glow), window);
    }
    let back = arc(LIGHT + PI - 0.6, LIGHT + PI + 0.6);
    draw(smooth(&back, thin), color(rgb_of(palette::spark_pink()), 0.3 * glow), window);
}

/// The orb as an element filling its box.
pub fn orb(look: Look, well: bool, animate: bool) -> impl IntoElement {
    canvas(
        |_, _, _| (),
        move |bounds, _, window, _| {
            paint(bounds, look, well, window);
            if animate {
                window.request_animation_frame();
            }
        },
    )
    .size_full()
}

#[cfg(test)]
mod tests {
    use super::{Answer, Cue, Face, Look, Mood, ring};

    #[test]
    fn rings_stay_round_the_middle() {
        let look = Look::still();
        for i in 0..30 {
            for (x, y) in ring(i, &look, (50.0, 50.0), 40.0) {
                let d = (x - 50.0).hypot(y - 50.0);
                assert!(d <= 40.0 * 1.04, "{i}: {d}");
            }
        }
    }

    #[test]
    fn moods_ease_without_jumps() {
        let mut face = Face::default();
        let a = face.frame(Cue::default());
        std::thread::sleep(std::time::Duration::from_millis(20));
        let b = face.frame(Cue { mood: Mood::Listening, level: 1.0, ..Cue::default() });
        // It moved towards listening, but only part of the way.
        assert!(b.glow > a.glow && b.glow < 1.5);
        assert!(b.t >= a.t);
        let mut answer = Answer::default();
        answer.set(Mood::Done);
        assert_eq!(answer.now().0, Mood::Done);
    }
}
