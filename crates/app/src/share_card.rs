//! The picture a speed test is shared as, in two shapes like the phone's: a Story
//! (1080 x 1920) and a Square (1080 x 1080). Everything that matters sits in one centred
//! column: the Rustium Downloader lockup, the Speed test chip, the light, the big all-together
//! figure, each network under it and rustium.app. Only the computer's model and the date sit at
//! the foot. A story keeps the top 250 px and the bottom 340 px clear for the social app's own
//! buttons. Drawn as SVG and made into a PNG with resvg; its words come from the catalog and are
//! set with the computer's own fonts (with shaping, so Hindi, Tamil or Japanese read right).

use std::fmt::Write as _;
use std::sync::{Arc, OnceLock};

use resvg::{tiny_skia, usvg};
use rustium_engine::{NetworkKind, SpeedResult, SpeedTarget};

/// The card's two shapes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shape {
    Story,
    Square,
}

impl Shape {
    pub fn size(self) -> (u32, u32) {
        match self {
            Shape::Story => (1080, 1920),
            Shape::Square => (1080, 1080),
        }
    }
}

const W: f32 = 1080.0;
const LOCKUP: &str = include_str!("../assets/share/downloader-logo-on-dark.svg");
const MARK: &str = include_str!("../assets/share/mark.svg");
const INTER: &[u8] = include_bytes!("../assets/fonts/inter-latin.ttf");
const BLOCK: &[&[u8]] = &[include_bytes!("../assets/fonts/rustium-block-bold.ttf"), include_bytes!("../assets/fonts/rustium-block-regular.ttf")];

const TEXT: &str = "#F5F5F7";
const SOFT: &str = "#A1A1A8";
const MUTED: &str = "#8A8A92";
const ROW: &str = "#08080A";
const RAMP: [&str; 5] = ["#3DF5A7", "#22F0E6", "#22B8FF", "#4D6BFF", "#8B5CFF"];

/// "142.6" (Mbps, as speed tests count) from bytes per second, with this language's decimal mark.
pub fn mbps(bps: u64) -> String {
    let v = bps as f64 * 8.0 / 1e6;
    crate::format::decimal(if v >= 1000.0 { format!("{v:.0}") } else { format!("{v:.1}") })
}

/// One line on the card.
struct Line {
    name: String,
    kind: Option<NetworkKind>,
    down: u64,
}

fn kind_name(kind: Option<NetworkKind>) -> String {
    match kind {
        Some(NetworkKind::WiFi) => t!("card-net-wifi"),
        Some(NetworkKind::Ethernet) => t!("card-net-ethernet"),
        Some(NetworkKind::Phone) => t!("card-net-phone"),
        Some(NetworkKind::Other) => t!("card-net-other"),
        None => t!("card-together"),
    }
}

/// Each network that answered, named by kind ("Ethernet 2" for a second one), and the result
/// of all of them together. A network that failed stays off the card.
fn lines(results: &[SpeedResult]) -> (Vec<Line>, Option<Line>) {
    let mut nets: Vec<Line> = Vec::new();
    for r in results.iter().filter(|r| matches!(r.target, SpeedTarget::Network(_)) && !r.failed && r.down_bps.is_some()) {
        let same = nets.iter().filter(|n| n.kind == r.kind).count();
        let base = kind_name(r.kind);
        let name = if same == 0 { base } else { t!("card-net-numbered", name = base, number = same + 1) };
        nets.push(Line { name, kind: r.kind, down: r.down_bps.unwrap_or(0) });
    }
    let together = results
        .iter()
        .find(|r| r.target == SpeedTarget::Together && !r.failed)
        .and_then(|r| r.down_bps)
        .map(|down| Line { name: kind_name(None), kind: None, down });
    (nets, together)
}

/// Whether a test has something to share.
pub fn shareable(results: &[SpeedResult]) -> bool {
    let (nets, together) = lines(results);
    together.is_some() || !nets.is_empty()
}

/// The fonts the card is set in: Inter and Rustium Block from the app, the rest from the
/// computer (Nirmala UI, Microsoft YaHei, Yu Gothic on Windows; Kohinoor, PingFang,
/// Hiragino on a Mac). Loaded once.
fn fonts() -> Arc<usvg::fontdb::Database> {
    static DB: OnceLock<Arc<usvg::fontdb::Database>> = OnceLock::new();
    DB.get_or_init(|| {
        let mut db = usvg::fontdb::Database::new();
        db.load_system_fonts();
        db.load_font_data(INTER.to_vec());
        for font in BLOCK {
            db.load_font_data(font.to_vec());
        }
        Arc::new(db)
    })
    .clone()
}

/// The families for words in the language shown, best first: Inter where it has every letter,
/// the computer's own fonts for other scripts (each system takes the names it has).
fn family() -> &'static str {
    match crate::i18n::current() {
        "en" | "es" | "fr" | "de" | "pt-BR" | "id" => "Inter, 'Segoe UI', 'Helvetica Neue', sans-serif",
        "hi" => "'Nirmala UI', 'Kohinoor Devanagari', 'Devanagari Sangam MN', sans-serif",
        "bn" => "'Nirmala UI', 'Kohinoor Bangla', 'Bangla Sangam MN', sans-serif",
        "ta" => "'Nirmala UI', 'Tamil Sangam MN', 'InaiMathi', sans-serif",
        "te" => "'Nirmala UI', 'Kohinoor Telugu', 'Telugu Sangam MN', sans-serif",
        "zh-Hans" => "'Microsoft YaHei UI', 'Microsoft YaHei', 'PingFang SC', sans-serif",
        "ja" => "'Yu Gothic UI', 'Yu Gothic', 'Meiryo', 'Hiragino Sans', sans-serif",
        _ => "'Segoe UI Variable Text', 'Segoe UI', 'Helvetica Neue', sans-serif",
    }
}

fn options() -> usvg::Options<'static> {
    usvg::Options {
        fontdb: fonts(),
        font_family: "Inter".into(),
        languages: vec![crate::i18n::current().to_string()],
        ..Default::default()
    }
}

/// Text safe inside SVG.
fn esc(text: &str) -> String {
    text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

/// Words in the language's font: size, weight, colour and anchor ("start", "middle", "end").
#[derive(Clone, Copy)]
struct Type {
    size: f32,
    weight: u16,
    fill: &'static str,
    anchor: &'static str,
}

const fn ty(size: f32, weight: u16, fill: &'static str, anchor: &'static str) -> Type {
    Type { size, weight, fill, anchor }
}

fn words(s: &mut String, text: &str, (x, y): (f32, f32), t: Type) {
    let _ = write!(
        s,
        r#"<text x="{x:.1}" y="{y:.1}" font-family="{}" font-size="{}" font-weight="{}" fill="{}" text-anchor="{}">{}</text>"#,
        family(),
        t.size,
        t.weight,
        t.fill,
        t.anchor,
        esc(text)
    );
}

/// A figure in Rustium Block, filled with `fill` (a colour or a gradient), anchored at its end
/// or start.
fn figure(s: &mut String, text: &str, (x, y): (f32, f32), size: f32, fill: &str, anchor: &str) {
    let _ = write!(
        s,
        r#"<text x="{x:.1}" y="{y:.1}" font-family="Rustium Block" font-size="{size}" font-weight="700" fill="{fill}" text-anchor="{anchor}">{}</text>"#,
        esc(text)
    );
}

/// How wide words would be, measured by laying them out.
fn width(text: &str, size: f32, weight: u16, block: bool) -> f32 {
    let fam = if block { "'Rustium Block'" } else { family() };
    let doc = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="4000" height="600"><text x="0" y="400" font-family="{fam}" font-size="{size}" font-weight="{weight}">{}</text></svg>"#,
        esc(text)
    );
    usvg::Tree::from_str(&doc, &options()).map_or(text.chars().count() as f32 * size * 0.55, |t| t.root().abs_bounding_box().width())
}

/// A name that fits `room`: a little smaller first (down to two thirds of `size`), then cut
/// short with an ellipsis. Returns the name and its size.
fn fit(name: &str, size: f32, weight: u16, room: f32) -> (String, f32) {
    let mut s = size;
    while s > size * 0.67 && width(name, s, weight, false) > room {
        s -= 2.0;
    }
    let mut text = name.to_string();
    while width(&text, s, weight, false) > room && text.chars().count() > 2 {
        let keep = text.chars().count() - 2;
        text = format!("{}\u{2026}", text.chars().take(keep).collect::<String>().trim_end());
    }
    (text, s)
}

/// An SVG file's drawing without its outer `<svg>` element.
fn inner(file: &str) -> &str {
    let start = file.find("<svg").and_then(|i| file[i..].find('>').map(|j| i + j + 1)).unwrap_or(0);
    let end = file.rfind("</svg>").unwrap_or(file.len());
    &file[start..end]
}

/// A brand icon (20 px source) drawn `size` wide at (x, y). None is "all together".
fn icon(s: &mut String, kind: Option<NetworkKind>, x: f32, y: f32, size: f32) {
    let k = size / 20.0;
    let _ = write!(s, r#"<g transform="translate({x:.1} {y:.1}) scale({k})" fill="none" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">"#);
    s.push_str(match kind {
        Some(NetworkKind::WiFi) => r#"<path stroke="url(#hue-a)" d="M2.5 7.75a11 11 0 0 1 15 0M5.1 10.75a7.2 7.2 0 0 1 9.8 0M7.6 13.6a3.6 3.6 0 0 1 4.8 0"/><circle fill="url(#hue-a)" cx="10" cy="16.1" r="1.25"/>"#,
        Some(NetworkKind::Phone) => r#"<path stroke="url(#hue-c)" d="M4 16v-2.5M8 16v-5.5M12 16V7.5M16 16V4"/>"#,
        Some(NetworkKind::Ethernet) => r#"<rect fill="url(#hue-a)" fill-opacity=".2" stroke="url(#hue-a)" x="3" y="3" width="14" height="14" rx="3"/><path stroke="url(#hue-a)" d="M6.5 13.5v-5h1.75v-2h3.5v2h1.75v5M8.75 13.5v-2M11.25 13.5v-2"/>"#,
        None => r#"<path stroke="url(#hue-b)" d="M3 6h5l4 4h5M3 14h5l4-4M14 7.5l3 2.5-3 2.5"/>"#,
        _ => r#"<path fill="url(#hue-a)" fill-opacity=".2" stroke="url(#hue-a)" d="M4.7 15.3a7.5 7.5 0 1 1 10.6 0"/><path stroke="url(#hue-a)" d="M10 10.6l3.1-3.4"/><circle fill="url(#hue-a)" cx="10" cy="10.6" r="1.5"/>"#,
    });
    s.push_str("</g>");
}

fn defs(s: &mut String) {
    s.push_str(r#"<defs><linearGradient id="ramp" x1="0" y1="0" x2="1" y2="0">"#);
    for (i, c) in RAMP.iter().enumerate() {
        let _ = write!(s, r#"<stop offset="{}" stop-color="{c}"/>"#, i as f32 / 4.0);
    }
    s.push_str("</linearGradient>");
    for (id, a, b, c) in [("hue-a", "#6CF7C0", "#22F0E6", "#22B8FF"), ("hue-b", "#22F0E6", "#4D9BFF", "#8B5CFF"), ("hue-c", "#8B7BFF", "#C04DFF", "#FF3DA6")] {
        let _ = write!(
            s,
            r#"<linearGradient id="{id}" gradientUnits="userSpaceOnUse" x1="3" y1="2" x2="17" y2="18"><stop offset="0" stop-color="{a}"/><stop offset=".5" stop-color="{b}"/><stop offset="1" stop-color="{c}"/></linearGradient>"#
        );
    }
    s.push_str("</defs>");
}

/// A rounded box with the brand's fine edge.
fn panel(s: &mut String, (x, y, w, h): (f32, f32, f32, f32), r: f32, fill: &str, edge: f32) {
    let _ = write!(
        s,
        r##"<rect x="{x:.1}" y="{y:.1}" width="{w:.1}" height="{h:.1}" rx="{r}" fill="{fill}" stroke="#FFFFFF" stroke-opacity="{edge}" stroke-width="3"/>"##
    );
}

/// A thin bar for a network's share of the fastest figure.
fn bar(s: &mut String, (x, y, w): (f32, f32, f32), share: f32) {
    let _ = write!(s, r##"<rect x="{x:.1}" y="{y:.1}" width="{w:.1}" height="12" rx="6" fill="#1B1B1F"/>"##);
    let filled = (w * share.clamp(0.02, 1.0)).max(12.0);
    let _ = write!(s, r#"<rect x="{x:.1}" y="{y:.1}" width="{filled:.1}" height="12" rx="6" fill="url(#ramp)"/>"#);
}

/// The lane colour of each kind of network.
fn lane_color(kind: Option<NetworkKind>) -> &'static str {
    match kind {
        Some(NetworkKind::WiFi) => "#22F0E6",
        Some(NetworkKind::Ethernet) => "#22B8FF",
        Some(NetworkKind::Phone) => "#A77BFF",
        _ => "#3DF5A7",
    }
}

/// Strands of light, one for each network, running together on the right when they were
/// measured together. Each strand glows; the glows share two blurs inside the band.
fn light(s: &mut String, colors: &[&str], together: bool, (top, h): (f32, f32)) {
    if colors.is_empty() {
        return;
    }
    let middle = top + h / 2.0;
    let n = colors.len();
    let spread = h * 0.62;
    let lane = |i: usize| if n == 1 { middle } else { middle - spread / 2.0 + spread * i as f32 / (n - 1) as f32 };
    let smooth = |a: f32, b: f32, x: f32| {
        let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
        t * t * (3.0 - 2.0 * t)
    };
    let y_at = |i: usize, x: f32| {
        let join = if together { smooth(120.0, 760.0, x) } else { 0.0 };
        let wave = h * 0.08 * ((x / 170.0) + i as f32 * 1.9).sin() * (1.0 - smooth(500.0, 900.0, x));
        lane(i) + (middle - lane(i)) * join + wave
    };
    let path = |i: usize, drift: f32| {
        let mut d = String::new();
        let mut x = -20.0;
        while x <= W + 20.0 {
            let _ = write!(d, "{}{x:.1} {:.1}", if d.is_empty() { "M" } else { "L" }, y_at(i, x) + drift);
            x += 12.0;
        }
        d
    };
    let (mut glow, mut near, mut strands) = (String::new(), String::new(), String::new());
    for (i, color) in colors.iter().enumerate() {
        let _ = write!(
            s,
            r#"<linearGradient id="strand{i}" gradientUnits="userSpaceOnUse" x1="0" y1="0" x2="{W}" y2="0"><stop offset="0" stop-color="{color}" stop-opacity="0.1"/><stop offset="0.2" stop-color="{color}"/><stop offset="0.75" stop-color="{color}"/><stop offset="1" stop-color="{}"/></linearGradient>"#,
            if together { "#E8F7FF" } else { color }
        );
        let core = path(i, 0.0);
        let stroke = |out: &mut String, d: &str, width: f32, opacity: f32| {
            let _ = write!(out, r#"<path d="{d}" fill="none" stroke="url(#strand{i})" stroke-width="{width}" stroke-opacity="{opacity}" stroke-linecap="round"/>"#);
        };
        stroke(&mut glow, &core, 30.0, 0.4);
        stroke(&mut near, &core, 10.0, 0.7);
        stroke(&mut strands, &path(i, -6.0), 1.2, 0.55);
        stroke(&mut strands, &path(i, 6.0), 1.2, 0.55);
        stroke(&mut strands, &core, 3.0, 1.0);
        for k in 0..6 {
            let x = 70.0 + 170.0 * k as f32 + 53.0 * i as f32;
            if x < W - 40.0 {
                let _ = write!(strands, r##"<rect x="{:.1}" y="{:.1}" width="9" height="9" fill="#FFFFFF" fill-opacity="0.85"/>"##, x - 4.5, y_at(i, x) - 4.5);
            }
        }
    }
    let (y, fh) = (top - 50.0, h + 100.0);
    for (id, blur, group) in [("glow-wide", 12.0, &glow), ("glow-near", 3.5, &near)] {
        let _ = write!(
            s,
            r#"<filter id="{id}" filterUnits="userSpaceOnUse" x="-60" y="{y}" width="{}" height="{fh}"><feGaussianBlur stdDeviation="{blur}"/></filter><g filter="url(#{id})">{group}</g>"#,
            W + 120.0
        );
    }
    s.push_str(&strands);
}

/// The big figure with its unit beside it, centred, glowing; returns its baseline.
fn hero_figure(c: &mut String, fig: &str, top: f32, story: bool) -> f32 {
    let size = if story { 228.0 } else { 168.0 };
    let unit = t!("unit-mbps");
    let unit_type = ty(if story { 60.0 } else { 48.0 }, 600, TEXT, "start");
    let fig_w = width(fig, size, 700, true);
    let unit_w = width(&unit, unit_type.size, 600, false);
    let x = (W - fig_w - 30.0 - unit_w) / 2.0;
    let base = top + size * 0.78;
    let _ = write!(c, r#"<linearGradient id="figure" gradientUnits="userSpaceOnUse" x1="{x:.1}" y1="0" x2="{:.1}" y2="0">"#, x + fig_w);
    for (i, col) in RAMP.iter().enumerate() {
        let _ = write!(c, r#"<stop offset="{}" stop-color="{col}"/>"#, i as f32 / 4.0);
    }
    let _ = write!(
        c,
        r#"</linearGradient><filter id="glow-figure" filterUnits="userSpaceOnUse" x="0" y="{:.1}" width="{W}" height="{:.1}"><feGaussianBlur stdDeviation="18"/></filter><text x="{x:.1}" y="{base:.1}" font-family="Rustium Block" font-size="{size}" font-weight="700" fill="url(#figure)" fill-opacity="0.38" filter="url(#glow-figure)">{}</text>"#,
        top - 40.0,
        size + 120.0,
        esc(fig)
    );
    figure(c, fig, (x, base), size, "url(#figure)", "start");
    words(c, &unit, (x + fig_w + 30.0, base), unit_type);
    base
}

/// Each network on its own wide row (the story).
fn story_rows(c: &mut String, rows: &[&Line], mut y: f32) -> f32 {
    let top_speed = rows.iter().map(|r| r.down).max().unwrap_or(1).max(1) as f32;
    let unit = t!("unit-mbps");
    let unit_w = width(&unit, 33.0, 400, false);
    for r in rows {
        y += 18.0;
        let (x, rw, rh) = (72.0, W - 144.0, 153.0);
        panel(c, (x, y, rw, rh), 48.0, ROW, if r.kind.is_none() { 0.16 } else { 0.08 });
        panel(c, (x + 24.0, y + 21.0, 108.0, 108.0), 36.0, "#000", 0.08);
        icon(c, r.kind, x + 51.0, y + 48.0, 54.0);
        let text_x = x + 168.0;
        let right = x + rw - 42.0;
        let fig = mbps(r.down);
        let fig_left = right - unit_w - 18.0 - width(&fig, 66.0, 700, true);
        let (name, size) = fit(&r.name, 42.0, 600, fig_left - 30.0 - text_x);
        words(c, &name, (text_x, y + 74.0), ty(size, 600, TEXT, "start"));
        words(c, &unit, (right, y + 74.0), ty(33.0, 400, MUTED, "end"));
        figure(c, &fig, (right - unit_w - 18.0, y + 76.0), 66.0, if r.kind.is_none() { "url(#ramp)" } else { TEXT }, "end");
        bar(c, (text_x, y + 108.0, right - text_x), r.down as f32 / top_speed);
        y += rh;
    }
    y
}

/// The networks two to a line (the square).
fn square_tiles(c: &mut String, rows: &[&Line], y: f32) -> f32 {
    let columns = rows.len().min(2);
    let gap = 18.0;
    let tw = (W - 120.0 - gap * (columns as f32 - 1.0)) / columns as f32;
    for (i, r) in rows.iter().enumerate() {
        let (x, ty_) = (60.0 + (i % columns) as f32 * (tw + gap), y + (i / columns) as f32 * (102.0 + gap));
        panel(c, (x, ty_, tw, 102.0), 36.0, ROW, if r.kind.is_none() { 0.16 } else { 0.08 });
        icon(c, r.kind, x + 27.0, ty_ + 30.0, 42.0);
        let fig = mbps(r.down);
        let room = tw - 27.0 - width(&fig, 48.0, 700, true) - 24.0 - 84.0;
        let (name, size) = fit(&r.name, 33.0, 500, room);
        words(c, &name, (x + 84.0, ty_ + 64.0), ty(size, 500, SOFT, "start"));
        figure(c, &fig, (x + tw - 27.0, ty_ + 68.0), 48.0, if r.kind.is_none() { "url(#ramp)" } else { TEXT }, "end");
    }
    y + rows.len().div_ceil(columns.max(1)) as f32 * (102.0 + gap) - gap
}

/// The card as an SVG document. `details` is the foot line: the computer's model and the date.
pub fn svg(results: &[SpeedResult], shape: Shape, details: &str) -> String {
    let (w, h) = shape.size();
    let (nets, together) = lines(results);
    let hero = together.as_ref().or_else(|| nets.iter().max_by_key(|n| n.down));
    let label = if together.is_some() { t!("card-all-networks") } else { hero.map_or_else(|| t!("card-speed-test"), |n| n.name.clone()) };
    let mut rows: Vec<&Line> = nets.iter().collect();
    rows.extend(together.as_ref());
    if rows.len() < 2 {
        rows.clear();
    }
    let story = shape == Shape::Story;

    // The column, laid out from y = 0, then placed (and if need be made smaller) in the free band.
    let mut c = String::new();
    let lockup_h = if story { 90.0 } else { 66.0 };
    let lockup_w = lockup_h * 3230.0 / 360.0;
    let _ = write!(c, r#"<g transform="translate({:.1} 0) scale({})">{}</g>"#, (W - lockup_w) / 2.0, lockup_h / 360.0, inner(LOCKUP));
    let mut y = lockup_h + if story { 36.0 } else { 24.0 };
    let chip_text = t!("card-speed-test");
    let chip_w = 24.0 + 42.0 + 18.0 + width(&chip_text, 36.0, 500, false) + 30.0;
    let chip_x = (W - chip_w) / 2.0;
    panel(&mut c, (chip_x, y, chip_w, 78.0), 39.0, "#121214", 0.08);
    icon(&mut c, Some(NetworkKind::Other), chip_x + 24.0, y + 18.0, 42.0);
    words(&mut c, &chip_text, (chip_x + 84.0, y + 52.0), ty(36.0, 500, TEXT, "start"));
    y += 90.0;
    let band = if story { 168.0 } else { 140.0 };
    let colors: Vec<&str> = nets.iter().map(|n| lane_color(n.kind)).collect();
    light(&mut c, &colors, together.is_some(), (y, band));
    y += band + 48.0;
    words(&mut c, &label, (W / 2.0, y), ty(42.0, 400, SOFT, "middle"));
    y = hero_figure(&mut c, &mbps(hero.map_or(0, |n| n.down)), y + 18.0, story) + 30.0;
    if !rows.is_empty() {
        y = if story { story_rows(&mut c, &rows, y) } else { square_tiles(&mut c, &rows, y + 12.0) };
    }
    // rustium.app, centred under the results.
    y += if story { 54.0 } else { 36.0 };
    let url_w = 60.0 + 24.0 + width("rustium.app", 45.0, 600, false);
    let url_x = (W - url_w) / 2.0;
    let _ = write!(c, r#"<g transform="translate({url_x:.1} {y:.1}) scale({})">{}</g>"#, 60.0 / 512.0, inner(MARK));
    words(&mut c, "rustium.app", (url_x + 84.0, y + 46.0), ty(45.0, 600, TEXT, "start"));
    let height = y + 60.0;

    // Story: centred in the band social apps leave free; Square: centred above the foot line.
    let (free_top, free_bottom) = if story { (252.0, h as f32 - 342.0) } else { (54.0, h as f32 - 96.0) };
    let scale = ((free_bottom - free_top) / height).min(1.0);
    let top = free_top + ((free_bottom - free_top) - height * scale) / 2.0;
    let mut s = String::with_capacity(96 * 1024);
    let _ = write!(s, r#"<svg xmlns="http://www.w3.org/2000/svg" width="{w}" height="{h}" viewBox="0 0 {w} {h}">"#);
    defs(&mut s);
    let _ = write!(s, r##"<rect width="{w}" height="{h}" fill="#000"/>"##);
    let _ = write!(s, r#"<g transform="translate({:.1} {top:.1}) scale({scale:.4})">{c}</g>"#, W / 2.0 * (1.0 - scale));
    let foot = if story { h as f32 - 120.0 } else { h as f32 - 48.0 };
    words(&mut s, details, (W / 2.0, foot), ty(33.0, 400, MUTED, "middle"));
    s.push_str("</svg>");
    s
}

/// The card as a PNG.
pub fn png(results: &[SpeedResult], shape: Shape, details: &str) -> anyhow::Result<Vec<u8>> {
    let (w, h) = shape.size();
    let tree = usvg::Tree::from_str(&svg(results, shape, details), &options())?;
    let mut pixmap = tiny_skia::Pixmap::new(w, h).ok_or_else(|| anyhow::anyhow!("no room for the picture"))?;
    resvg::render(&tree, tiny_skia::Transform::identity(), &mut pixmap.as_mut());
    Ok(pixmap.encode_png()?)
}

/// The foot line: "HP Laptop 15  ·  19 Dec" (the model only, never the computer's name).
pub fn details(model: &str) -> String {
    use chrono::Datelike as _;
    let now = chrono::Local::now();
    let date = t!("date-day-month", day = now.day(), month = month(now.month()));
    if model.is_empty() { date } else { format!("{model}  \u{b7}  {date}") }
}

/// A month's short name in the language shown.
pub fn month(m: u32) -> String {
    match m {
        1 => t!("month-1"),
        2 => t!("month-2"),
        3 => t!("month-3"),
        4 => t!("month-4"),
        5 => t!("month-5"),
        6 => t!("month-6"),
        7 => t!("month-7"),
        8 => t!("month-8"),
        9 => t!("month-9"),
        10 => t!("month-10"),
        11 => t!("month-11"),
        _ => t!("month-12"),
    }
}

/// The computer's model, as its maker names it ("HP Laptop 15s-fq5xxx", "Mac15,3"); empty when
/// unknown or a placeholder. Never the computer's own name.
pub fn computer_model() -> String {
    let raw = model_from_system();
    let junk = ["system product name", "to be filled by o.e.m.", "default string", "not applicable", "none"];
    let model = raw.trim();
    if model.is_empty() || junk.iter().any(|j| model.eq_ignore_ascii_case(j)) { String::new() } else { model.chars().take(40).collect() }
}

#[cfg(windows)]
fn model_from_system() -> String {
    use windows_sys::Win32::System::Registry::{RegGetValueW, HKEY_LOCAL_MACHINE, RRF_RT_REG_SZ};
    let read = |name: &str| -> String {
        let key: Vec<u16> = "HARDWARE\\DESCRIPTION\\System\\BIOS".encode_utf16().chain([0]).collect();
        let value: Vec<u16> = name.encode_utf16().chain([0]).collect();
        let mut buf = [0u16; 128];
        let mut len = (buf.len() * 2) as u32;
        // SAFETY: the buffer and its length in bytes are passed together.
        let status = unsafe {
            RegGetValueW(HKEY_LOCAL_MACHINE, key.as_ptr(), value.as_ptr(), RRF_RT_REG_SZ, std::ptr::null_mut(), buf.as_mut_ptr().cast(), &mut len)
        };
        if status == 0 { String::from_utf16_lossy(&buf[..(len as usize / 2).saturating_sub(1)]) } else { String::new() }
    };
    let (maker, product) = (read("SystemManufacturer"), read("SystemProductName"));
    let maker = maker.split_whitespace().next().unwrap_or("").to_string();
    if maker.is_empty() || product.to_lowercase().starts_with(&maker.to_lowercase()) { product } else { format!("{maker} {product}") }
}

#[cfg(target_os = "macos")]
fn model_from_system() -> String {
    std::process::Command::new("sysctl")
        .args(["-n", "hw.model"])
        .output()
        .ok()
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .unwrap_or_default()
}

#[cfg(not(any(windows, target_os = "macos")))]
fn model_from_system() -> String {
    String::new()
}

#[cfg(test)]
#[path = "share_card_tests.rs"]
mod tests;
