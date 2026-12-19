//! "Never slower than one connection": the engine against one plain connection (as curl
//! makes) on a local server that behaves like awkward real servers and networks
//! (common/hostile.rs). Each case fetches the same file both ways and compares the times.

mod common;

use common::hostile::{plain_get, Hostile, Rules};
use common::*;
use std::net::IpAddr;
use std::time::{Duration, Instant};
use rustium_engine::{DownloadState, Engine, NetworkId};

const K: u64 = 1024;
const M: u64 = 1024 * 1024;

fn a() -> IpAddr {
    "127.0.0.1".parse().unwrap()
}

fn b() -> IpAddr {
    "127.0.0.2".parse().unwrap()
}

struct Run {
    secs: f64,
    most: u32,
    shares: Vec<(String, u64)>,
}

/// Fetches `name` with the engine (4 connections per network at most), on 127.0.0.1 and,
/// with `two`, 127.0.0.2. Checks the file.
fn engine_get(server: &Hostile, name: &str, two: bool, tag: &str) -> Run {
    let dirs = TestDirs::new(tag);
    let mut nets = vec![network("a", "127.0.0.1")];
    if two {
        nets.push(network("b", "127.0.0.2"));
    }
    let engine = Engine::with_networks(dirs.config(4), nets).unwrap();
    let started = Instant::now();
    let id = engine.add(&server.url(name)).unwrap();
    let most = std::cell::Cell::new(0);
    let done = wait_for(&engine, id, 120, |s| {
        most.set(most.get().max(s.connections));
        s.state == DownloadState::Completed
    });
    let most = most.get();
    let secs = started.elapsed().as_secs_f64();
    assert_eq!(sha256_file(&done.path), sha256(server.data()), "the file arrived whole");
    let shares = done.per_network.iter().map(|s| (s.network.0.clone(), s.bytes)).collect();
    Run { secs, most, shares }
}

fn one_connection(server: &Hostile, name: &str) -> f64 {
    let (bytes, secs) = plain_get(&server.url(name), a(), Duration::from_secs(120)).expect("one connection got the file");
    assert_eq!(bytes as usize, server.data().len());
    secs
}

/// The engine took no longer than one connection, give or take `slack` seconds (the engine
/// asks what the file is before it starts, and the server's pace is not exact).
fn not_slower(engine: f64, plain: f64, slack: f64, case: &str) {
    assert!(engine <= plain * 1.1 + slack, "{case}: engine {engine:.1} s, one connection {plain:.1} s");
}

fn server(size: u64, rules: Rules) -> Hostile {
    let s = Hostile::start(seeded_data(size as usize, size));
    s.set_rules(rules);
    s
}

#[test]
fn a_capped_client_gets_what_one_connection_gets() {
    let s = server(8 * M, Rules { client_rate: 2 * M, ..Default::default() });
    let plain = one_connection(&s, "cap.bin");
    s.reset();
    let run = engine_get(&s, "cap.bin", false, "st-cap");
    not_slower(run.secs, plain, 1.0, "2 MB/s per client");
}

#[test]
fn more_connections_while_they_help() {
    let s = server(8 * M, Rules { conn_rate: M, ..Default::default() });
    let plain = one_connection(&s, "conn.bin");
    s.reset();
    let run = engine_get(&s, "conn.bin", false, "st-conn");
    assert!(run.most >= 3, "grew past two connections: {}", run.most);
    assert!(run.secs * 1.6 < plain, "much faster: engine {:.1} s, one connection {plain:.1} s", run.secs);
}

#[test]
fn backs_off_when_the_server_says_too_many() {
    let s = server(6 * M, Rules { conn_rate: 512 * K, max_conns: 2, busy_status: 503, ..Default::default() });
    let plain = one_connection(&s, "busy.bin");
    s.reset();
    let run = engine_get(&s, "busy.bin", false, "st-busy");
    let refused = s.counts(a()).refused;
    assert!(refused >= 1, "the server did turn connections away");
    assert!(refused <= 4, "turned away {refused} times: it kept asking");
    assert!(run.secs * 1.5 < plain, "two connections beat one: engine {:.1} s, one {plain:.1} s", run.secs);
}

#[test]
fn far_away_server_with_a_strict_limit() {
    // 200 to 300 ms away, 1.25 MB/s per client (a 10 Mbit/s line), 503 past two at once.
    let s = server(
        6 * M,
        Rules {
            latency_ms: (200, 300),
            client_rate: 1_250_000,
            max_conns: 2,
            busy_status: 503,
            ..Default::default()
        },
    );
    let plain = one_connection(&s, "far.bin");
    s.reset();
    let run = engine_get(&s, "far.bin", false, "st-far");
    not_slower(run.secs, plain, 1.5, "far and strict");
}

#[test]
fn no_ranges_means_one_connection() {
    let s = server(6 * M, Rules { client_rate: 2 * M, no_ranges: true, ..Default::default() });
    let plain = one_connection(&s, "plain.bin");
    s.reset();
    let run = engine_get(&s, "plain.bin", false, "st-norange");
    assert_eq!(run.most, 1);
    not_slower(run.secs, plain, 1.0, "no ranges");
}

#[test]
fn a_slow_second_network_is_left_out() {
    let s = server(8 * M, Rules { client_rate: 2 * M, ..Default::default() });
    s.set_rules_for(b(), Rules { conn_rate: 16 * K, ..Default::default() });
    let plain = one_connection(&s, "slow.bin");
    s.reset();
    let run = engine_get(&s, "slow.bin", true, "st-slownet");
    not_slower(run.secs, plain, 1.5, "a far slower second network");
    let b_bytes = run.shares.iter().find(|(n, _)| n == "b").map_or(0, |(_, b)| *b);
    assert!(b_bytes < M, "the slow network carried little: {b_bytes}");
}

#[test]
fn a_dead_second_network_is_left_out() {
    let s = server(8 * M, Rules { client_rate: 2 * M, ..Default::default() });
    s.set_rules_for(b(), Rules { dead: true, ..Default::default() });
    let plain = one_connection(&s, "dead.bin");
    s.reset();
    let run = engine_get(&s, "dead.bin", true, "st-deadnet");
    not_slower(run.secs, plain, 1.5, "a second network that never answers");
}

#[test]
fn a_dead_first_network_does_not_hold_up_the_start() {
    // The best network leads nowhere; the other one works. The download still starts within
    // a few seconds, on the one that answered.
    let s = server(4 * M, Rules { client_rate: 2 * M, ..Default::default() });
    s.set_rules(Rules { dead: true, ..Default::default() });
    s.set_rules_for(b(), Rules { client_rate: 2 * M, ..Default::default() });
    let dirs = TestDirs::new("st-deadfirst");
    let engine =
        Engine::with_networks(dirs.config(4), vec![network("a", "127.0.0.1"), network("b", "127.0.0.2")]).unwrap();
    let started = Instant::now();
    let id = engine.add(&s.url("first.bin")).unwrap();
    let done = wait_for(&engine, id, 60, completed);
    assert_eq!(sha256_file(&done.path), sha256(s.data()));
    // About 2 s at the cap, plus the 2 s before the second network is asked.
    assert!(started.elapsed() < Duration::from_secs(8), "took {:?}", started.elapsed());
    let b_bytes = done.per_network.iter().find(|p| p.network == NetworkId("b".into())).map_or(0, |p| p.bytes);
    assert_eq!(b_bytes, 4 * M, "all of it came over the working network");
}

#[test]
fn a_stuck_connection_is_taken_over() {
    // Every response stops for good after 1 MB: one plain connection never finishes; the
    // engine hands the rest of each stuck request to a new one.
    let s = server(
        6 * M,
        Rules { client_rate: 2 * M, stall_after: M, stall_for: None, stall_every: 1, ..Default::default() },
    );
    assert!(plain_get(&s.url("stuck.bin"), a(), Duration::from_secs(5)).is_none(), "one connection hangs");
    s.reset();
    let run = engine_get(&s, "stuck.bin", false, "st-stuck");
    // 3 s at the cap, plus about 3 s per stuck request before it is taken over.
    assert!(run.secs < 40.0, "took {:.1} s", run.secs);
}

#[test]
fn a_pause_in_the_stream_costs_no_more_than_for_one_connection() {
    let s = server(
        6 * M,
        Rules {
            client_rate: 2 * M,
            stall_after: 2 * M,
            stall_for: Some(Duration::from_secs(4)),
            stall_every: 1,
            ..Default::default()
        },
    );
    let plain = one_connection(&s, "pause.bin");
    s.reset();
    let run = engine_get(&s, "pause.bin", false, "st-pause");
    not_slower(run.secs, plain, 1.5, "a 4 s pause in every response");
}
