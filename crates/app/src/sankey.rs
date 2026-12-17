//! A small Sankey layout for the Flow tab: columns of nodes joined by ribbons whose thickness
//! is the bytes they carry. Pure geometry and colour (nothing is drawn here), so the rules
//! are unit-testable.

use gpui_kit::{Hsla, Rgba};

/// One bar in a column: a network, a connection, a group of peers, a file.
#[derive(Debug, Clone)]
pub struct Node {
    pub name: String,
    /// Short figure beside the name, for example a speed.
    pub figure: String,
    pub color: Hsla,
}

/// Bytes moving from node `from` in one column to node `to` in the next.
#[derive(Debug, Clone)]
pub struct Link {
    pub from: usize,
    pub to: usize,
    pub value: f64,
    /// Share of the speed right now, 0 to 1: drives the packets drifting along it.
    pub activity: f32,
    pub color: Hsla,
    /// Colours the ribbon top to bottom (from `color` to this) instead of one colour.
    pub across: Option<Hsla>,
}

/// Columns of nodes, and `links[c]` joining column `c` to column `c + 1`.
#[derive(Debug, Clone, Default)]
pub struct Graph {
    pub columns: Vec<Vec<Node>>,
    pub links: Vec<Vec<Link>>,
}

/// Where a node sits, in pixels from the top of its region.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct NodeBox {
    pub y: f32,
    pub h: f32,
}

impl NodeBox {
    pub fn centre(&self) -> f32 {
        self.y + self.h / 2.0
    }
}

/// One ribbon's ends: (top, bottom) at the source bar and at the target bar.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Ribbon {
    pub col: usize,
    pub link: usize,
    pub from: (f32, f32),
    pub to: (f32, f32),
}

#[derive(Debug, Clone, Default)]
pub struct Layout {
    pub nodes: Vec<Vec<NodeBox>>,
    pub ribbons: Vec<Ribbon>,
}

/// The bytes through each node: the larger of what comes in and what goes out.
fn node_values(g: &Graph) -> Vec<Vec<f64>> {
    let mut values: Vec<Vec<f64>> = g.columns.iter().map(|c| vec![0.0; c.len()]).collect();
    for (c, links) in g.links.iter().enumerate() {
        let (mut out, mut inn) = (vec![0.0; values[c].len()], vec![0.0; values[c + 1].len()]);
        for l in links {
            out[l.from] += l.value;
            inn[l.to] += l.value;
        }
        for (v, o) in values[c].iter_mut().zip(out) {
            *v = f64::max(*v, o);
        }
        for (v, i) in values[c + 1].iter_mut().zip(inn) {
            *v = f64::max(*v, i);
        }
    }
    values
}

/// Lays the graph out in a region `height` pixels tall: one scale for every column (so a
/// ribbon keeps its thickness end to end), `gap` between nodes, no node thinner than
/// `min_node`, each column centred.
pub fn layout(g: &Graph, height: f32, gap: f32, min_node: f32) -> Layout {
    let values = node_values(g);
    // The scale that fits the fullest column, then again with tiny nodes held at the minimum.
    let mut k = f64::INFINITY;
    for _ in 0..2 {
        let mut next = f64::INFINITY;
        for col in &values {
            let small = col.iter().filter(|v| (**v * k) < min_node as f64).count();
            let rest: f64 = col.iter().filter(|v| (**v * k) >= min_node as f64).sum();
            let room = height as f64 - gap as f64 * col.len().saturating_sub(1) as f64 - small as f64 * min_node as f64;
            if rest > 0.0 {
                next = next.min(room.max(0.0) / rest);
            }
        }
        k = next;
    }
    if !k.is_finite() {
        k = 0.0;
    }
    let nodes: Vec<Vec<NodeBox>> = values
        .iter()
        .map(|col| {
            let hs: Vec<f32> = col.iter().map(|v| ((v * k) as f32).max(min_node)).collect();
            let total = hs.iter().sum::<f32>() + gap * hs.len().saturating_sub(1) as f32;
            let mut y = ((height - total) / 2.0).max(0.0);
            hs.into_iter()
                .map(|h| {
                    let b = NodeBox { y, h };
                    y += h + gap;
                    b
                })
                .collect()
        })
        .collect();

    // Stack each node's ribbons in order of the node at the other end, centred on the node.
    let mut ribbons = Vec::new();
    for (c, links) in g.links.iter().enumerate() {
        let thick = |col: usize, node: usize, value: f64| {
            let v = values[col][node];
            if v > 0.0 { (value / v) as f32 * nodes[col][node].h } else { 0.0 }
        };
        let stack = |col: usize, node: usize, side: &[usize]| -> Vec<(f32, f32)> {
            let total: f32 = side.iter().map(|&i| thick(col, node, links[i].value)).sum();
            let b = nodes[col][node];
            let mut y = b.y + (b.h - total).max(0.0) / 2.0;
            side.iter()
                .map(|&i| {
                    let t = thick(col, node, links[i].value);
                    let span = (y, y + t);
                    y += t;
                    span
                })
                .collect()
        };
        let mut from = vec![(0.0, 0.0); links.len()];
        let mut to = vec![(0.0, 0.0); links.len()];
        for node in 0..g.columns[c].len() {
            let mut side: Vec<usize> = (0..links.len()).filter(|&i| links[i].from == node).collect();
            side.sort_by_key(|&i| links[i].to);
            for (i, span) in side.iter().zip(stack(c, node, &side)) {
                from[*i] = span;
            }
        }
        for node in 0..g.columns[c + 1].len() {
            let mut side: Vec<usize> = (0..links.len()).filter(|&i| links[i].to == node).collect();
            side.sort_by_key(|&i| links[i].from);
            for (i, span) in side.iter().zip(stack(c + 1, node, &side)) {
                to[*i] = span;
            }
        }
        ribbons.extend((0..links.len()).map(|i| Ribbon { col: c, link: i, from: from[i], to: to[i] }));
    }
    Layout { nodes, ribbons }
}

/// How many fine strands draw a ribbon `thick` pixels thick: about one per two pixels,
/// from 1 up to `max`.
pub fn strand_count(thick: f32, max: usize) -> usize {
    ((thick / 2.0).round() as usize).clamp(1, max.max(1))
}

/// Where strand `i` of `n` meets the source and the target bar: spread evenly through the
/// middle `spread` share of each end's span (so bundles keep a little dark between them), a
/// lone strand down the middle.
pub fn strand_ends(r: &Ribbon, i: usize, n: usize, spread: f32) -> (f32, f32) {
    let t = if n <= 1 { 0.5 } else { (i as f32 + 0.5) / n as f32 };
    let t = 0.5 + (t - 0.5) * spread;
    (r.from.0 + (r.from.1 - r.from.0) * t, r.to.0 + (r.to.1 - r.to.0) * t)
}

/// A span drawn `k` times as tall about `centre`: where many bundles meet one node, they
/// gather closer than the node is tall.
pub fn squeeze(span: (f32, f32), centre: f32, k: f32) -> (f32, f32) {
    (centre + (span.0 - centre) * k, centre + (span.1 - centre) * k)
}

/// The point at `u` (0 to 1) along a ribbon's centre line from `(x0, y0)` to `(x1, y1)`: the
/// same S-curve the ribbon's edges follow.
pub fn along(x0: f32, y0: f32, x1: f32, y1: f32, u: f32) -> (f32, f32) {
    let (a, b) = (x0 + (x1 - x0) * 0.5, x1 - (x1 - x0) * 0.5);
    let v = 1.0 - u;
    let x = v * v * v * x0 + 3.0 * v * v * u * a + 3.0 * v * u * u * b + u * u * u * x1;
    let y = v * v * v * y0 + 3.0 * v * v * u * y0 + 3.0 * v * u * u * y1 + u * u * u * y1;
    (x, y)
}

/// Vertical places for labels of `size` pixels wanted at `centres` (top to bottom) within
/// `lo..hi`. When they cannot all fit, the labels of the biggest `values` win and the others
/// get None. Placed labels keep their order and never overlap.
pub fn fit_labels(centres: &[f32], values: &[f64], size: f32, lo: f32, hi: f32) -> Vec<Option<f32>> {
    let room = ((hi - lo) / size).floor().max(0.0) as usize;
    let mut keep: Vec<usize> = (0..centres.len()).collect();
    if keep.len() > room {
        keep.sort_by(|a, b| values[*b].total_cmp(&values[*a]).then(a.cmp(b)));
        keep.truncate(room);
        keep.sort_unstable();
    }
    let mut ys: Vec<f32> = keep.iter().map(|&i| centres[i]).collect();
    let half = size / 2.0;
    // Push down past the one above, then pull back up from the bottom edge.
    let mut floor = lo + half;
    for y in ys.iter_mut() {
        *y = y.max(floor);
        floor = *y + size;
    }
    let mut ceil = hi - half;
    for y in ys.iter_mut().rev() {
        *y = y.min(ceil);
        ceil = *y - size;
    }
    let mut out = vec![None; centres.len()];
    for (i, y) in keep.into_iter().zip(ys) {
        out[i] = Some(y);
    }
    out
}

fn mix(a: Hsla, b: Hsla, t: f32) -> Hsla {
    let (a, b): (Rgba, Rgba) = (a.to_rgb(), b.to_rgb());
    let l = |x: f32, y: f32| x + (y - x) * t;
    Rgba { r: l(a.r, b.r), g: l(a.g, b.g), b: l(a.b, b.b), a: l(a.a, b.a) }.into()
}

/// The colour at `t` (0 to 1) along a ramp of evenly spaced stops.
pub fn ramp_at(stops: &[Hsla], t: f32) -> Hsla {
    match stops.len() {
        0 => Hsla::default(),
        1 => stops[0],
        n => {
            let x = t.clamp(0.0, 1.0) * (n - 1) as f32;
            let i = (x.floor() as usize).min(n - 2);
            mix(stops[i], stops[i + 1], x - i as f32)
        }
    }
}

/// Colours for `n` nodes, top to bottom: up to as many nodes as stops take the stops in
/// turn (a few nodes stay at the bright end); more spread over the whole ramp.
pub fn colors(stops: &[Hsla], n: usize) -> Vec<Hsla> {
    let steps = stops.len().saturating_sub(1).max(1) as f32;
    (0..n)
        .map(|i| {
            let t = if n <= stops.len() { i as f32 / steps } else { i as f32 / (n - 1) as f32 };
            ramp_at(stops, t)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui_kit::{hsla, rgb};

    fn node(name: &str) -> Node {
        Node { name: name.into(), figure: String::new(), color: hsla(0., 0., 1., 1.) }
    }

    fn link(from: usize, to: usize, value: f64) -> Link {
        Link { from, to, value, activity: 0.0, color: hsla(0., 0., 1., 1.), across: None }
    }

    /// One network, three connections, one file.
    fn fan() -> Graph {
        Graph {
            columns: vec![vec![node("wifi")], vec![node("c1"), node("c2"), node("c3")], vec![node("file")]],
            links: vec![
                vec![link(0, 0, 50.0), link(0, 1, 30.0), link(0, 2, 20.0)],
                vec![link(0, 0, 50.0), link(1, 0, 30.0), link(2, 0, 20.0)],
            ],
        }
    }

    #[test]
    fn columns_fit_and_share_one_scale() {
        let l = layout(&fan(), 120.0, 10.0, 2.0);
        // The middle column is the fullest: 100 bytes in 120 - 2 * 10 pixels.
        let mid = &l.nodes[1];
        assert!((mid[0].h - 50.0).abs() < 0.01 && (mid[2].h - 20.0).abs() < 0.01);
        assert!((mid[0].y - 0.0).abs() < 0.01 && (mid[2].y + mid[2].h - 120.0).abs() < 0.01);
        // The single nodes are as tall as all the bytes, centred.
        assert!((l.nodes[0][0].h - 100.0).abs() < 0.01);
        assert!((l.nodes[0][0].y - 10.0).abs() < 0.01);
        assert_eq!(l.nodes[0][0], l.nodes[2][0]);
    }

    #[test]
    fn ribbons_stack_without_gaps_and_keep_their_thickness() {
        let g = fan();
        let l = layout(&g, 120.0, 10.0, 2.0);
        let out: Vec<&Ribbon> = l.ribbons.iter().filter(|r| r.col == 0).collect();
        assert_eq!(out.len(), 3);
        assert!((out[0].from.0 - l.nodes[0][0].y).abs() < 0.01);
        assert!((out[0].from.1 - out[1].from.0).abs() < 0.01, "stacked edge to edge");
        assert!((out[2].from.1 - (l.nodes[0][0].y + l.nodes[0][0].h)).abs() < 0.01);
        for r in &l.ribbons {
            let (a, b) = (r.from.1 - r.from.0, r.to.1 - r.to.0);
            assert!((a - b).abs() < 0.01, "thickness {a} vs {b}");
            assert!((a - g.links[r.col][r.link].value as f32).abs() < 0.01);
        }
    }

    #[test]
    fn tiny_nodes_stay_visible_and_everything_fits() {
        let g = Graph {
            columns: vec![vec![node("big"), node("tiny")], vec![node("file")]],
            links: vec![vec![link(0, 0, 1_000_000.0), link(1, 0, 1.0)]],
        };
        let l = layout(&g, 100.0, 6.0, 3.0);
        assert!(l.nodes[0][1].h >= 3.0);
        let bottom = l.nodes[0][1].y + l.nodes[0][1].h;
        assert!(bottom <= 100.01, "bottom {bottom}");
        assert!(l.nodes[1][0].h <= 100.0);
    }

    #[test]
    fn empty_graph_lays_out_flat() {
        let g = Graph { columns: vec![vec![node("a")], vec![node("b")]], links: vec![vec![]] };
        let l = layout(&g, 80.0, 4.0, 2.0);
        assert_eq!(l.nodes[0][0].h, 2.0);
        assert!(l.ribbons.is_empty());
    }

    #[test]
    fn strands_spread_through_each_end() {
        let r = Ribbon { col: 0, link: 0, from: (10.0, 20.0), to: (40.0, 60.0) };
        assert_eq!(strand_count(0.4, 12), 1);
        assert_eq!(strand_count(9.0, 12), 5);
        assert_eq!(strand_count(400.0, 12), 12);
        assert_eq!(strand_ends(&r, 0, 1, 1.0), (15.0, 50.0));
        let ends: Vec<(f32, f32)> = (0..4).map(|i| strand_ends(&r, i, 4, 1.0)).collect();
        assert_eq!(ends[0], (11.25, 42.5));
        assert_eq!(ends[3], (18.75, 57.5));
        assert!(ends.windows(2).all(|w| w[0].0 < w[1].0 && w[0].1 < w[1].1), "in order, never crossing at the ends");
        // A narrower spread keeps clear of the span's edges, still centred.
        let (a, b) = (strand_ends(&r, 0, 4, 0.5), strand_ends(&r, 3, 4, 0.5));
        assert!((a.0 - 13.125).abs() < 1e-4 && (b.0 - 16.875).abs() < 1e-4);
        assert_eq!(squeeze((10.0, 30.0), 20.0, 0.5), (15.0, 25.0));
    }

    #[test]
    fn centre_line_runs_end_to_end() {
        assert_eq!(along(0.0, 10.0, 100.0, 50.0, 0.0), (0.0, 10.0));
        let (x, y) = along(0.0, 10.0, 100.0, 50.0, 1.0);
        assert!((x - 100.0).abs() < 1e-3 && (y - 50.0).abs() < 1e-3);
        let (x, y) = along(0.0, 10.0, 100.0, 50.0, 0.5);
        assert!((x - 50.0).abs() < 1e-3 && (y - 30.0).abs() < 1e-3);
    }

    #[test]
    fn labels_never_overlap_and_the_biggest_win() {
        let placed = fit_labels(&[10.0, 12.0, 14.0], &[1.0, 1.0, 1.0], 10.0, 0.0, 100.0);
        let ys: Vec<f32> = placed.iter().map(|y| y.unwrap()).collect();
        assert!(ys[1] - ys[0] >= 10.0 && ys[2] - ys[1] >= 10.0);
        // Room for two: the two biggest keep their labels, in order.
        let placed = fit_labels(&[10.0, 20.0, 30.0], &[5.0, 1.0, 9.0], 12.0, 0.0, 30.0);
        assert!(placed[0].is_some() && placed[1].is_none() && placed[2].is_some());
        assert!(placed[2].unwrap() <= 30.0 - 6.0 && placed[0].unwrap() >= 6.0);
    }

    #[test]
    fn ramp_colours_run_from_first_to_last() {
        let stops: [Hsla; 3] = [rgb(0xff0000).into(), rgb(0x00ff00).into(), rgb(0x0000ff).into()];
        let red = ramp_at(&stops, 0.0).to_rgb();
        assert!((red.r - 1.0).abs() < 1e-3 && red.g.abs() < 1e-3);
        let blue = ramp_at(&stops, 1.0).to_rgb();
        assert!((blue.b - 1.0).abs() < 1e-3 && blue.r.abs() < 1e-3);
        let mid = ramp_at(&stops, 0.25).to_rgb();
        assert!((mid.r - 0.5).abs() < 0.01 && (mid.g - 0.5).abs() < 0.01);
        // Few nodes take the stops in turn; many spread end to end.
        assert!((colors(&stops, 2)[1].to_rgb().g - 1.0).abs() < 1e-3);
        let many = colors(&stops, 7);
        assert!((many[6].to_rgb().b - 1.0).abs() < 1e-3);
    }
}
