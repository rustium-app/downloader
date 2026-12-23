//! Glim, the face of Just ask: the orb's thirty lines of light with two block
//! eyes. The shapes and numbers follow the brand drawings
//! (rustium-brand/rustio: gen_orb.py for the lines, gen_rustio.py for the
//! eyes). Each mood is a set of numbers and the face eases from one set to the
//! next, so every change is slow and even: no bounce, flash or rings.
//!
//! - Idle: the lines turn slowly, each at its own pace. It blinks.
//! - Listening: the lines gather into one level band that moves with the voice;
//!   the eyes open taller.
//! - Thinking: the lines fall into an even pattern and turn together; the eyes
//!   narrow and glance aside.
//! - Done: the lines come to rest as a calm globe, green passes through once,
//!   and the eyes close, pleased.

use std::f32::consts::PI;

use super::face::Mood;

/// Lines in the sphere.
pub const LINES: usize = 30;

/// One line: an ellipse with half axes `rx` and `ry` (shares of the radius),
/// turned by `turn` (radians) and moved down by `lift` (share of the radius).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Line {
    pub rx: f32,
    pub ry: f32,
    pub turn: f32,
    pub lift: f32,
}

/// Where line `i` wants to be in this mood at time `t` (seconds of motion),
/// with the voice at `level` (0 to 1).
pub fn line(mood: Mood, i: usize, t: f32, level: f32) -> Line {
    let fi = i as f32;
    let n = LINES as f32;
    let tilt = fi / n * PI;
    match mood {
        Mood::Listening => {
            // One level band, thicker while the voice is loud.
            let band = 0.035 + 0.3 * tilt.cos().abs().powf(1.6);
            Line {
                rx: 0.94 + 0.06 * (fi * 2.3).sin(),
                ry: band * (0.55 + 0.9 * level.clamp(0.0, 1.0)),
                turn: (7.0 * (fi * 1.7).sin() + 2.0 * (t * 0.9 + fi).sin()).to_radians(),
                lift: 0.0,
            }
        }
        // An even pattern, all turning together.
        Mood::Thinking => Line { rx: 1.0, ry: 0.44, turn: fi * PI / n + t * 0.35, lift: 0.0 },
        Mood::Done => {
            // A calm globe: level lines, one above the other.
            let y = (fi - (n - 1.0) / 2.0) / (n / 2.0) * 0.93;
            let rx = (1.0 - y * y).max(0.01).sqrt();
            Line { rx, ry: rx * 0.15, turn: 0.0, lift: y }
        }
        Mood::Idle | Mood::Unsure => {
            // Each line at its own pace, between three quarters and one and a quarter.
            let pace = 0.75 + 0.5 * (fi * 0.618_034).fract();
            Line { rx: 1.0, ry: (tilt + t * 0.2 * pace).cos(), turn: 0.5 * (fi * 1.7 + t * 0.26).sin(), lift: 0.0 }
        }
    }
}

/// From one turn towards another by the short way round: a line looks the
/// same after half a turn.
pub fn turn_toward(from: f32, to: f32, ease: f32) -> f32 {
    let d = (to - from + PI / 2.0).rem_euclid(PI) - PI / 2.0;
    from + d * ease
}

/// A line eased part of the way (`ease`, 0 to 1) towards another.
pub fn line_toward(from: Line, to: Line, ease: f32) -> Line {
    let toward = |a: f32, b: f32| a + (b - a) * ease;
    Line {
        rx: toward(from.rx, to.rx),
        ry: toward(from.ry, to.ry),
        turn: turn_toward(from.turn, to.turn, ease),
        lift: toward(from.lift, to.lift),
    }
}

/// The points of a line around a centre, radius `r`.
pub fn points(l: Line, center: (f32, f32), r: f32, steps: usize) -> Vec<(f32, f32)> {
    let (c, s) = (l.turn.cos(), l.turn.sin());
    (0..=steps)
        .map(|k| {
            let a = k as f32 / steps as f32 * std::f32::consts::TAU;
            let (x, y) = (a.cos() * l.rx, a.sin() * l.ry);
            (center.0 + (x * c - y * s) * r, center.1 + (x * s + y * c + l.lift) * r)
        })
        .collect()
}

/// How the eyes look: their height (1 at rest), where they glance (shares of
/// the radius), how far they have closed into the pleased chevrons (0 to 1)
/// and how far a blink has closed them (0 to 1).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Eyes {
    pub height: f32,
    pub look: (f32, f32),
    pub happy: f32,
    pub blink: f32,
}

impl Eyes {
    pub const OPEN: Eyes = Eyes { height: 1.0, look: (0.0, 0.0), happy: 0.0, blink: 0.0 };

    /// Eased part of the way towards another look; the blink is not eased.
    pub fn toward(self, to: Eyes, ease: f32) -> Eyes {
        let toward = |a: f32, b: f32| a + (b - a) * ease;
        Eyes {
            height: toward(self.height, to.height),
            look: (toward(self.look.0, to.look.0), toward(self.look.1, to.look.1)),
            happy: toward(self.happy, to.happy),
            blink: to.blink,
        }
    }
}

/// The eyes each mood wants. `clock`: seconds since the face first showed,
/// for the blink.
pub fn eyes(mood: Mood, clock: f32) -> Eyes {
    match mood {
        Mood::Idle => Eyes { blink: blink(clock), ..Eyes::OPEN },
        Mood::Listening => Eyes { height: 1.32, ..Eyes::OPEN },
        Mood::Thinking => Eyes { height: 0.86, look: (0.076, 0.0), ..Eyes::OPEN },
        Mood::Done => Eyes { happy: 1.0, ..Eyes::OPEN },
        // A little lower and narrower, while the warm tint shows.
        Mood::Unsure => Eyes { height: 0.8, look: (0.0, 0.03), ..Eyes::OPEN },
    }
}

/// Seconds between blinks, and how long one lasts.
const BLINK_EVERY: f32 = 4.7;
const BLINK_TAKES: f32 = 0.16;

/// How far a blink has closed the eyes at `clock` seconds: closing and opening
/// again in a sixth of a second, every few seconds.
pub fn blink(clock: f32) -> f32 {
    let c = (clock + 1.3).rem_euclid(BLINK_EVERY);
    if c < BLINK_TAKES { 1.0 - (c / (BLINK_TAKES / 2.0) - 1.0).abs() } else { 0.0 }
}

/// The eyes' place and size, in shares of the radius (from the drawing:
/// radius 66, eyes 10.5 by 20 at 14.5 to each side, 3 below the middle).
pub const EYE_APART: f32 = 0.22;
pub const EYE_DOWN: f32 = 0.045;
pub const EYE_WIDE: f32 = 0.159;
pub const EYE_TALL: f32 = 0.303;

/// The rounded boxes of the two open eyes: (left, top, width, height,
/// corner) in shares of the radius, from the middle of the sphere.
pub fn eye_boxes(e: Eyes) -> [(f32, f32, f32, f32, f32); 2] {
    let h = EYE_TALL * e.height * (1.0 - 0.9 * e.blink);
    let corner = (EYE_WIDE * 0.3).min(h / 2.0);
    [-EYE_APART, EYE_APART].map(|x| (x - EYE_WIDE / 2.0 + e.look.0, EYE_DOWN - h / 2.0 + e.look.1, EYE_WIDE, h, corner))
}

/// The pleased eyes: each a little chevron of three cells. (left, top, side)
/// in shares of the radius.
pub fn chevron_cells() -> [(f32, f32, f32); 6] {
    let s = EYE_WIDE * 0.56;
    let mut out = [(0.0, 0.0, s); 6];
    for (k, x) in [-EYE_APART, EYE_APART].into_iter().enumerate() {
        for (j, (dx, dy)) in [(-1.5, 0.35), (-0.5, -0.65), (0.5, 0.35)].into_iter().enumerate() {
            out[k * 3 + j] = (x + dx * s, EYE_DOWN + dy * s, s);
        }
    }
    out
}

/// How green line `i` is while a done answer is `held` seconds old: one soft
/// band of green passing down through the globe in about a second, then gone.
pub fn green(i: usize, held: f32) -> f32 {
    let y = (i as f32 - (LINES as f32 - 1.0) / 2.0) / (LINES as f32 / 2.0);
    let pass = -1.4 + 2.8 * held;
    let strength = if i.is_multiple_of(3) { 0.85 } else { 0.35 };
    strength * (-((y - pass) / 0.3).powi(2)).exp()
}

#[cfg(test)]
mod tests {
    use super::{LINES, Line, blink, chevron_cells, eye_boxes, eyes, green, line, line_toward, points, turn_toward};
    use crate::ask::face::Mood;
    use std::f32::consts::PI;

    const MOODS: [Mood; 5] = [Mood::Idle, Mood::Listening, Mood::Thinking, Mood::Done, Mood::Unsure];

    #[test]
    fn every_line_stays_inside_the_rim() {
        // The rim is drawn a twentieth outside the sphere; the done globe's
        // lines touch the sphere and bulge past it by at most a hundredth.
        for mood in MOODS {
            for t in [0.0, 1.7, 9.3, 60.0] {
                for level in [0.0, 1.0] {
                    for i in 0..LINES {
                        for (x, y) in points(line(mood, i, t, level), (0.0, 0.0), 1.0, 44) {
                            assert!(x.hypot(y) <= 1.011, "{mood:?} line {i} at {t}: {}", x.hypot(y));
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn listening_band_moves_with_the_voice() {
        let thick = |level| (0..LINES).map(|i| line(Mood::Listening, i, 0.0, level).ry).fold(0.0, f32::max);
        assert!(thick(1.0) > thick(0.0) * 2.0);
        // Still a band: never as tall as the sphere.
        assert!(thick(1.0) < 0.5);
    }

    #[test]
    fn thinking_lines_are_even_and_turn_together() {
        let at = |t| (0..LINES).map(|i| line(Mood::Thinking, i, t, 0.0).turn).collect::<Vec<_>>();
        let (a, b) = (at(0.0), at(2.0));
        for i in 1..LINES {
            assert!((a[i] - a[i - 1] - PI / LINES as f32).abs() < 1e-5);
            assert!((b[i] - a[i] - (b[0] - a[0])).abs() < 1e-5);
        }
    }

    #[test]
    fn done_is_a_calm_level_globe() {
        let lines: Vec<Line> = (0..LINES).map(|i| line(Mood::Done, i, 3.0, 0.0)).collect();
        assert!(lines.iter().all(|l| l.turn == 0.0));
        assert!(lines.windows(2).all(|w| w[1].lift > w[0].lift));
        // The same globe at any time: it has come to rest.
        assert_eq!(lines[7], line(Mood::Done, 7, 40.0, 0.0));
        // Green passes through once and is gone.
        assert!(green(0, 0.1) > 0.5);
        assert!((0..LINES).all(|i| green(i, 2.5) < 0.01));
    }

    #[test]
    fn turns_ease_the_short_way_round() {
        let from = 0.1;
        let to = PI - 0.1;
        assert!(turn_toward(from, to, 0.5) < from);
        let half = line_toward(line(Mood::Idle, 3, 0.0, 0.0), line(Mood::Done, 3, 0.0, 0.0), 0.5);
        assert!(half.rx <= 1.0 && half.lift < 0.0);
    }

    #[test]
    fn eyes_open_taller_narrow_close_and_blink() {
        let tall = |mood| eye_boxes(eyes(mood, 3.0))[0].3;
        assert!(tall(Mood::Listening) > tall(Mood::Idle));
        assert!(tall(Mood::Thinking) < tall(Mood::Idle));
        assert_eq!(eyes(Mood::Done, 3.0).happy, 1.0);
        // A blink closes and opens again quickly, now and then.
        let closed = (0..4700).map(|ms| blink(ms as f32 / 1000.0)).fold(0.0, f32::max);
        assert!(closed > 0.95);
        let shut_ms = (0..4700).filter(|ms| blink(*ms as f32 / 1000.0) > 0.0).count();
        assert!(shut_ms < 200, "{shut_ms}");
        // The pleased eyes sit where the open ones were.
        let cells = chevron_cells();
        assert!(cells[..3].iter().all(|c| c.0 < 0.0) && cells[3..].iter().all(|c| c.0 > 0.0));
    }
}
