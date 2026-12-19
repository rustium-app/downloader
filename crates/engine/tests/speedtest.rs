//! The speed test against a local stand-in for the speed test server: each network alone,
//! then all of them together; one network alone; stopping.

mod common;

use axum::body::Bytes;
use axum::extract::{DefaultBodyLimit, Query};
use axum::routing::{get, post};
use axum::Router;
use common::*;
use std::collections::HashMap;
use std::time::{Duration, Instant};
use rustium_engine::{Engine, NetworkId, NetworkKind, SpeedPlan, SpeedTarget, SpeedTestState};

/// Answers `/__down?bytes=N` with N bytes (at most 4 MB) and takes any `POST /__up`.
fn speed_server() -> String {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("bind speed server");
    listener.set_nonblocking(true).unwrap();
    let addr = listener.local_addr().unwrap();
    std::thread::spawn(move || {
        let rt = tokio::runtime::Builder::new_multi_thread().worker_threads(2).enable_all().build().unwrap();
        rt.block_on(async move {
            let listener = tokio::net::TcpListener::from_std(listener).unwrap();
            let router = Router::new()
                .route(
                    "/__down",
                    get(|Query(q): Query<HashMap<String, String>>| async move {
                        let n = q.get("bytes").and_then(|b| b.parse::<usize>().ok()).unwrap_or(0).min(4 << 20);
                        Bytes::from(vec![7u8; n])
                    }),
                )
                .route("/__up", post(|body: Bytes| async move { body.len().to_string() }))
                .layer(DefaultBodyLimit::disable());
            axum::serve(listener, router).await.unwrap();
        });
    });
    format!("http://{addr}")
}

fn engine(dirs: &TestDirs) -> Engine {
    let mut wifi = network("wifi", "127.0.0.1");
    wifi.kind = NetworkKind::WiFi;
    let mut cable = network("cable", "127.0.0.1");
    cable.kind = NetworkKind::Ethernet;
    cable.enabled = false;
    Engine::with_networks(dirs.config(4), vec![cable, wifi]).unwrap()
}

fn plan(server: &str, mut plan: SpeedPlan) -> SpeedPlan {
    plan.server = server.into();
    plan.seconds = (1.6, 1.2);
    plan
}

fn wait(test: &rustium_engine::SpeedTest, secs: u64) -> SpeedTestState {
    let until = Instant::now() + Duration::from_secs(secs);
    while test.running() {
        assert!(Instant::now() < until, "the speed test did not finish: {:?}", test.state());
        std::thread::sleep(Duration::from_millis(50));
    }
    test.state()
}

#[test]
fn every_network_alone_then_all_together() {
    let server = speed_server();
    let dirs = TestDirs::new("speedtest-all");
    let engine = engine(&dirs);
    assert_eq!(engine.speed_test_networks().len(), 2, "a network that is switched off is tested too");

    let test = engine.start_speed_test(plan(&server, SpeedPlan::every_network()));
    let state = wait(&test, 60);
    assert_eq!(state.error, None);
    let targets: Vec<&SpeedTarget> = state.results.iter().map(|r| &r.target).collect();
    assert_eq!(
        targets,
        [&SpeedTarget::Network(NetworkId("wifi".into())), &SpeedTarget::Network(NetworkId("cable".into())), &SpeedTarget::Together],
        "Wi-Fi first, then Ethernet, then both together"
    );
    for r in &state.results[..2] {
        assert!(!r.failed, "{} reached the server", r.name);
        assert!(r.ping_ms.is_some_and(|ms| ms >= 1), "{} has a ping", r.name);
        assert!(r.down_bps.is_some_and(|b| b > 0), "{} has a download speed", r.name);
        assert!(r.up_bps.is_some_and(|b| b > 0), "{} has an upload speed", r.name);
        assert!(!r.samples.is_empty(), "{} has a speed graph", r.name);
    }
    let together = &state.results[2];
    assert_eq!(together.kind, None);
    assert!(together.down_bps.is_some_and(|b| b > 0));
    assert_eq!(together.up_bps, None, "all together is measured downloading only");
    assert!(state.now.is_none() && state.live_bps == 0);
}

#[test]
fn one_network_alone() {
    let server = speed_server();
    let dirs = TestDirs::new("speedtest-one");
    let engine = engine(&dirs);
    let test = engine.start_speed_test(plan(&server, SpeedPlan::one(NetworkId("cable".into()))));
    let state = wait(&test, 30);
    assert_eq!(state.results.len(), 1);
    assert_eq!(state.results[0].name, "cable");
    assert!(state.results[0].down_bps.is_some());
}

#[test]
fn a_server_that_does_not_answer_is_said_plainly() {
    // Nothing listens on this port.
    let closed = std::net::TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap();
    let dirs = TestDirs::new("speedtest-down");
    let engine = engine(&dirs);
    let test = engine.start_speed_test(plan(&format!("http://{closed}"), SpeedPlan::every_network()));
    let state = wait(&test, 60);
    assert!(state.results.iter().all(|r| r.failed));
    assert!(state.error.is_some());
}

#[test]
fn stopping_ends_the_test() {
    let server = speed_server();
    let dirs = TestDirs::new("speedtest-stop");
    let engine = engine(&dirs);
    let mut long = plan(&server, SpeedPlan::every_network());
    long.seconds = (30.0, 30.0);
    let test = engine.start_speed_test(long);
    std::thread::sleep(Duration::from_millis(1500));
    test.stop();
    let state = wait(&test, 10);
    assert!(state.results.iter().all(|r| r.up_bps.is_none()), "nothing after the stop");
}
