//! Shared sprint colours. Keep this file identical in every working copy.
#![allow(dead_code)]
use gpui::{rgb, Hsla};

fn c(hex: u32) -> Hsla {
    rgb(hex).into()
}

/// Incoming data (downloads), neon, brightest first: mint, aqua, sky, blue, violet.
pub fn download_ramp() -> [Hsla; 5] {
    [c(0x3DF5A7), c(0x22F0E6), c(0x22B8FF), c(0x4D6BFF), c(0x8B5CFF)]
}

/// Outgoing data (uploads), neon, brightest first: amber, orange, red, pink, magenta.
pub fn upload_ramp() -> [Hsla; 5] {
    [c(0xFFB020), c(0xFB923C), c(0xEF4444), c(0xFF3DA6), c(0xC026D3)]
}

/// Sparks: small accents only.
pub fn spark_pink() -> Hsla {
    c(0xFF3DA6)
}
pub fn spark_amber() -> Hsla {
    c(0xFFB020)
}

/// Finished chunks and healthy states.
pub fn done() -> Hsla {
    c(0x84E15A)
}

/// Missing, failed or stalled chunks.
pub fn missing() -> Hsla {
    c(0xF2552C)
}

/// Highlight line and focus colour (soft lavender).
pub fn lavender() -> Hsla {
    c(0xA99BFF)
}

/// Page and card surfaces for the dark look.
pub fn page() -> Hsla {
    c(0x000000)
}
pub fn card() -> Hsla {
    c(0x0A0A0C)
}

/// Fonts. The UI font is Segoe UI Variable on Windows (system, Apple-like).
/// Figures and short labels use the Rustium block font once it is registered
/// (the app-titlebar session registers it); GPUI falls back until then.
pub const UI_FONT: &str = "Segoe UI Variable Text";
pub const FIGURES_FONT: &str = "Rustium Block";
