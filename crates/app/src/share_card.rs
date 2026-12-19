//! The picture a speed test is shared as (1080 x 1350, for a post): the brand's share card
//! from rustium-brand/share-cards, with this test's networks and figures. Drawn as SVG (the
//! words as letter outlines, see `svg_text`) and turned into a PNG with resvg, so it looks the
//! same on Windows and on a Mac and needs nothing installed.

use std::fmt::Write as _;

use rustium_engine::{NetworkKind, SpeedResult, SpeedTarget};

use crate::svg_text::{self, Font};

pub const WIDTH: u32 = 1080;
pub const HEIGHT: u32 = 1350;

const LOGO: &str = include_str!("../assets/share/logo-on-dark.svg");
const MARK: &str = include_str!("../assets/share/mark.svg");

const TEXT: &str = "#F5F5F7";
const SOFT: &str = "#A1A1A8";
const MUTED: &str = "#8A8A93";
const CARD: &str = "#0A0A0C";
const RAISED: &str = "#111114";
const TRACK: &str = "#1B1B1F";
/// The brand's neon, brightest first.
const RAMP: [&str; 5] = ["#3DF5A7", "#22F0E6", "#22B8FF", "#4D6BFF", "#8B5CFF"];
/// Each network's own colour in the light.
fn lane_color(kind: Option<NetworkKind>) -> &'static str {
    match kind {
        Some(NetworkKind::WiFi) => "#22F0E6",
        Some(NetworkKind::Ethernet) => "#22B8FF",
        Some(NetworkKind::Phone) => "#A77BFF",
        _ => "#3DF5A7",
    }
}

const PAD: f32 = 72.0;
const INNER: f32 = WIDTH as f32 - 2.0 * PAD;
const LIGHT_TOP: f32 = 204.0;
const FOOTER_MIDDLE: f32 = HEIGHT as f32 - 114.0;

/// A network as the card names it.
struct Net {
    name: String,
    kind: Option<NetworkKind>,
    down: u64,
    up: Option<u64>,
    ping: Option<u32>,
}

/// "142.6" (Mbps, as speed tests count) from bytes per second.
pub fn mbps(bps: u64) -> String {
    let v = bps as f64 * 8.0 / 1e6;
    if v >= 1000.0 { format!("{v:.0}") } else { format!("{v:.1}") }
}

fn kind_name(kind: Option<NetworkKind>) -> &'static str {
    match kind {
        Some(NetworkKind::WiFi) => "Wi-Fi",
        Some(NetworkKind::Ethernet) => "Ethernet",
        Some(NetworkKind::Phone) => "Mobile data",
        _ => "Network",
    }
}

/// The networks the card shows, named by kind ("Ethernet 2" for a second one), and the result
/// of all of them together.
fn networks(results: &[SpeedResult]) -> (Vec<Net>, Option<u64>) {
    let mut nets: Vec<Net> = Vec::new();
    for r in results.iter().filter(|r| matches!(r.target, SpeedTarget::Network(_)) && !r.failed) {
        let base = kind_name(r.kind);
        let same = nets.iter().filter(|n| n.kind == r.kind).count();
        let name = if same == 0 { base.to_string() } else { format!("{base} {}", same + 1) };
        nets.push(Net { name, kind: r.kind, down: r.down_bps.unwrap_or(0), up: r.up_bps, ping: r.ping_ms });
    }
    let together = results.iter().find(|r| r.target == SpeedTarget::Together).and_then(|r| r.down_bps);
    (nets, together)
}

/// Whether a test has something to share.
pub fn shareable(results: &[SpeedResult]) -> bool {
    let (nets, together) = networks(results);
    together.is_some() || nets.iter().any(|n| n.down > 0)
}

/// The card as an SVG document.
pub fn svg(results: &[SpeedResult]) -> String {
    let (nets, together) = networks(results);
    let mut s = String::with_capacity(64 * 1024);
    let _ = write!(
        s,
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="{WIDTH}" height="{HEIGHT}" viewBox="0 0 {WIDTH} {HEIGHT}">"#
    );
    defs(&mut s);
    let _ = write!(s, r##"<rect width="{WIDTH}" height="{HEIGHT}" fill="#000"/>"##);
    header(&mut s);

    // Laid out from the foot up: the networks, then the figure, then the light above it.
    let single = together.is_none();
    let big = together.unwrap_or_else(|| nets.iter().map(|n| n.down).max().unwrap_or(0));
    let content_bottom = FOOTER_MIDDLE - 84.0;
    let tiles = single || nets.len() > 2;
    let count = if single { 2 } else { nets.len() };
    let rows_height = if tiles {
        let lines = count.div_ceil(3) as f32;
        lines * 186.0 + (lines - 1.0) * 24.0
    } else {
        count as f32 * 156.0 + (count as f32 - 1.0) * 24.0
    };
    let rows_top = content_bottom - rows_height;
    let label = if single { nets.first().map_or("Speed test".to_string(), |n| n.name.clone()) } else { "All networks together".into() };
    let figure_baseline = rows_top - 78.0;
    let figure_size = figure_size(&mbps(big));
    let label_baseline = figure_baseline - svg_text::digit_height(Font::Block, figure_size) - 50.0;
    light(&mut s, &nets, !single, (LIGHT_TOP, label_baseline - 92.0));
    words(&mut s, &label, ty(Font::Text(400.0), 42.0, SOFT), (PAD, label_baseline));
    figure(&mut s, &mbps(big), figure_size, figure_baseline);

    if single {
        let n = nets.first();
        let up = n.and_then(|n| n.up).map(|b| (mbps(b), "Mbps"));
        let ping = n.and_then(|n| n.ping).map(|p| (p.to_string(), "ms"));
        let cells = [("Upload", "upload", up), ("Ping", "speed", ping)];
        tile_grid(&mut s, rows_top, cells.iter().map(|(name, icon, v)| Tile { name, icon, value: v.clone(), share: None }).collect());
    } else if tiles {
        let most = big.max(1) as f32;
        let cells = nets
            .iter()
            .map(|n| Tile { name: &n.name, icon: icon_for(n.kind), value: Some((mbps(n.down), "Mbps")), share: Some(n.down as f32 / most) })
            .collect();
        tile_grid(&mut s, rows_top, cells);
    } else {
        let most = big.max(1) as f32;
        for (i, n) in nets.iter().enumerate() {
            row(&mut s, rows_top + i as f32 * 180.0, n, n.down as f32 / most);
        }
    }
    footer(&mut s);
    s.push_str("</svg>");
    s
}

/// The card as a PNG.
pub fn png(results: &[SpeedResult]) -> anyhow::Result<Vec<u8>> {
    use resvg::{tiny_skia, usvg};
    let tree = usvg::Tree::from_str(&svg(results), &usvg::Options::default())?;
    let mut pixmap = tiny_skia::Pixmap::new(WIDTH, HEIGHT).ok_or_else(|| anyhow::anyhow!("no room for the picture"))?;
    resvg::render(&tree, tiny_skia::Transform::identity(), &mut pixmap.as_mut());
    Ok(pixmap.encode_png()?)
}

/// The big number fits the width with its unit beside it.
fn figure_size(text: &str) -> f32 {
    let room = INNER - 30.0 - svg_text::width("Mbps", Font::Text(600.0), 60.0, -0.01);
    let wide = svg_text::width(text, Font::Block, 100.0, 0.0) / 100.0;
    (room / wide).min(216.0)
}

fn defs(s: &mut String) {
    s.push_str("<defs>");
    let stops = |s: &mut String| {
        for (i, c) in RAMP.iter().enumerate() {
            let _ = write!(s, r#"<stop offset="{}" stop-color="{c}"/>"#, i as f32 / 4.0);
        }
    };
    s.push_str(r#"<linearGradient id="ramp" x1="0" y1="0" x2="1" y2="0">"#);
    stops(s);
    s.push_str("</linearGradient>");
    for (id, a, b, c) in [("hue-a", "#6CF7C0", "#22F0E6", "#22B8FF"), ("hue-b", "#22F0E6", "#4D9BFF", "#8B5CFF"), ("hue-c", "#8B7BFF", "#C04DFF", "#FF3DA6")] {
        let _ = write!(
            s,
            r#"<linearGradient id="{id}" gradientUnits="userSpaceOnUse" x1="3" y1="2" x2="17" y2="18"><stop offset="0" stop-color="{a}"/><stop offset=".5" stop-color="{b}"/><stop offset="1" stop-color="{c}"/></linearGradient>"#
        );
    }
    s.push_str(
        r##"<radialGradient id="haze" cx="0.58" cy="0.5" r="0.55"><stop offset="0" stop-color="#121A3D" stop-opacity="0.7"/><stop offset="1" stop-color="#121A3D" stop-opacity="0"/></radialGradient>"##,
    );
    s.push_str("</defs>");
}

/// An SVG file's drawing without its outer `<svg>` element, to place inside the card.
fn inner(file: &str) -> &str {
    let start = file.find("<svg").and_then(|i| file[i..].find('>').map(|j| i + j + 1)).unwrap_or(0);
    let end = file.rfind("</svg>").unwrap_or(file.len());
    &file[start..end]
}

/// A font, size and colour.
#[derive(Clone, Copy)]
struct Type {
    font: Font,
    size: f32,
    color: &'static str,
}

const fn ty(font: Font, size: f32, color: &'static str) -> Type {
    Type { font, size, color }
}

/// Text is set a little tight, as on the website; figures as they are.
fn tracking(font: Font) -> f32 {
    if font == Font::Block { 0.0 } else { -0.01 }
}

/// Words from (x, baseline); returns how wide they are.
fn words(s: &mut String, text: &str, t: Type, (x, baseline): (f32, f32)) -> f32 {
    let line = svg_text::line(text, t.font, t.size, x, baseline, tracking(t.font));
    let _ = write!(s, r#"<path d="{}" fill="{}"/>"#, line.path, t.color);
    line.width
}

/// Words that end at `right`; returns where they start.
fn words_right(s: &mut String, text: &str, t: Type, (right, baseline): (f32, f32)) -> f32 {
    let w = svg_text::width(text, t.font, t.size, tracking(t.font));
    words(s, text, t, (right - w, baseline));
    right - w
}

/// One of the brand's 20 px icons, drawn `size` wide at (x, y).
fn icon(s: &mut String, name: &str, x: f32, y: f32, size: f32) {
    let k = size / 20.0;
    let _ = write!(s, r#"<g transform="translate({x} {y}) scale({k})" fill="none" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">"#);
    let body = match name {
        "wifi" => r#"<path stroke="url(#hue-a)" d="M2.5 7.75a11 11 0 0 1 15 0M5.1 10.75a7.2 7.2 0 0 1 9.8 0M7.6 13.6a3.6 3.6 0 0 1 4.8 0"/><circle fill="url(#hue-a)" cx="10" cy="16.1" r="1.25"/>"#,
        "mobile" => r#"<path stroke="url(#hue-c)" d="M4 16v-2.5M8 16v-5.5M12 16V7.5M16 16V4"/>"#,
        "ethernet" => r#"<rect fill="url(#hue-a)" fill-opacity=".2" stroke="url(#hue-a)" x="3" y="3" width="14" height="14" rx="3"/><path stroke="url(#hue-a)" d="M6.5 13.5v-5h1.75v-2h3.5v2h1.75v5M8.75 13.5v-2M11.25 13.5v-2"/>"#,
        "upload" => r#"<path stroke="url(#hue-b)" d="M10 15.5V4.5M5.5 9 10 4.5 14.5 9"/>"#,
        _ => r#"<path fill="url(#hue-a)" fill-opacity=".2" stroke="url(#hue-a)" d="M4.7 15.3a7.5 7.5 0 1 1 10.6 0"/><path stroke="url(#hue-a)" d="M10 10.6l3.1-3.4"/><circle fill="url(#hue-a)" cx="10" cy="10.6" r="1.5"/>"#,
    };
    s.push_str(body);
    s.push_str("</g>");
}

fn icon_for(kind: Option<NetworkKind>) -> &'static str {
    match kind {
        Some(NetworkKind::WiFi) => "wifi",
        Some(NetworkKind::Ethernet) => "ethernet",
        Some(NetworkKind::Phone) => "mobile",
        _ => "speed",
    }
}

/// A rounded box with the brand's fine edge.
fn panel(s: &mut String, x: f32, y: f32, w: f32, h: f32, r: f32, fill: &str) {
    let _ = write!(
        s,
        r##"<rect x="{x}" y="{y}" width="{w}" height="{h}" rx="{r}" fill="{fill}" stroke="#FFFFFF" stroke-opacity="0.09" stroke-width="3"/>"##
    );
}

/// A pill with words in it, centred on `middle`; `x` is its left edge, or its right edge with
/// `from_right`.
fn pill(s: &mut String, text: &str, x: f32, middle: f32, from_right: bool, color: &'static str) {
    let w = svg_text::width(text, Font::Text(400.0), 33.0, -0.01) + 48.0;
    let left = if from_right { x - w } else { x };
    panel(s, left, middle - 30.0, w, 60.0, 30.0, "#000");
    words(s, text, ty(Font::Text(400.0), 33.0, color), (left + 24.0, middle + 12.0));
}

fn header(s: &mut String) {
    let k = 84.0 / 360.0;
    let _ = write!(s, r#"<g transform="translate({PAD} 84) scale({k})">{}</g>"#, inner(LOGO));
    let text_w = svg_text::width("Speed test", Font::Text(500.0), 36.0, -0.01);
    let w = 24.0 + 42.0 + 18.0 + text_w + 30.0;
    let left = WIDTH as f32 - PAD - w;
    panel(s, left, 87.0, w, 78.0, 39.0, RAISED);
    icon(s, "speed", left + 24.0, 105.0, 42.0);
    words(s, "Speed test", ty(Font::Text(500.0), 36.0, TEXT), (left + 84.0, 139.0));
}

/// Strands of light, one for each network, running together into one on the right.
fn light(s: &mut String, nets: &[Net], together: bool, (top, bottom): (f32, f32)) {
    if bottom - top < 120.0 || nets.is_empty() {
        return;
    }
    let middle = (top + bottom) / 2.0;
    let _ = write!(s, r#"<rect x="0" y="{top}" width="{WIDTH}" height="{}" fill="url(#haze)"/>"#, bottom - top);
    let n = nets.len();
    let spread = (bottom - top) * 0.62;
    let lane = |i: usize| if n == 1 { middle } else { middle - spread / 2.0 + spread * i as f32 / (n - 1) as f32 };
    let smooth = |a: f32, b: f32, x: f32| {
        let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
        t * t * (3.0 - 2.0 * t)
    };
    // Where strand i is at x: its own lane on the left, waving, then the shared line.
    let y_at = |i: usize, x: f32| {
        let join = if together { smooth(140.0, 780.0, x) } else { 0.0 };
        let bundle = (i as f32 - (n as f32 - 1.0) / 2.0) * 5.0;
        let wave = 15.0 * ((x / 170.0) + i as f32 * 1.9).sin() * (1.0 - smooth(500.0, 900.0, x));
        lane(i) + (middle + bundle - lane(i)) * join + wave
    };
    // A strand is a few fibres: they run apart on the left and close up as they join.
    let fibre = |i: usize, f: f32| {
        let mut d = String::new();
        let mut x = -20.0;
        while x <= WIDTH as f32 + 20.0 {
            let apart = 1.0 - if together { smooth(140.0, 860.0, x) * 0.8 } else { 0.3 };
            let drift = f * (7.0 + 3.0 * ((x / 110.0) + f * 2.3 + i as f32).sin()) * apart;
            let _ = write!(d, "{}{x:.1} {:.1}", if d.is_empty() { "M" } else { "L" }, y_at(i, x) + drift);
            x += 12.0;
        }
        d
    };
    // Glows go in two groups, each blurred once; the lines themselves go on top.
    let (mut wide, mut near, mut lines) = (String::new(), String::new(), String::new());
    let stroke = |out: &mut String, d: &str, paint: &str, width: f32, opacity: f32| {
        let _ = write!(out, r#"<path d="{d}" fill="none" stroke="{paint}" stroke-width="{width}" stroke-opacity="{opacity}" stroke-linecap="round"/>"#);
    };
    for (i, net) in nets.iter().enumerate() {
        let color = lane_color(net.kind);
        let _ = write!(
            s,
            r#"<linearGradient id="strand{i}" gradientUnits="userSpaceOnUse" x1="0" y1="0" x2="{WIDTH}" y2="0"><stop offset="0" stop-color="{color}" stop-opacity="0.15"/><stop offset="0.18" stop-color="{color}"/><stop offset="0.72" stop-color="{color}"/><stop offset="1" stop-color="{}"/></linearGradient>"#,
            if together { "#E8F7FF" } else { color }
        );
        let paint = format!("url(#strand{i})");
        let core = fibre(i, 0.0);
        stroke(&mut wide, &core, &paint, 34.0, 0.42);
        stroke(&mut near, &core, &paint, 11.0, 0.75);
        for f in [-1.0, 1.0] {
            stroke(&mut lines, &fibre(i, f), &paint, 1.3, 0.6);
        }
        stroke(&mut lines, &core, &paint, 3.2, 1.0);
        // Packets travelling along it.
        for k in 0..6 {
            let x = 70.0 + 170.0 * k as f32 + 53.0 * i as f32;
            if x > WIDTH as f32 - 40.0 {
                continue;
            }
            for (dx, show) in [(0.0, true), (13.5, k % 2 == 1)] {
                if show {
                    let _ = write!(
                        lines,
                        r##"<rect x="{:.1}" y="{:.1}" width="9" height="9" fill="#FFFFFF" fill-opacity="0.85"/>"##,
                        x + dx - 4.5,
                        y_at(i, x + dx) - 4.5
                    );
                }
            }
        }
    }
    if together {
        // The joined strand: white-hot, a little wider than any one network.
        let line = |dy: f32| format!("M800 {}L1100 {}", middle + dy, middle + dy);
        stroke(&mut wide, &line(0.0), "#FFFFFF", 30.0, 0.22);
        stroke(&mut near, &line(0.0), "#FFFFFF", 10.0, 0.35);
        for dy in [-5.0, 5.0] {
            stroke(&mut lines, &line(dy), "#FFFFFF", 1.2, 0.55);
        }
        stroke(&mut lines, &line(0.0), "#FFFFFF", 2.6, 0.95);
    }
    // Each blur covers the band of light only, not the whole picture.
    let (y, h) = (top - 60.0, bottom - top + 120.0);
    for (id, blur, group) in [("glow-wide", 12.0, &wide), ("glow-near", 3.5, &near)] {
        let _ = write!(
            s,
            r#"<filter id="{id}" filterUnits="userSpaceOnUse" x="-60" y="{y}" width="{}" height="{h}"><feGaussianBlur stdDeviation="{blur}"/></filter><g filter="url(#{id})">{group}</g>"#,
            WIDTH + 120
        );
    }
    s.push_str(&lines);
    if together {
        pill(s, "Together", WIDTH as f32 - 48.0, middle, true, TEXT);
    }
    for (i, net) in nets.iter().enumerate() {
        pill(s, &net.name, 48.0, lane(i), false, SOFT);
    }
}

fn figure(s: &mut String, text: &str, size: f32, baseline: f32) {
    let line = svg_text::line(text, Font::Block, size, PAD, baseline, 0.0);
    let _ = write!(
        s,
        r#"<linearGradient id="figure" gradientUnits="userSpaceOnUse" x1="{PAD}" y1="0" x2="{}" y2="0">"#,
        PAD + line.width
    );
    for (i, c) in RAMP.iter().enumerate() {
        let _ = write!(s, r#"<stop offset="{}" stop-color="{c}"/>"#, i as f32 / 4.0);
    }
    s.push_str("</linearGradient>");
    let _ = write!(
        s,
        r#"<filter id="glow-figure" filterUnits="userSpaceOnUse" x="0" y="{}" width="{}" height="{}"><feGaussianBlur stdDeviation="18"/></filter>"#,
        baseline - size,
        PAD + line.width + 80.0,
        size + 80.0
    );
    let _ = write!(s, r#"<path d="{}" fill="url(#figure)" fill-opacity="0.38" filter="url(#glow-figure)"/>"#, line.path);
    let _ = write!(s, r#"<path d="{}" fill="url(#figure)"/>"#, line.path);
    words(s, "Mbps", ty(Font::Text(600.0), 60.0, TEXT), (PAD + line.width + 30.0, baseline));
}

/// A thin bar for a network's share of the fastest figure.
fn bar(s: &mut String, x: f32, y: f32, w: f32, h: f32, share: f32) {
    let _ = write!(s, r#"<rect x="{x}" y="{y}" width="{w}" height="{h}" rx="{}" fill="{TRACK}"/>"#, h / 2.0);
    let filled = (w * share.clamp(0.0, 1.0)).max(h);
    let _ = write!(s, r#"<rect x="{x}" y="{y}" width="{filled:.1}" height="{h}" rx="{}" fill="url(#ramp)"/>"#, h / 2.0);
}

/// One network on its own wide row: its icon, name, speed and share.
fn row(s: &mut String, y: f32, net: &Net, share: f32) {
    panel(s, PAD, y, INNER, 156.0, 48.0, CARD);
    panel(s, PAD + 30.0, y + 24.0, 108.0, 108.0, 36.0, "#000");
    icon(s, icon_for(net.kind), PAD + 57.0, y + 51.0, 54.0);
    words(s, &net.name, ty(Font::Text(600.0), 42.0, TEXT), (PAD + 174.0, y + 70.0));
    let right = WIDTH as f32 - PAD - 42.0;
    let unit_left = words_right(s, "Mbps", ty(Font::Text(400.0), 33.0, MUTED), (right, y + 74.0));
    words_right(s, &mbps(net.down), ty(Font::Block, 66.0, TEXT), (unit_left - 15.0, y + 74.0));
    bar(s, PAD + 174.0, y + 108.0, right - PAD - 174.0, 12.0, share);
}

struct Tile<'a> {
    name: &'a str,
    icon: &'a str,
    /// The figure and its unit, or nothing measured.
    value: Option<(String, &'static str)>,
    share: Option<f32>,
}

/// Results side by side, three to a line.
fn tile_grid(s: &mut String, top: f32, tiles: Vec<Tile>) {
    let columns = tiles.len().clamp(1, 3);
    let gap = 24.0;
    let w = (INNER - gap * (columns as f32 - 1.0)) / columns as f32;
    for (i, t) in tiles.iter().enumerate() {
        let (x, y) = (PAD + (i % columns) as f32 * (w + gap), top + (i / columns) as f32 * (186.0 + gap));
        panel(s, x, y, w, 186.0, 42.0, CARD);
        icon(s, t.icon, x + 30.0, y + 30.0, 42.0);
        words(s, t.name, ty(Font::Text(500.0), 33.0, SOFT), (x + 87.0, y + 63.0));
        match &t.value {
            Some((fig, unit)) => {
                let fig_w = words(s, fig, ty(Font::Block, 54.0, TEXT), (x + 30.0, y + 132.0));
                words(s, unit, ty(Font::Text(400.0), 30.0, MUTED), (x + 30.0 + fig_w + 15.0, y + 132.0));
            }
            None => {
                words(s, "Not measured", ty(Font::Text(400.0), 30.0, MUTED), (x + 30.0, y + 132.0));
            }
        }
        if let Some(share) = t.share {
            bar(s, x + 30.0, y + 156.0, w - 60.0, 9.0, share);
        }
    }
}

fn footer(s: &mut String) {
    let baseline = FOOTER_MIDDLE + 12.0;
    words(s, "Every network. One download.", ty(Font::Text(400.0), 33.0, MUTED), (PAD, baseline));
    let left = words_right(s, "rustium.app", ty(Font::Text(600.0), 45.0, TEXT), (WIDTH as f32 - PAD, FOOTER_MIDDLE + 16.0));
    let k = 60.0 / 512.0;
    let _ = write!(s, r#"<g transform="translate({} {}) scale({k})">{}</g>"#, left - 84.0, FOOTER_MIDDLE - 30.0, inner(MARK));
}

#[cfg(test)]
#[path = "share_card_tests.rs"]
mod tests;
