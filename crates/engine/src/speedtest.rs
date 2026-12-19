//! The speed test: how fast each network is on its own (ping, download, upload), then every
//! network at once, the way Rustium downloads. Every connection is pinned to one network, as a
//! download's are. The test files come from Cloudflare's public speed test
//! (speed.cloudflare.com), the same servers the phone app measures against.

use crate::lock;
use crate::net::connector::{build_client, build_client_for, HttpClient};
use crate::net::Binding;
use crate::types::{NetworkId, NetworkInfo, NetworkKind};
use bytes::Bytes;
use http::header::{CONTENT_TYPE, USER_AGENT};
use http::Request;
use http_body_util::{BodyExt, Empty};
use hyper::body::{Body, Frame, SizeHint};
use std::convert::Infallible;
use std::pin::Pin;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::task::{Context, Poll};
use std::time::{Duration, Instant};
use tokio::task::JoinSet;
use tokio_util::sync::CancellationToken;

/// Where the test files come from.
pub const SERVER: &str = "https://speed.cloudflare.com";
const AGENT: &str = concat!("RustiumDownloader/", env!("CARGO_PKG_VERSION"), " speed test");
const DOWN_CONNECTIONS: usize = 6;
const UP_CONNECTIONS: usize = 4;
/// Bytes asked for in one download request, and sent in one upload request.
const DOWN_REQUEST: u64 = 25_000_000;
const UP_REQUEST: u64 = 4 * 1024 * 1024;
const CHUNK: usize = 64 * 1024;
const PINGS: usize = 5;
/// The first request also asks whether this network reaches the internet at all; one that
/// does not answer by then is left out at once, never measured for ever.
const PROBE_TIMEOUT: Duration = Duration::from_secs(4);
const PING_TIMEOUT: Duration = Duration::from_secs(3);
const SAMPLE: Duration = Duration::from_millis(250);
/// The first second (connections opening, buffers filling) is left out of a result.
const RAMP: Duration = Duration::from_secs(1);
const MB: u64 = 1_000_000;
/// Mobile data is not free. A tethered phone's own download test stops after this much...
const PHONE_DOWN_CAP: u64 = 120 * MB;
/// ...its upload test after this much...
const PHONE_UP_CAP: u64 = 30 * MB;
/// ...and every network together after this much, when a phone is one of them.
const TOGETHER_CAP: u64 = 100 * MB;
/// The most one test takes from a mobile data plan, in MB.
pub const PHONE_PLAN_MB: u64 = (PHONE_DOWN_CAP + PHONE_UP_CAP + TOGETHER_CAP) / MB;

/// What one result measured.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SpeedTarget {
    Network(NetworkId),
    /// Every tested network at once.
    Together,
}

/// What the test is doing now.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SpeedStage {
    Ping,
    Download,
    Upload,
}

/// One network's result, or all of them together.
#[derive(Clone, Debug)]
pub struct SpeedResult {
    pub target: SpeedTarget,
    pub name: String,
    /// None for all networks together.
    pub kind: Option<NetworkKind>,
    pub ping_ms: Option<u32>,
    /// Bytes per second.
    pub down_bps: Option<u64>,
    pub up_bps: Option<u64>,
    /// The download speed every quarter second while it was measured, bytes per second.
    pub samples: Vec<u64>,
    /// The network did not reach the test server.
    pub failed: bool,
}

impl SpeedResult {
    fn new(target: SpeedTarget, name: String, kind: Option<NetworkKind>) -> Self {
        Self { target, name, kind, ping_ms: None, down_bps: None, up_bps: None, samples: Vec::new(), failed: false }
    }
}

/// Everything the test has found so far.
#[derive(Clone, Debug, Default)]
pub struct SpeedTestState {
    /// Each network in the order they are measured, then "All together".
    pub results: Vec<SpeedResult>,
    /// The result being measured and how.
    pub now: Option<(usize, SpeedStage)>,
    /// The speed right now, bytes per second.
    pub live_bps: u64,
    /// How far the current stage is, 0 to 1.
    pub stage_done: f32,
    pub finished: bool,
    /// Why nothing could be measured.
    pub error: Option<String>,
}

/// Which networks to test and how.
#[derive(Clone, Debug)]
pub struct SpeedPlan {
    /// The networks to test; empty tests every detected one, switched on or not.
    pub networks: Vec<NetworkId>,
    /// After each network alone, all of them at once (with two or more).
    pub together: bool,
    pub upload: bool,
    /// Test hook: another server answering `/__down?bytes=N` and `POST /__up`.
    #[doc(hidden)]
    pub server: String,
    /// Test hook: seconds each download and upload stage lasts.
    #[doc(hidden)]
    pub seconds: (f32, f32),
    /// Test hook: the most bytes any one stage moves, on every network.
    #[doc(hidden)]
    pub most_bytes: Option<u64>,
}

impl SpeedPlan {
    /// Every network alone, then all of them together.
    pub fn every_network() -> Self {
        Self { networks: Vec::new(), together: true, upload: true, server: SERVER.into(), seconds: (8.0, 6.0), most_bytes: None }
    }

    /// One network alone.
    pub fn one(id: NetworkId) -> Self {
        Self { networks: vec![id], together: false, ..Self::every_network() }
    }
}

/// A running (or finished) speed test. Dropping it stops the test.
pub struct SpeedTest {
    state: Arc<Mutex<SpeedTestState>>,
    stop: CancellationToken,
}

impl SpeedTest {
    pub fn state(&self) -> SpeedTestState {
        lock(&self.state).clone()
    }

    pub fn running(&self) -> bool {
        !lock(&self.state).finished
    }

    pub fn stop(&self) {
        self.stop.cancel();
    }
}

impl Drop for SpeedTest {
    fn drop(&mut self) {
        self.stop.cancel();
    }
}

type State = Arc<Mutex<SpeedTestState>>;

/// The order networks are tested in: Wi-Fi, Ethernet, then a phone's mobile data.
fn order(kind: NetworkKind) -> u8 {
    match kind {
        NetworkKind::WiFi => 0,
        NetworkKind::Ethernet => 1,
        NetworkKind::Phone => 2,
        NetworkKind::Other => 3,
    }
}

pub(crate) fn start(rt: &tokio::runtime::Handle, found: Vec<(NetworkInfo, Option<Binding>)>, plan: SpeedPlan) -> SpeedTest {
    let mut chosen: Vec<(NetworkInfo, Option<Binding>)> =
        found.into_iter().filter(|(i, _)| plan.networks.is_empty() || plan.networks.contains(&i.id)).collect();
    chosen.sort_by_key(|(i, _)| order(i.kind));
    let together = plan.together && chosen.len() > 1;
    let mut results: Vec<SpeedResult> =
        chosen.iter().map(|(i, _)| SpeedResult::new(SpeedTarget::Network(i.id.clone()), i.name.clone(), Some(i.kind))).collect();
    if together {
        results.push(SpeedResult::new(SpeedTarget::Together, "All together".into(), None));
    }
    let state = Arc::new(Mutex::new(SpeedTestState { results, ..Default::default() }));
    let stop = CancellationToken::new();
    if chosen.is_empty() {
        let mut s = lock(&state);
        s.error = Some("No network to test".into());
        s.finished = true;
    } else {
        rt.spawn(run(chosen, together, plan, state.clone(), stop.clone()));
    }
    SpeedTest { state, stop }
}

async fn run(chosen: Vec<(NetworkInfo, Option<Binding>)>, together: bool, plan: SpeedPlan, state: State, stop: CancellationToken) {
    let (down_for, up_for) = (Duration::from_secs_f32(plan.seconds.0), Duration::from_secs_f32(plan.seconds.1));
    let limit = |cap: u64| plan.most_bytes.map_or(cap, |most| most.min(cap));
    let mut reached = Vec::new();
    for (ix, (info, bind)) in chosen.iter().enumerate() {
        if stop.is_cancelled() {
            break;
        }
        let phone = info.kind == NetworkKind::Phone;
        let client = build_client(*bind);
        stage(&state, ix, SpeedStage::Ping);
        let Some(ms) = ping(&client, &plan.server, &stop).await else {
            lock(&state).results[ix].failed = true;
            continue;
        };
        lock(&state).results[ix].ping_ms = Some(ms);
        reached.push(*bind);
        let cap = limit(if phone { PHONE_DOWN_CAP } else { u64::MAX });
        let down = download(&state, ix, vec![client], &plan.server, down_for, cap, &stop).await;
        lock(&state).results[ix].down_bps = down;
        if plan.upload && !stop.is_cancelled() {
            let cap = limit(if phone { PHONE_UP_CAP } else { u64::MAX });
            let up = upload(&state, ix, *bind, &plan.server, up_for, cap, &stop).await;
            lock(&state).results[ix].up_bps = up;
        }
    }
    if together && !stop.is_cancelled() {
        let ix = chosen.len();
        if reached.len() > 1 {
            let phone = chosen.iter().any(|(i, _)| i.kind == NetworkKind::Phone);
            let clients = reached.iter().map(|b| build_client(*b)).collect();
            let cap = limit(if phone { TOGETHER_CAP } else { u64::MAX });
            let down = download(&state, ix, clients, &plan.server, down_for, cap, &stop).await;
            lock(&state).results[ix].down_bps = down;
        } else {
            lock(&state).results[ix].failed = true;
        }
    }
    let mut s = lock(&state);
    if s.results.iter().all(|r| r.failed) {
        s.error = Some("The speed test server did not answer on any network".into());
    }
    s.now = None;
    s.live_bps = 0;
    s.finished = true;
}

fn stage(state: &State, ix: usize, stage: SpeedStage) {
    let mut s = lock(state);
    s.now = Some((ix, stage));
    s.live_bps = 0;
    s.stage_done = 0.0;
}

/// The best of the round trips after the first (which also opens the connection), in ms.
/// None when the first does not answer: the network does not reach the server.
async fn ping(client: &HttpClient, server: &str, stop: &CancellationToken) -> Option<u32> {
    let url = format!("{server}/__down?bytes=0");
    let mut times = Vec::new();
    for attempt in 0..PINGS {
        if stop.is_cancelled() {
            break;
        }
        let Ok(req) = Request::get(url.as_str()).header(USER_AGENT, AGENT).body(Empty::<Bytes>::new()) else { return None };
        let started = Instant::now();
        let wait = if attempt == 0 { PROBE_TIMEOUT } else { PING_TIMEOUT };
        let answered = tokio::time::timeout(wait, async {
            let resp = client.request(req).await.ok()?;
            resp.status().is_success().then_some(())?;
            resp.into_body().collect().await.ok().map(|_| ())
        })
        .await;
        if matches!(answered, Ok(Some(()))) {
            times.push(started.elapsed());
        } else if attempt == 0 {
            return None;
        }
    }
    let rest = if times.len() > 1 { &times[1..] } else { &times[..] };
    rest.iter().min().map(|d| (d.as_millis() as u32).max(1))
}

async fn download(
    state: &State,
    ix: usize,
    clients: Vec<HttpClient>,
    server: &str,
    length: Duration,
    cap: u64,
    stop: &CancellationToken,
) -> Option<u64> {
    stage(state, ix, SpeedStage::Download);
    let bytes = Arc::new(AtomicU64::new(0));
    let (start, deadline) = (Instant::now(), Instant::now() + length);
    let url = format!("{server}/__down?bytes={DOWN_REQUEST}");
    let mut workers = JoinSet::new();
    for client in &clients {
        for _ in 0..DOWN_CONNECTIONS {
            workers.spawn(pull(client.clone(), url.clone(), bytes.clone(), cap, deadline));
        }
    }
    watch(state, ix, SpeedStage::Download, &bytes, (start, deadline), &mut workers, stop).await
}

/// One download connection: asks for test files one after another until time or the cap.
async fn pull(client: HttpClient, url: String, bytes: Arc<AtomicU64>, cap: u64, deadline: Instant) {
    let until = tokio::time::Instant::from_std(deadline);
    while Instant::now() < deadline && bytes.load(Ordering::Relaxed) < cap {
        let Ok(req) = Request::get(url.as_str()).header(USER_AGENT, AGENT).body(Empty::<Bytes>::new()) else { return };
        let resp = match tokio::time::timeout_at(until, client.request(req)).await {
            Ok(Ok(resp)) if resp.status().is_success() => resp,
            Ok(_) => {
                tokio::time::sleep(Duration::from_millis(200)).await;
                continue;
            }
            Err(_) => return,
        };
        let mut body = resp.into_body();
        while let Ok(Some(Ok(frame))) = tokio::time::timeout_at(until, body.frame()).await {
            let got = frame.data_ref().map_or(0, |d| d.len() as u64);
            if bytes.fetch_add(got, Ordering::Relaxed) + got >= cap {
                return;
            }
        }
    }
}

async fn upload(
    state: &State,
    ix: usize,
    bind: Option<Binding>,
    server: &str,
    length: Duration,
    cap: u64,
    stop: &CancellationToken,
) -> Option<u64> {
    stage(state, ix, SpeedStage::Upload);
    let client = build_client_for::<Sending>(bind);
    let bytes = Arc::new(AtomicU64::new(0));
    let (start, deadline) = (Instant::now(), Instant::now() + length);
    let url = format!("{server}/__up");
    let chunk = noise(CHUNK);
    let mut workers = JoinSet::new();
    for _ in 0..UP_CONNECTIONS {
        let (client, url, chunk, bytes) = (client.clone(), url.clone(), chunk.clone(), bytes.clone());
        workers.spawn(async move {
            let until = tokio::time::Instant::from_std(deadline);
            while Instant::now() < deadline && bytes.load(Ordering::Relaxed) < cap {
                let body = Sending { chunk: chunk.clone(), left: UP_REQUEST.min(cap.saturating_sub(bytes.load(Ordering::Relaxed))), sent: bytes.clone() };
                let Ok(req) = Request::post(url.as_str())
                    .header(USER_AGENT, AGENT)
                    .header(CONTENT_TYPE, "application/octet-stream")
                    .body(body)
                else {
                    return;
                };
                match tokio::time::timeout_at(until, client.request(req)).await {
                    Ok(Ok(resp)) => {
                        let _ = tokio::time::timeout_at(until, resp.into_body().collect()).await;
                    }
                    Ok(Err(_)) => tokio::time::sleep(Duration::from_millis(200)).await,
                    Err(_) => return,
                }
            }
        });
    }
    watch(state, ix, SpeedStage::Upload, &bytes, (start, deadline), &mut workers, stop).await
}

/// Bytes that do not compress, for the upload.
fn noise(len: usize) -> Bytes {
    let mut x: u64 = 0x9E37_79B9_7F4A_7C15;
    let mut out = Vec::with_capacity(len);
    while out.len() < len {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        out.extend_from_slice(&x.to_le_bytes());
    }
    out.truncate(len);
    Bytes::from(out)
}

/// An upload request's body: one chunk sent over and over, each piece counted as it leaves.
struct Sending {
    chunk: Bytes,
    left: u64,
    sent: Arc<AtomicU64>,
}

impl Body for Sending {
    type Data = Bytes;
    type Error = Infallible;

    fn poll_frame(mut self: Pin<&mut Self>, _: &mut Context<'_>) -> Poll<Option<Result<Frame<Bytes>, Infallible>>> {
        if self.left == 0 {
            return Poll::Ready(None);
        }
        let n = self.left.min(self.chunk.len() as u64) as usize;
        self.left -= n as u64;
        self.sent.fetch_add(n as u64, Ordering::Relaxed);
        Poll::Ready(Some(Ok(Frame::data(self.chunk.slice(..n)))))
    }

    fn is_end_stream(&self) -> bool {
        self.left == 0
    }

    fn size_hint(&self) -> SizeHint {
        SizeHint::with_exact(self.left)
    }
}

/// Samples the speed every quarter second until the stage's time is up, every connection has
/// stopped or the test is stopped; returns the speed after the first second.
async fn watch(
    state: &State,
    ix: usize,
    stage: SpeedStage,
    bytes: &AtomicU64,
    (start, deadline): (Instant, Instant),
    workers: &mut JoinSet<()>,
    stop: &CancellationToken,
) -> Option<u64> {
    let (mut last, mut last_at, mut smooth) = (0u64, start, 0f64);
    let mut settled: Option<(u64, Instant)> = None;
    loop {
        let mut all_done = false;
        tokio::select! {
            _ = tokio::time::sleep(SAMPLE) => {}
            _ = stop.cancelled() => break,
            next = workers.join_next() => match next {
                None => all_done = true,
                Some(_) => continue,
            },
        }
        let now = Instant::now();
        let b = bytes.load(Ordering::Relaxed);
        let rate = (b - last) as f64 / now.duration_since(last_at).as_secs_f64().max(1e-3);
        smooth = if smooth == 0.0 { rate } else { smooth * 0.6 + rate * 0.4 };
        (last, last_at) = (b, now);
        if settled.is_none() && now.duration_since(start) >= RAMP {
            settled = Some((b, now));
        }
        {
            let mut s = lock(state);
            s.live_bps = smooth as u64;
            s.stage_done = (now.duration_since(start).as_secs_f32() / deadline.duration_since(start).as_secs_f32()).min(1.0);
            if stage == SpeedStage::Download {
                s.results[ix].samples.push(smooth as u64);
            }
        }
        if all_done || now >= deadline {
            break;
        }
    }
    workers.abort_all();
    if stop.is_cancelled() {
        return None;
    }
    final_rate(bytes.load(Ordering::Relaxed), settled, start, Instant::now())
}

/// Bytes per second from the moment the ramp-up ended (or from the start, for a stage too
/// short to have one). None when nothing arrived.
fn final_rate(total: u64, settled: Option<(u64, Instant)>, start: Instant, end: Instant) -> Option<u64> {
    if total == 0 {
        return None;
    }
    let (from_bytes, from) = match settled {
        Some((b, at)) if end.duration_since(at) >= Duration::from_millis(500) => (b, at),
        _ => (0, start),
    };
    let secs = end.duration_since(from).as_secs_f64().max(1e-3);
    Some(((total - from_bytes) as f64 / secs) as u64)
}

#[cfg(test)]
#[path = "speedtest_tests.rs"]
mod tests;
