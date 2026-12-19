//! The mouse wheel (or a trackpad) on a number field: each notch is one step up or down, the way
//! the phone app's wheels turn. Up raises the number.

use std::cell::Cell;

use gpui_kit::*;

/// A trackpad scrolls in pixels; this many make one step.
const PIXELS_PER_STEP: f32 = 24.0;

thread_local! {
    /// Trackpad pixels not yet worth a whole step.
    static LEFTOVER: Cell<f32> = const { Cell::new(0.0) };
}

/// The steps one scroll event is worth: one per wheel notch (whatever the system's lines per
/// notch), and a trackpad's small moves added up until they make a whole step.
pub fn steps(event: &ScrollEvent) -> i64 {
    match event.delta {
        ScrollDelta::Lines(lines) => {
            LEFTOVER.set(0.0);
            notches(lines.y)
        }
        ScrollDelta::Pixels(pixels) => {
            let total = LEFTOVER.get() + f32::from(pixels.y);
            let whole = (total / PIXELS_PER_STEP).trunc();
            LEFTOVER.set(total - whole * PIXELS_PER_STEP);
            whole as i64
        }
    }
}

/// One step for each notch a wheel event reports; the system may count three lines a notch.
fn notches(lines: f32) -> i64 {
    if lines == 0.0 {
        return 0;
    }
    let n = (lines.abs() / 3.0).round().max(1.0) as i64;
    if lines > 0.0 { n } else { -n }
}

/// `value` moved by `steps` of `step`, kept between `min` and `max`.
pub fn nudge(value: f64, steps: i64, step: f64, (min, max): (f64, f64)) -> f64 {
    (value + steps as f64 * step).clamp(min, max)
}

#[cfg(test)]
mod tests {
    // Named: a glob would bring in GPUI's own `test`.
    use super::{notches, nudge};

    #[test]
    fn a_notch_is_one_step_whatever_the_lines_setting() {
        assert_eq!(notches(3.0), 1);
        assert_eq!(notches(1.0), 1);
        assert_eq!(notches(-3.0), -1);
        assert_eq!(notches(6.0), 2);
        assert_eq!(notches(0.0), 0);
    }

    #[test]
    fn numbers_stay_in_their_range() {
        assert_eq!(nudge(100.0, 1, 50.0, (0.0, 999_999.0)), 150.0);
        assert_eq!(nudge(20.0, -1, 50.0, (0.0, 999_999.0)), 0.0);
        assert_eq!(nudge(16.0, 3, 1.0, (1.0, 16.0)), 16.0);
    }
}
