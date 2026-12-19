//! Words drawn as outlines for pictures the app makes itself (the speed test's share card):
//! each letter's shape from the font file becomes part of an SVG path, so the picture needs
//! no fonts installed and looks the same on Windows and on a Mac.

use std::fmt::Write as _;

use ttf_parser::{Face, OutlineBuilder, Tag};

/// The brand's text font (Inter, SIL Open Font License; see assets/fonts/inter-OFL.txt).
const INTER: &[u8] = include_bytes!("../assets/fonts/inter-latin.ttf");
/// Rustium's block font, for figures.
const BLOCK: &[u8] = include_bytes!("../assets/fonts/rustium-block-bold.ttf");

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Font {
    /// Inter at a weight from 100 to 900.
    Text(f32),
    /// Rustium Block, bold.
    Block,
}

/// One run of words laid out in a straight line.
pub struct Line {
    /// SVG path data, ready for `<path d="...">`.
    pub path: String,
    pub width: f32,
}

fn face(font: Font) -> Option<Face<'static>> {
    match font {
        Font::Text(weight) => {
            let mut face = Face::parse(INTER, 0).ok()?;
            face.set_variation(Tag::from_bytes(b"wght"), weight);
            Some(face)
        }
        Font::Block => Face::parse(BLOCK, 0).ok(),
    }
}

/// Lays `text` out at `size` pixels from (`x`, `baseline`). `tracking` is extra space between
/// letters as a share of the size (negative pulls them together).
pub fn line(text: &str, font: Font, size: f32, x: f32, baseline: f32, tracking: f32) -> Line {
    let Some(mut face) = face(font) else { return Line { path: String::new(), width: 0.0 } };
    // Large type takes the font's display cut, small type its text cut. Pictures are drawn at
    // three times their layout size.
    if let Font::Text(_) = font {
        face.set_variation(Tag::from_bytes(b"opsz"), (size / 3.0).clamp(14.0, 32.0));
    }
    let scale = size / f32::from(face.units_per_em());
    let mut pen = Pen { out: String::new(), x, y: baseline, scale };
    let mut advance = 0.0;
    let count = text.chars().count();
    for (i, c) in text.chars().enumerate() {
        let glyph = face.glyph_index(c).or_else(|| face.glyph_index('?'));
        let Some(glyph) = glyph else { continue };
        pen.x = x + advance;
        face.outline_glyph(glyph, &mut pen);
        advance += f32::from(face.glyph_hor_advance(glyph).unwrap_or(0)) * scale;
        if i + 1 < count {
            advance += tracking * size;
        }
    }
    Line { path: pen.out, width: advance }
}

/// How wide `text` would be.
pub fn width(text: &str, font: Font, size: f32, tracking: f32) -> f32 {
    line(text, font, size, 0.0, 0.0, tracking).width
}

/// The height of the font's digits above the baseline, in pixels at `size`.
pub fn digit_height(font: Font, size: f32) -> f32 {
    let Some(face) = face(font) else { return size * 0.7 };
    let scale = size / f32::from(face.units_per_em());
    face.glyph_index('0')
        .and_then(|g| face.glyph_bounding_box(g))
        .map_or(size * 0.7, |b| f32::from(b.y_max) * scale)
}

/// Turns the font's outline into SVG path commands, flipped (fonts go up, pictures go down).
struct Pen {
    out: String,
    x: f32,
    y: f32,
    scale: f32,
}

impl Pen {
    fn at(&self, x: f32, y: f32) -> (f32, f32) {
        (self.x + x * self.scale, self.y - y * self.scale)
    }
}

impl OutlineBuilder for Pen {
    fn move_to(&mut self, x: f32, y: f32) {
        let (x, y) = self.at(x, y);
        let _ = write!(self.out, "M{x:.2} {y:.2}");
    }

    fn line_to(&mut self, x: f32, y: f32) {
        let (x, y) = self.at(x, y);
        let _ = write!(self.out, "L{x:.2} {y:.2}");
    }

    fn quad_to(&mut self, x1: f32, y1: f32, x: f32, y: f32) {
        let ((x1, y1), (x, y)) = (self.at(x1, y1), self.at(x, y));
        let _ = write!(self.out, "Q{x1:.2} {y1:.2} {x:.2} {y:.2}");
    }

    fn curve_to(&mut self, x1: f32, y1: f32, x2: f32, y2: f32, x: f32, y: f32) {
        let ((x1, y1), (x2, y2), (x, y)) = (self.at(x1, y1), self.at(x2, y2), self.at(x, y));
        let _ = write!(self.out, "C{x1:.2} {y1:.2} {x2:.2} {y2:.2} {x:.2} {y:.2}");
    }

    fn close(&mut self) {
        self.out.push('Z');
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn both_fonts_draw_letters() {
        let words = line("Wi-Fi", Font::Text(600.0), 42.0, 10.0, 50.0, 0.0);
        assert!(words.path.starts_with('M') && words.width > 60.0, "{}", words.width);
        let figure = line("294.6", Font::Block, 100.0, 0.0, 100.0, 0.0);
        assert!(figure.path.contains('Z') && figure.width > 200.0);
    }

    #[test]
    fn heavier_text_is_no_narrower() {
        assert!(width("rustium.app", Font::Text(700.0), 40.0, 0.0) >= width("rustium.app", Font::Text(400.0), 40.0, 0.0));
    }

    #[test]
    fn digits_stand_most_of_the_size() {
        let h = digit_height(Font::Block, 100.0);
        assert!((50.0..=100.0).contains(&h), "{h}");
    }
}
