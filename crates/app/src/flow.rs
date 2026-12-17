//! A quiet "data flowing" band for a download that is receiving data: rows of
//! characters drift left to right, in packets that move faster as the speed
//! goes up, coloured along the download ramp from mint to violet. Drawn
//! natively with a few text runs per frame.

use std::cell::Cell;
use std::time::Instant;

use gpui_kit::component::ActiveTheme as _;
use gpui_kit::*;

/// Characters from faint to dense.
const RAMP: &[u8] = b" .:-=+*#";
const COLS: usize = 220;
const ROWS: usize = 3;
/// Characters per packet.
const PACKET: f64 = 7.0;

thread_local! {
    /// Distance travelled so far, kept between frames so a speed change only
    /// changes the pace and never makes the stream jump.
    static PHASE: Cell<(Option<Instant>, f64)> = const { Cell::new((None, 0.0)) };
}

/// Columns per second for a download speed: about 6 at a trickle, up to 40
/// at 100 MB/s and beyond.
fn pace(bps: u64) -> f64 {
    let mb = bps as f64 / 1_000_000.0;
    (6.0 + 17.0 * (1.0 + mb).log10()).min(40.0)
}

/// Advances the shared phase by the time since the last frame.
fn advance(bps: u64) -> f64 {
    PHASE.with(|p| {
        let (last, phase) = p.get();
        let now = Instant::now();
        // A long gap (the band was hidden) restarts the clock instead of leaping ahead.
        let dt = last.map(|l| now.duration_since(l).as_secs_f64()).filter(|dt| *dt < 0.5).unwrap_or(0.0);
        let phase = phase + dt * pace(bps);
        p.set((Some(now), phase));
        phase
    })
}

/// A cheap, stable pseudo-random value in 0..1 for a grid position.
fn noise(a: i64, b: i64) -> f64 {
    let mut x = (a as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ (b as u64).wrapping_mul(0xC2B2_AE3D_27D4_EB4F);
    x ^= x >> 31;
    x = x.wrapping_mul(0xBF58_476D_1CE4_E5B9);
    x ^= x >> 29;
    (x >> 11) as f64 / (1u64 << 53) as f64
}

/// Brightness 0..1 of one character cell at the given phase.
fn brightness(row: usize, col: usize, phase: f64) -> f64 {
    // Each row runs at a slightly different pace so the rows don't march in step.
    let u = col as f64 - phase * (1.0 + 0.18 * row as f64);
    let packet = (u / PACKET).floor() as i64;
    if noise(packet, row as i64) < 0.42 {
        // Gaps between packets keep a faint dust of dots.
        return if noise(col as i64 + packet, 7 + row as i64) > 0.9 { 0.12 } else { 0.0 };
    }
    // Brightest at the packet's leading (right) edge, fading towards its tail.
    let within = (u / PACKET) - packet as f64;
    0.18 + 0.82 * within.powf(1.6)
}

/// Fades the band in and out at both ends.
fn edge_fade(col: usize) -> f64 {
    let x = col as f64 / (COLS - 1) as f64;
    let ramp = |v: f64| (v / 0.12).clamp(0.0, 1.0);
    ramp(x) * ramp(1.0 - x)
}

pub fn band(bps: u64, dark: bool, window: &mut Window, cx: &App) -> impl IntoElement {
    let phase = advance(bps);
    window.request_animation_frame();
    let font = cx.theme().mono_font_family.clone();
    div()
        .w_full()
        .h(px(40.))
        .overflow_hidden()
        .font_family(font)
        .text_size(px(10.))
        .line_height(px(13.))
        .whitespace_nowrap()
        .children((0..ROWS).map(|row| {
            let mut text = String::with_capacity(COLS);
            let mut highlights = Vec::with_capacity(COLS);
            for col in 0..COLS {
                // Each column takes the ramp's colour for its place; deeper on white.
                let along = crate::premium::ramp_at(col as f32 / (COLS - 1) as f32);
                let color = if dark { along } else { along.blend(black().opacity(0.22)) };
                let b = brightness(row, col, phase) * edge_fade(col);
                let ix = ((b * (RAMP.len() - 1) as f64).round() as usize).min(RAMP.len() - 1);
                text.push(RAMP[ix] as char);
                highlights.push((
                    col..col + 1,
                    HighlightStyle { color: Some(color.opacity((0.15 + 0.85 * b) as f32)), ..Default::default() },
                ));
            }
            StyledText::new(text).with_highlights(highlights)
        }))
}

#[cfg(test)]
mod tests {
    use super::{COLS, ROWS, brightness, edge_fade, pace};

    #[test]
    fn pace_rises_with_speed_and_is_capped() {
        assert!(pace(0) >= 6.0);
        assert!(pace(10_000_000) > pace(1_000_000));
        assert!(pace(10_000_000_000) <= 40.0);
    }

    #[test]
    fn brightness_stays_in_range() {
        for row in 0..ROWS {
            for col in 0..COLS {
                let b = brightness(row, col, 123.4);
                assert!((0.0..=1.0).contains(&b));
            }
        }
    }

    #[test]
    fn edges_fade_out() {
        assert_eq!(edge_fade(0), 0.0);
        assert_eq!(edge_fade(COLS - 1), 0.0);
        assert_eq!(edge_fade(COLS / 2), 1.0);
    }
}
