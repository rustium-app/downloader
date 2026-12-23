//! The face of Just ask: Glim, the website's "Stream" orb (thirty thin lines
//! of neon light, rustium-site static/js/panels.js, P.orb) with two block
//! eyes, drawn with GPUI paths. The shapes of its moods are in `glim`; this
//! file eases between them and paints. It is lit from inside: a neon glow
//! round it and a lit rim, brightest at the top left, its colour drifting
//! slowly, and a dark veil behind the eyes so they always read.

use std::cell::Cell;
use std::f32::consts::{PI, TAU};
use std::rc::Rc;
use std::time::Instant;

use gpui_kit::*;

use super::glim::{self, Eyes, LINES, Line};
use crate::palette;
use crate::plot::{at, draw, in_view, pen};

/// Points around each line.
const STEPS: usize = 44;
/// Where the light comes from: the top left.
const LIGHT: f32 = -0.75 * PI;
/// Below this size (in pixels) the face is drawn as its small icon: a ring,
/// two crossed lines and the eyes (the thirty lines would only blur).
const ICON_BELOW: f32 = 32.0;
/// The eyes' white.
const EYE: u32 = 0xF5F5F7;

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
    /// The clock the lines move by, in seconds of idle motion.
    pub t: f32,
    /// Brightness, 1 at rest.
    pub glow: f32,
    /// The size of the sphere, 1 at rest.
    pub size: f32,
    /// A light running round the lines (thinking), 0 to 1.
    pub sweep: f32,
    /// Warm tint for an unsure answer, 0 to 1.
    pub warm: f32,
    pub lines: [Line; LINES],
    pub eyes: Eyes,
    /// Seconds since a done answer began, for the green that passes through once.
    pub done: f32,
}

impl Look {
    /// The frame a face starts from.
    pub fn still() -> Look {
        let t = 4.2;
        Look {
            t,
            glow: 1.0,
            size: 1.0,
            sweep: 0.0,
            warm: 0.0,
            lines: std::array::from_fn(|i| glim::line(Mood::Idle, i, t, 0.0)),
            eyes: Eyes::OPEN,
            done: f32::MAX,
        }
    }
}

/// The answer's mood: done or unsure for a moment after a command, then idle.
pub struct Answer {
    mood: Mood,
    since: Instant,
    /// Counts answers, so a second "done" shows again.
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
    /// done answer shows again.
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

/// What the face is told each time the bar draws: the mood, the voice's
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

/// The face's clocks and its eased look.
pub struct Face {
    cue: Option<Cue>,
    since: Instant,
    born: Instant,
    last: Option<Instant>,
    look: Look,
    /// The longest step the clock takes between two frames, in seconds, so
    /// the face never jumps after a pause.
    longest: f32,
}

impl Default for Face {
    fn default() -> Self {
        let now = Instant::now();
        Face { cue: None, since: now, born: now, last: None, look: Look::still(), longest: 0.1 }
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
        let (speed, glow, size, sweep, warm) = match cue.mood {
            Mood::Idle => (0.6, 1.0, 1.0, 0.0, 0.0),
            Mood::Listening => (0.7, 1.15 + 0.3 * level, 1.02 + 0.03 * level, 0.0, 0.0),
            Mood::Thinking => (1.0, 1.12, 0.99, 1.0, 0.0),
            // One soft brightening that fades.
            Mood::Done => (0.6, 1.0 + 0.4 * (-2.2 * held).exp(), 1.0, 0.0, 0.0),
            Mood::Unsure => (0.6, 0.9, 0.99, 0.0, (-1.5 * held).exp()),
        };
        // Ease towards it: quick enough to follow a voice, never a jump. The
        // lines change shape a little more slowly than the light.
        let ease = 1.0 - (-dt * 7.0).exp();
        let shape = 1.0 - (-dt * 5.0).exp();
        let toward = |from: f32, to: f32| from + (to - from) * ease;
        let l = self.look;
        let t = l.t + dt * speed;
        let clock = self.born.elapsed().as_secs_f32();
        self.look = Look {
            t,
            glow: toward(l.glow, glow),
            size: toward(l.size, size),
            sweep: toward(l.sweep, sweep),
            warm: toward(l.warm, warm),
            lines: std::array::from_fn(|i| glim::line_toward(l.lines[i], glim::line(cue.mood, i, t, level), shape)),
            eyes: l.eyes.toward(glim::eyes(cue.mood, clock), ease),
            done: if cue.mood == Mood::Done { held } else { f32::MAX },
        };
        self.look
    }
}

/// The face as a view of its own, so its motion redraws only the face and not
/// the whole window.
pub struct OrbView {
    face: Face,
    cue: Rc<Cell<Cue>>,
    /// Asks for every frame (the open bar), or none of its own (the title bar).
    frames: bool,
}

impl OrbView {
    /// A face that draws every frame, for the open bar.
    pub fn new(cue: Rc<Cell<Cue>>) -> OrbView {
        OrbView { face: Face::default(), cue, frames: true }
    }

    /// The title bar's face: it asks for no frames of its own and moves on
    /// with the time whenever the window draws. Asking for frames would draw
    /// the whole window again each time (a notified view's parents are drawn
    /// again too), several times the window's idle cost. The window already
    /// draws four times a second at rest, as it reads the download list, and
    /// the face turns so slowly that a quarter second's step is under a pixel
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

fn disc(center: (f32, f32), radius: f32) -> Bounds<Pixels> {
    Bounds::centered_at(point(px(center.0), px(center.1)), size(px(radius * 2.0), px(radius * 2.0)))
}

/// A rounded box at whole screen pixels, so small eyes stay crisp.
fn crisp_box(x: f32, y: f32, w: f32, h: f32, corner: f32, fill_color: Hsla, window: &mut Window) {
    let sf = window.scale_factor();
    let snap = |v: f32| (v * sf).round() / sf;
    let (x0, y0) = (snap(x), snap(y));
    let (w, h) = (snap(x + w) - x0, (snap(y + h) - y0).max(1.0 / sf));
    let bounds = Bounds { origin: point(px(x0), px(y0)), size: size(px(w.max(1.0 / sf)), px(h)) };
    window.paint_quad(fill(bounds, fill_color).corner_radii(px(corner.min(h / 2.0))));
}

/// The eyes: two white blocks, or as they close, the pleased chevrons.
fn paint_eyes(e: Eyes, center: (f32, f32), r: f32, window: &mut Window) {
    let white: Hsla = rgb(EYE).into();
    let open = 1.0 - e.happy;
    if open > 0.01 {
        for (x, y, w, h, corner) in glim::eye_boxes(e) {
            crisp_box(center.0 + x * r, center.1 + y * r, w * r, h * r, corner * r, white.opacity(open), window);
        }
    }
    if e.happy > 0.01 {
        for (x, y, s) in glim::chevron_cells() {
            crisp_box(center.0 + x * r, center.1 + y * r, s * r, s * r, s * r * 0.18, white.opacity(e.happy), window);
        }
    }
}

/// Paints the face filling `bounds` (a square fits best). `well`: draw the
/// dark round it sits in, so it reads the same on the light theme.
pub fn paint(bounds: Bounds<Pixels>, look: Look, well: bool, window: &mut Window) {
    if !in_view(bounds, window) {
        return;
    }
    let side = f32::from(bounds.size.width.min(bounds.size.height));
    let center = (f32::from(bounds.center().x), f32::from(bounds.center().y));
    if well {
        window.paint_quad(fill(disc(center, side / 2.0), rgb(0x050507)).corner_radii(px(side / 2.0)));
    }
    if side < ICON_BELOW {
        paint_icon(center, side, look, window);
        return;
    }
    let r = side * 0.4 * look.size;
    // Soft light behind the sphere: violet all round, aqua where the light
    // falls, pink low on the other side.
    let haze = |c: Hsla, a: f32, radius: f32, dx: f32, dy: f32, window: &mut Window| {
        window.paint_drop_shadows(
            disc((center.0 + dx, center.1 + dy), radius * 0.5),
            Corners::all(px(radius * 0.5)),
            &[BoxShadow { color: c.opacity(a), offset: point(px(0.), px(0.)), blur_radius: px(radius * 0.9), spread_radius: px(0.), inset: false }],
        );
    };
    let [mint, aqua, _, _, violet] = palette::download_ramp();
    let pink = palette::spark_pink();
    let glow = look.glow.min(1.6);
    haze(violet, 0.55 * glow, r * 2.0, 0.0, 0.0, window);
    haze(aqua, 0.3 * glow, r * 1.15, -r * 0.4, -r * 0.4, window);
    haze(pink, 0.2 * glow, r * 1.0, r * 0.35, r * 0.45, window);

    let (pink_rgb, mint_rgb, amber_rgb) = (rgb_of(pink), rgb_of(mint), rgb_of(palette::spark_amber()));
    let t = look.t;
    for (i, line) in look.lines.iter().enumerate() {
        let fi = i as f32;
        let points = glim::points(*line, center, r, STEPS);
        let accent = i % 5 == 0;
        let mut rgb = if accent { pink_rgb } else { ramp((fi / LINES as f32 + t * 0.02) % 1.0) };
        if look.done < 3.0 {
            rgb = mix(rgb, mint_rgb, glim::green(i, look.done));
        }
        if look.warm > 0.01 {
            rgb = mix(rgb, amber_rgb, 0.6 * look.warm);
        }
        let pulse = (0.5 + 0.5 * (t * 0.7 + fi * 0.9).sin()).powi(3);
        // Thinking: a light running round, brightest on the lines it passes.
        let sweep = look.sweep * (0.5 + 0.5 * (t * 2.4 - fi * 0.42).sin()).powi(6);
        let alpha = ((0.2 + 0.36 * pulse) * look.glow + 0.45 * sweep).min(1.0);
        let core = mix(rgb, [1.0; 3], 0.12 + 0.4 * sweep);
        if accent {
            // The accent lines carry a faint halo, as on the website.
            draw(smooth(&points, 4.4), color(rgb, alpha * 0.077), window);
            draw(smooth(&points, 3.6), color(rgb, alpha * 0.2), window);
        }
        draw(smooth(&points, 0.8), color(core, alpha), window);
    }
    rim(center, r * 1.05, t, glow, window);
    // A dark veil behind the eyes, soft at its edge, so they read over any line.
    let veil = (center.0, center.1 + r * 0.03);
    window.paint_drop_shadows(
        disc(veil, r * 0.42),
        Corners::all(px(r * 0.42)),
        &[BoxShadow { color: black().opacity(0.82), offset: point(px(0.), px(0.)), blur_radius: px(r * 0.3), spread_radius: px(0.), inset: false }],
    );
    paint_eyes(look.eyes, center, r, window);
}

/// The face at title bar size (24 grid, from the brand icon): the lit rim, two
/// crossed lines turning slowly, a dark middle and the two eyes.
fn paint_icon(center: (f32, f32), side: f32, look: Look, window: &mut Window) {
    let s = side / 24.0;
    let r = 9.25 * s;
    let [_, aqua, _, _, violet] = palette::download_ramp();
    let turn = 0.56 + look.t * 0.05;
    for (k, c) in [(1.0, aqua), (-1.0, violet)] {
        let line = Line { rx: 1.0, ry: 3.6 / 9.25, turn: k * turn, lift: 0.0 };
        draw(smooth(&glim::points(line, center, r, STEPS), s), c.opacity(0.8), window);
    }
    // The ring, 1.5 wide, coloured along the diagonal as the brand icon is:
    // aqua at the top left, violet, then pink at the bottom right.
    let (aqua, violet, pink) = (rgb_of(aqua), rgb_of(violet), rgb_of(palette::spark_pink()));
    const PIECES: usize = 16;
    for k in 0..PIECES {
        let (a0, a1) = (k as f32 / PIECES as f32 * TAU, (k + 1) as f32 / PIECES as f32 * TAU);
        let mid = (a0 + a1) / 2.0;
        let u = 0.5 + 0.23 * (mid.cos() + mid.sin());
        let c = if u < 0.55 { mix(aqua, violet, u / 0.55) } else { mix(violet, pink, (u - 0.55) / 0.45) };
        let arc: Vec<(f32, f32)> =
            (0..=4).map(|j| a0 + (a1 - a0) * j as f32 / 4.0).map(|a| (center.0 + a.cos() * r, center.1 + a.sin() * r)).collect();
        draw(smooth(&arc, 1.5 * s), color(c, 0.95), window);
    }
    let middle = (center.0, center.1 + 0.4 * s);
    window.paint_quad(fill(disc(middle, 5.6 * s), black()).corner_radii(px(5.6 * s)));
    // The brand icon's eyes: 2.2 by 4.8, 2.3 either side of the middle.
    let e = look.eyes;
    let h = 4.8 * s * e.height * (1.0 - 0.9 * e.blink);
    let white: Hsla = rgb(EYE).into();
    for x in [-2.3, 2.3] {
        crisp_box(center.0 + (x - 1.1) * s, middle.1 - h / 2.0, 2.2 * s, h, 0.7 * s, white, window);
    }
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

/// The face as an element filling its box.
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
    use super::{Answer, Cue, Face, Mood};

    #[test]
    fn moods_ease_without_jumps() {
        let mut face = Face::default();
        let a = face.frame(Cue::default());
        std::thread::sleep(std::time::Duration::from_millis(20));
        let b = face.frame(Cue { mood: Mood::Listening, level: 1.0, ..Cue::default() });
        // It moved towards listening, but only part of the way.
        assert!(b.glow > a.glow && b.glow < 1.4);
        assert!(b.eyes.height > a.eyes.height && b.eyes.height < 1.32);
        assert!(b.t >= a.t);
        let mut answer = Answer::default();
        answer.set(Mood::Done);
        assert_eq!(answer.now().0, Mood::Done);
    }

    #[test]
    fn done_closes_the_eyes_then_they_open_again() {
        let mut face = Face { longest: 0.5, ..Face::default() };
        let mut look = face.frame(Cue::default());
        for _ in 0..12 {
            std::thread::sleep(std::time::Duration::from_millis(15));
            look = face.frame(Cue { mood: Mood::Done, stamp: 1, ..Cue::default() });
        }
        assert!(look.eyes.happy > 0.5, "{}", look.eyes.happy);
        for _ in 0..12 {
            std::thread::sleep(std::time::Duration::from_millis(15));
            look = face.frame(Cue { stamp: 1, ..Cue::default() });
        }
        assert!(look.eyes.happy < 0.5, "{}", look.eyes.happy);
    }
}
