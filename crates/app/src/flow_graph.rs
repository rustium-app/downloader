//! What the Flow tab draws, built from a download's details: for web downloads, networks,
//! the connections on them and the file; for torrents, the busiest peers, the pieces they
//! fill and the files, with what goes back out to peers as a second, mirrored graph.

use gpui_kit::Hsla;
use rustium_engine::{ConnectionFlow, DownloadDetails, DownloadSnapshot, NetworkInfo, PeerFlow};

use crate::sankey::{self, Graph, Link, Node};
use crate::{format, palette};

/// Height of the picture.
pub const CHART_H: f32 = 146.;
/// Torrents: the share of the height for what arrives, and the space around the axis.
const DOWN_SHARE: f32 = 0.64;
pub const AXIS_GAP: f32 = 10.;
/// Height of the line that says nothing was sent yet.
const NOTE_H: f32 = 16.;
/// Peers drawn one by one before the rest join "other peers".
const TOP_PEERS: usize = 5;
const TOP_UPLOAD_PEERS: usize = 3;
/// Connections drawn one by one before the rest join one group.
const MAX_CONNECTIONS: usize = 10;

/// One band of the picture: a graph laid out in its own strip.
#[derive(Clone)]
pub struct Region {
    pub graph: Graph,
    pub top: f32,
    pub height: f32,
    /// Bytes move right to left here (what is sent to peers).
    pub reverse: bool,
    /// Said in place of the graph when it carries nothing yet.
    pub note: Option<String>,
}

/// A column's caption: its name, a key figure and a few words after it.
pub type Caption = (String, String, String);

pub struct Flow {
    pub captions: [Caption; 3],
    pub regions: Vec<Region>,
}

/// One node of peers: a single peer, the peers running one program, or the rest together.
#[derive(Debug, Clone, PartialEq)]
struct PeerGroup {
    name: String,
    peers: usize,
    bytes: u64,
    bps: u64,
}

fn node(name: impl Into<String>, figure: String, color: Hsla) -> Node {
    Node { name: name.into(), figure, color }
}

fn link(from: usize, to: usize, value: u64, activity: f32, color: Hsla) -> Link {
    Link { from, to, value: value as f64, activity, color, across: None }
}

fn share(part: u64, whole: u64) -> f32 {
    if whole == 0 { 0.0 } else { part as f32 / whole as f32 }
}

/// The file's caption: "62%" and "of 1.50 GB", or what has arrived when the size is unknown.
fn file_caption(name: String, d: &DownloadSnapshot) -> Caption {
    match d.total.filter(|t| *t > 0) {
        Some(t) => (
            name,
            crate::format::percent((d.downloaded as f64 / t as f64 * 100.0).min(100.0)),
            t!("flow-caption-of-size", size = format::bytes(t)),
        ),
        None => (name, format::bytes(d.downloaded), String::new()),
    }
}

/// "qBittorrent 4.6.2" from "qBittorrent/4.6.2"; a peer that does not say shows its address.
fn peer_name(p: &PeerFlow) -> String {
    match p.client.as_deref() {
        Some(c) => c.replace('/', " "),
        None => p.addr.rsplit_once(':').map(|(ip, _)| ip).unwrap_or(&p.addr).trim_matches(['[', ']']).to_string(),
    }
}

/// "qBittorrent" from "qBittorrent/5.2.4", "Transmission" from "Transmission 4.1.4": the
/// program without its version.
fn client_family(client: &str) -> String {
    let version = |w: &&str| w.starts_with(|c: char| c.is_ascii_digit()) || (w.starts_with('v') && w[1..].starts_with(|c: char| c.is_ascii_digit()));
    let words: Vec<&str> = client.split(['/', ' ']).filter(|w| !w.is_empty()).take_while(|w| !version(w)).collect();
    if words.is_empty() { client.trim().to_string() } else { words.join(" ") }
}

/// Peers as nodes, busiest first by `key` (bytes, speed). A small swarm shows each peer; a
/// bigger one groups peers by the program they run: the `top` busiest programs on their own,
/// everyone else (and peers that do not say) together.
fn group_peers(peers: &[PeerFlow], top: usize, key: impl Fn(&PeerFlow) -> (u64, u64)) -> Vec<PeerGroup> {
    let mut busy: Vec<&PeerFlow> = peers.iter().filter(|p| key(p).0 > 0).collect();
    busy.sort_by(|a, b| key(b).0.cmp(&key(a).0).then_with(|| a.addr.cmp(&b.addr)));
    if busy.len() <= top + 1 {
        return busy.iter().map(|p| PeerGroup { name: peer_name(p), peers: 1, bytes: key(p).0, bps: key(p).1 }).collect();
    }
    let mut groups: Vec<PeerGroup> = Vec::new();
    let mut rest = PeerGroup { name: t!("flow-other-peers"), peers: 0, bytes: 0, bps: 0 };
    for p in busy {
        let (bytes, bps) = key(p);
        let family = p.client.as_deref().map(client_family);
        let group = match family {
            Some(f) => match groups.iter().position(|g| g.name == f) {
                Some(i) => &mut groups[i],
                None => {
                    groups.push(PeerGroup { name: f, peers: 0, bytes: 0, bps: 0 });
                    groups.last_mut().expect("just pushed")
                }
            },
            None => &mut rest,
        };
        (group.peers, group.bytes, group.bps) = (group.peers + 1, group.bytes + bytes, group.bps + bps);
    }
    groups.sort_by(|a, b| b.bytes.cmp(&a.bytes).then_with(|| a.name.cmp(&b.name)));
    for g in groups.split_off(groups.len().min(top)) {
        (rest.peers, rest.bytes, rest.bps) = (rest.peers + g.peers, rest.bytes + g.bytes, rest.bps + g.bps);
    }
    if rest.peers > 0 {
        groups.push(rest);
    }
    groups
}

/// A speed while data moves, else the bytes carried.
fn figure(running: bool, bps: u64, bytes: u64) -> String {
    if running { format::speed(bps) } else { format::bytes(bytes) }
}

pub fn web_flow(d: &DownloadSnapshot, x: &DownloadDetails, networks: &[NetworkInfo], running: bool) -> Option<Flow> {
    let conns: Vec<&ConnectionFlow> = x.connections.iter().filter(|c| c.bytes > 0).collect();
    let total: u64 = conns.iter().map(|c| c.bytes).sum();
    if total == 0 {
        return None;
    }
    let any_open = conns.iter().any(|c| c.open);
    // One node per open connection (or, at rest, per connection the last run used); the
    // rest together.
    let (mut solo, mut rest): (Vec<&ConnectionFlow>, Vec<&ConnectionFlow>) =
        conns.iter().copied().partition(|c| c.open || !any_open);
    if solo.len() > MAX_CONNECTIONS {
        rest.extend(solo.split_off(MAX_CONNECTIONS - 1));
    }
    #[allow(clippy::type_complexity)]
    let mut mids: Vec<(String, u64, u64, Vec<(&rustium_engine::NetworkId, u64)>)> = solo
        .iter()
        .map(|c| (t!("flow-connection", number = c.number), c.bytes, c.speed_bps, vec![(&c.network, c.bytes)]))
        .collect();
    if !rest.is_empty() {
        let name = if any_open { t!("flow-earlier-connections") } else { t!("flow-other-connections") };
        let nets = rest.iter().map(|c| (&c.network, c.bytes)).collect();
        mids.push((name, rest.iter().map(|c| c.bytes).sum(), rest.iter().map(|c| c.speed_bps).sum(), nets));
    }
    let mut nets: Vec<&rustium_engine::NetworkId> = Vec::new();
    for (_, _, _, on) in &mids {
        for (n, _) in on {
            if !nets.contains(n) {
                nets.push(*n);
            }
        }
    }
    let colors = sankey::colors(&palette::download_ramp(), mids.len());
    let bps: u64 = mids.iter().map(|m| m.2).sum();
    let (mut first, mut second) = (Vec::new(), Vec::new());
    for (i, (_, bytes, speed, on)) in mids.iter().enumerate() {
        let act = if running { share(*speed, bps) } else { 0.0 };
        for (n, b) in on {
            let from = nets.iter().position(|m| m == n).unwrap_or(0);
            first.push(link(from, i, *b, act, colors[i]));
        }
        second.push(link(i, 0, *bytes, act, colors[i]));
    }
    let left: Vec<Node> = nets
        .iter()
        .map(|id| {
            let name = networks.iter().find(|n| &n.id == *id).map(|n| n.name.clone()).unwrap_or_else(|| id.0.clone());
            let on = conns.iter().filter(|c| &c.network == *id);
            let (bytes, speed) = on.fold((0u64, 0u64), |(b, s), c| (b + c.bytes, s + c.speed_bps));
            node(name, figure(running, speed, bytes), palette::lavender())
        })
        .collect();
    let middle: Vec<Node> =
        mids.iter().zip(&colors).map(|((name, bytes, speed, _), c)| node(name.clone(), figure(running, *speed, *bytes), *c)).collect();
    let file = node(d.file_name.clone(), String::new(), palette::lavender());
    let open = x.connections.iter().filter(|c| c.open).count();
    Some(Flow {
        captions: [
            (t!("flow-caption-networks"), nets.len().to_string(), String::new()),
            if running {
                (t!("flow-caption-connections"), open.to_string(), t!("flow-caption-open", count = open))
            } else {
                let used = x.connections.len();
                (t!("flow-caption-connections"), used.to_string(), t!("flow-caption-used", count = used))
            },
            file_caption(t!("flow-caption-file"), d),
        ],
        regions: vec![Region {
            graph: Graph { columns: vec![left, middle, vec![file]], links: vec![first, second] },
            top: 0.,
            height: CHART_H,
            reverse: false,
            note: None,
        }],
    })
}

/// Peers, the pieces they fill, the files: one direction of a torrent's traffic.
fn torrent_graph(groups: &[PeerGroup], ramp: [Hsla; 5], running: bool, hub: Node, right: Vec<(Node, u64)>) -> Graph {
    let colors = sankey::colors(&ramp, groups.len());
    let total: u64 = groups.iter().map(|g| g.bytes).sum();
    let bps: u64 = groups.iter().map(|g| g.bps).sum();
    // A group of several peers says how many after its figure.
    let label = |g: &PeerGroup| {
        let shown = figure(running, g.bps, g.bytes);
        if g.peers > 1 { t!("flow-peer-group", figure = shown, count = g.peers) } else { shown }
    };
    let left: Vec<Node> = groups.iter().zip(&colors).map(|(g, c)| node(g.name.clone(), label(g), *c)).collect();
    let first: Vec<Link> = groups.iter().enumerate().map(|(i, g)| link(i, 0, g.bytes, if running { share(g.bps, bps) } else { 0.0 }, colors[i])).collect();
    // What reaches each file, scaled so the hub passes on what it took in.
    let weight: u64 = right.iter().map(|(_, w)| *w).sum::<u64>().max(1);
    let file_colors = sankey::colors(&ramp, right.len());
    let second: Vec<Link> = right
        .iter()
        .enumerate()
        .map(|(i, (_, w))| {
            let value = (total as f64 * *w as f64 / weight as f64) as u64;
            let mut l = link(0, i, value, if running && bps > 0 { share(*w, weight) } else { 0.0 }, file_colors[i]);
            if right.len() == 1 {
                // One file takes every peer's bytes: the whole ramp, top to bottom.
                (l.color, l.across) = (ramp[0], Some(ramp[4]));
            }
            l
        })
        .collect();
    Graph { columns: vec![left, vec![hub], right.into_iter().map(|(n, _)| n).collect()], links: vec![first, second] }
}

pub fn torrent_flow(d: &DownloadSnapshot, x: &DownloadDetails, running: bool) -> Option<Flow> {
    let down = group_peers(&x.peer_flow, TOP_PEERS, |p| (p.down_bytes, p.down_bps));
    let up = group_peers(&x.peer_flow, TOP_UPLOAD_PEERS, |p| (p.up_bytes, p.up_bps));
    if down.is_empty() && up.is_empty() {
        return None;
    }
    let pieces: Caption = match (x.pieces, d.total.filter(|t| *t > 0)) {
        (Some(n), Some(t)) => {
            let have = ((d.downloaded as f64 / t as f64) * n as f64).round().min(n as f64) as u64;
            (t!("flow-caption-pieces"), have.to_string(), t!("flow-caption-of-pieces", total = n))
        }
        _ => (t!("flow-caption-pieces"), String::new(), String::new()),
    };
    let lavender = palette::lavender();
    // The files that received data, biggest first; the rest together.
    let mut files: Vec<(Node, u64)> = Vec::new();
    if x.files.len() > 1 {
        let mut got: Vec<_> = x.files.iter().filter(|f| f.done > 0).collect();
        got.sort_by_key(|f| std::cmp::Reverse(f.done));
        let pct = |done: u64, size: u64| crate::format::percent(share(done, size.max(1)) * 100.0);
        for f in got.iter().take(3) {
            let name = f.name.rsplit('/').next().unwrap_or(&f.name).to_string();
            files.push((node(name, pct(f.done, f.size), lavender), f.done));
        }
        let rest = &got[got.len().min(3)..];
        if !rest.is_empty() {
            let (done, size) = rest.iter().fold((0, 0), |(a, b), f| (a + f.done, b + f.size));
            files.push((node(t!("flow-other-files", count = rest.len()), pct(done, size), lavender), done));
        }
    }
    if files.is_empty() {
        files.push((node(d.file_name.clone(), String::new(), lavender), 1));
    }
    let sent: u64 = up.iter().map(|g| g.bytes).sum();
    let sending: u64 = up.iter().map(|g| g.bps).sum();
    // While nothing goes out, what arrives takes nearly all the height.
    let down_h = if up.is_empty() && !down.is_empty() { CHART_H - AXIS_GAP - NOTE_H } else { (CHART_H - AXIS_GAP) * DOWN_SHARE };
    let hub = node(t!("flow-pieces"), String::new(), lavender);
    let out_hub = node(t!("flow-pieces"), format::bytes(sent), lavender);
    let out_file = node(if running { t!("flow-sending") } else { t!("flow-sent") }, figure(running, sending, sent), lavender);
    let peers_caption: Caption = if running {
        (t!("flow-caption-peers"), x.peers.to_string(), t!("flow-caption-connected", count = x.peers))
    } else {
        let sent_data = down.iter().map(|g| g.peers).sum::<usize>();
        (t!("flow-caption-peers"), sent_data.to_string(), t!("flow-caption-sent-data", count = sent_data))
    };
    Some(Flow {
        captions: [
            peers_caption,
            pieces,
            file_caption(if x.files.len() > 1 { t!("flow-caption-files") } else { t!("flow-caption-file") }, d),
        ],
        regions: vec![
            Region {
                graph: torrent_graph(&down, palette::download_ramp(), running, hub, files),
                top: 0.,
                height: down_h,
                reverse: false,
                note: down.is_empty().then(|| t!("flow-nothing-received")),
            },
            Region {
                graph: torrent_graph(&up, palette::upload_ramp(), running, out_hub, vec![(out_file, 1)]),
                top: down_h + AXIS_GAP,
                height: CHART_H - down_h - AXIS_GAP,
                reverse: true,
                note: up.is_empty().then(|| t!("flow-nothing-sent")),
            },
        ],
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn peer(addr: &str, client: Option<&str>, down: u64, up: u64) -> PeerFlow {
        PeerFlow { addr: addr.into(), client: client.map(Into::into), down_bytes: down, up_bytes: up, down_bps: down / 10, up_bps: up / 10 }
    }

    #[test]
    fn a_small_swarm_shows_each_peer() {
        let peers: Vec<PeerFlow> = (1..=4u64).map(|i| peer(&format!("10.0.0.{i}:6881"), None, i * 100, 0)).collect();
        let g = group_peers(&peers, 3, |p| (p.down_bytes, p.down_bps));
        let names: Vec<&str> = g.iter().map(|g| g.name.as_str()).collect();
        assert_eq!(names, vec!["10.0.0.4", "10.0.0.3", "10.0.0.2", "10.0.0.1"]);
        // Peers that sent nothing are left out.
        assert!(group_peers(&peers, 3, |p| (p.up_bytes, p.up_bps)).is_empty());
    }

    #[test]
    fn a_big_swarm_groups_peers_by_program() {
        let mut peers = Vec::new();
        for i in 0..6u64 {
            peers.push(peer(&format!("10.0.1.{i}:1"), Some(&format!("qBittorrent/5.{i}.1")), 1000, 0));
        }
        for i in 0..3u64 {
            peers.push(peer(&format!("10.0.2.{i}:1"), Some("Transmission 4.1.4"), 500, 0));
        }
        peers.push(peer("10.0.3.1:1", Some("Deluge 2.1.1"), 300, 0));
        peers.push(peer("10.0.3.2:1", Some("rqbit 8.0"), 200, 0));
        peers.push(peer("10.0.3.3:1", None, 50, 0));
        let g = group_peers(&peers, 2, |p| (p.down_bytes, p.down_bps));
        let got: Vec<(&str, usize, u64)> = g.iter().map(|g| (g.name.as_str(), g.peers, g.bytes)).collect();
        assert_eq!(got, vec![("qBittorrent", 6, 6000), ("Transmission", 3, 1500), ("Other peers", 3, 550)]);
    }

    #[test]
    fn program_names_lose_their_versions() {
        assert_eq!(client_family("qBittorrent/5.2.4"), "qBittorrent");
        assert_eq!(client_family("Transmission 4.1.4"), "Transmission");
        assert_eq!(client_family("libTorrent (Rakshasa) 0.16.0"), "libTorrent (Rakshasa)");
        assert_eq!(client_family("Tixati v3.35"), "Tixati");
        assert_eq!(client_family("3.0"), "3.0");
    }

    #[test]
    fn peers_show_their_program_or_address() {
        assert_eq!(peer_name(&peer("1.2.3.4:51413", Some("qBittorrent/4.6.2"), 1, 0)), "qBittorrent 4.6.2");
        assert_eq!(peer_name(&peer("1.2.3.4:51413", None, 1, 0)), "1.2.3.4");
        assert_eq!(peer_name(&peer("[2001:db8::1]:6881", None, 1, 0)), "2001:db8::1");
    }
}
