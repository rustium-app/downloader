//! A local HTTP server that acts like the awkward servers and networks real downloads meet: a
//! speed cap per connection, a speed cap per client, "too many connections" answers (429 or 503),
//! 200 to 300 ms of latency, no range support, stalls mid-stream, and networks that never answer.
//! Rules can differ per client address, so 127.0.0.1 and 127.0.0.2 act as two networks.
//!
//! Test-only code: used by the engine's tests and by `examples/steady_bench.rs`, which compares
//! the engine with one plain connection (curl) in every case.

#![allow(dead_code)]

use axum::body::Body;
use axum::extract::{ConnectInfo, Path, State};
use axum::http::{header, HeaderMap, StatusCode};
use axum::response::Response;
use axum::routing::get;
use axum::Router;
use bytes::Bytes;
use std::collections::{HashMap, HashSet};
use std::convert::Infallible;
use std::net::{IpAddr, SocketAddr};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

const CHUNK: usize = 16 * 1024;
/// How far a client's shared pace may lag behind "now": the burst after a quiet moment.
const CLIENT_BURST: Duration = Duration::from_millis(50);

/// How the server treats one client address.
#[derive(Debug, Clone, Default)]
pub struct Rules {
    /// Bytes per second for each connection; 0: no cap.
    pub conn_rate: u64,
    /// Bytes per second shared by every connection from one client address; 0: no cap.
    pub client_rate: u64,
    /// Responses one client may have open at once; one more gets `busy_status`. 0: no limit.
    pub max_conns: u64,
    /// The "too many" answer: 429 or 503 (0 means 429).
    pub busy_status: u16,
    /// Retry-After seconds sent with a busy answer.
    pub retry_after: Option<u64>,
    /// Added before each response, in ms, picked in [lo, hi]. A new connection waits twice
    /// (its TCP and TLS handshakes).
    pub latency_ms: (u64, u64),
    /// Ignores Range and answers every request with the whole file (200).
    pub no_ranges: bool,
    /// A response stops sending after this many of its bytes; 0: never.
    pub stall_after: u64,
    /// How long it stops; None: for good.
    pub stall_for: Option<Duration>,
    /// Only every n-th response stalls (0 or 1: every one).
    pub stall_every: u64,
    /// Requests are read and never answered (a network that leads nowhere).
    pub dead: bool,
}

/// What one client address got.
#[derive(Debug, Clone, Copy, Default)]
pub struct Counts {
    pub requests: u64,
    pub refused: u64,
    pub bytes: u64,
    pub open: u64,
    pub most_open: u64,
}

struct Inner {
    data: Arc<Vec<u8>>,
    rules: Mutex<Rules>,
    per_ip: Mutex<HashMap<IpAddr, Rules>>,
    counts: Mutex<HashMap<IpAddr, Counts>>,
    /// When each client's shared pace lets the next bytes go.
    pace: Mutex<HashMap<IpAddr, Instant>>,
    /// Connections that already made a request (no handshake wait again).
    seen: Mutex<HashSet<SocketAddr>>,
    responses: AtomicU64,
}

impl Inner {
    fn rules_for(&self, ip: IpAddr) -> Rules {
        self.per_ip.lock().unwrap().get(&ip).cloned().unwrap_or_else(|| self.rules.lock().unwrap().clone())
    }

    fn count(&self, ip: IpAddr, f: impl FnOnce(&mut Counts)) {
        f(self.counts.lock().unwrap().entry(ip).or_default());
    }

    /// Opens a response slot for `ip`, or None when it already has `max` open.
    fn open(self: &Arc<Self>, ip: IpAddr, max: u64) -> Option<OpenGuard> {
        let mut counts = self.counts.lock().unwrap();
        let c = counts.entry(ip).or_default();
        if max > 0 && c.open >= max {
            c.refused += 1;
            return None;
        }
        c.open += 1;
        c.most_open = c.most_open.max(c.open);
        Some(OpenGuard(self.clone(), ip))
    }

    /// When `n` more bytes for `ip` may go, at the client's shared pace.
    fn client_slot(&self, ip: IpAddr, n: usize, rate: u64) -> Instant {
        let now = Instant::now();
        let mut pace = self.pace.lock().unwrap();
        let next = pace.entry(ip).or_insert(now);
        let start = (*next).max(now.checked_sub(CLIENT_BURST).unwrap_or(now));
        *next = start + Duration::from_secs_f64(n as f64 / rate as f64);
        start
    }
}

struct OpenGuard(Arc<Inner>, IpAddr);

impl Drop for OpenGuard {
    fn drop(&mut self) {
        self.0.count(self.1, |c| c.open = c.open.saturating_sub(1));
    }
}

/// The running server.
pub struct Hostile {
    pub addr: SocketAddr,
    inner: Arc<Inner>,
}

impl Hostile {
    /// Starts on 127.0.0.1 with an OS-chosen port, in its own thread and runtime.
    pub fn start(data: Vec<u8>) -> Self {
        Self::start_on(data, 0)
    }

    pub fn start_on(data: Vec<u8>, port: u16) -> Self {
        let inner = Arc::new(Inner {
            data: Arc::new(data),
            rules: Mutex::new(Rules::default()),
            per_ip: Mutex::new(HashMap::new()),
            counts: Mutex::new(HashMap::new()),
            pace: Mutex::new(HashMap::new()),
            seen: Mutex::new(HashSet::new()),
            responses: AtomicU64::new(0),
        });
        // Loopback only (no firewall prompt); clients may still come from 127.0.0.2.
        let listener = std::net::TcpListener::bind(("127.0.0.1", port)).expect("bind the test server");
        listener.set_nonblocking(true).unwrap();
        let port = listener.local_addr().unwrap().port();
        let state = inner.clone();
        std::thread::spawn(move || {
            let rt = tokio::runtime::Builder::new_multi_thread().worker_threads(2).enable_all().build().unwrap();
            rt.block_on(async move {
                let listener = tokio::net::TcpListener::from_std(listener).unwrap();
                let router = Router::new().route("/f/{name}", get(serve)).with_state(state);
                axum::serve(listener, router.into_make_service_with_connect_info::<SocketAddr>()).await.unwrap();
            });
        });
        Self { addr: SocketAddr::from(([127, 0, 0, 1], port)), inner }
    }

    pub fn url(&self, name: &str) -> String {
        format!("http://{}/f/{name}", self.addr)
    }

    pub fn data(&self) -> &[u8] {
        &self.inner.data
    }

    /// Rules for every client without rules of its own.
    pub fn set_rules(&self, rules: Rules) {
        *self.inner.rules.lock().unwrap() = rules;
    }

    pub fn set_rules_for(&self, ip: IpAddr, rules: Rules) {
        self.inner.per_ip.lock().unwrap().insert(ip, rules);
    }

    pub fn counts(&self, ip: IpAddr) -> Counts {
        self.inner.counts.lock().unwrap().get(&ip).copied().unwrap_or_default()
    }

    /// Forgets counts, pacing and seen connections (between runs on one server).
    pub fn reset(&self) {
        self.inner.counts.lock().unwrap().clear();
        self.inner.pace.lock().unwrap().clear();
        self.inner.seen.lock().unwrap().clear();
        self.inner.responses.store(0, Ordering::SeqCst);
    }
}

fn pick(range: (u64, u64)) -> Duration {
    let (lo, hi) = (range.0.min(range.1), range.0.max(range.1));
    if hi == 0 {
        return Duration::ZERO;
    }
    let nanos = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().subsec_nanos();
    Duration::from_millis(lo + u64::from(nanos) % (hi - lo + 1))
}

fn parse_range(value: &str, total: usize) -> Option<(usize, usize)> {
    let spec = value.trim().strip_prefix("bytes=")?;
    let (a, b) = spec.split_once('-')?;
    let start: usize = a.trim().parse().ok()?;
    let end = if b.trim().is_empty() { total - 1 } else { b.trim().parse::<usize>().ok()?.min(total - 1) };
    (start <= end && start < total).then_some((start, end))
}

async fn serve(
    State(s): State<Arc<Inner>>,
    ConnectInfo(peer): ConnectInfo<SocketAddr>,
    Path(_name): Path<String>,
    headers: HeaderMap,
) -> Response {
    let ip = peer.ip();
    let rules = s.rules_for(ip);
    s.count(ip, |c| c.requests += 1);
    if rules.dead {
        std::future::pending::<()>().await;
    }
    let first = s.seen.lock().unwrap().insert(peer);
    let wait = pick(rules.latency_ms) * if first { 2 } else { 1 };
    if !wait.is_zero() {
        tokio::time::sleep(wait).await;
    }
    let Some(open) = s.open(ip, rules.max_conns) else {
        let status = if rules.busy_status == 503 { StatusCode::SERVICE_UNAVAILABLE } else { StatusCode::TOO_MANY_REQUESTS };
        let mut b = Response::builder().status(status);
        if let Some(after) = rules.retry_after {
            b = b.header(header::RETRY_AFTER, after.to_string());
        }
        return b.body(Body::empty()).unwrap();
    };
    let total = s.data.len();
    let n = s.responses.fetch_add(1, Ordering::SeqCst) + 1;
    let stalls = rules.stall_after > 0 && n % rules.stall_every.max(1) == 0;
    let stall_at = stalls.then_some(rules.stall_after);
    let range = (!rules.no_ranges)
        .then(|| headers.get(header::RANGE).and_then(|v| v.to_str().ok()).map(|v| parse_range(v, total)))
        .flatten();
    let mut b = Response::builder().header(header::ETAG, "\"h1\"");
    if !rules.no_ranges {
        b = b.header(header::ACCEPT_RANGES, "bytes");
    }
    match range {
        Some(Some((start, end))) => b
            .status(StatusCode::PARTIAL_CONTENT)
            .header(header::CONTENT_RANGE, format!("bytes {start}-{end}/{total}"))
            .header(header::CONTENT_LENGTH, end - start + 1)
            .body(body(s, ip, start, end + 1, stall_at, open))
            .unwrap(),
        Some(None) => b
            .status(StatusCode::RANGE_NOT_SATISFIABLE)
            .header(header::CONTENT_RANGE, format!("bytes */{total}"))
            .body(Body::empty())
            .unwrap(),
        None => b
            .status(StatusCode::OK)
            .header(header::CONTENT_LENGTH, total)
            .body(body(s, ip, 0, total, stall_at, open))
            .unwrap(),
    }
}

struct Feed {
    s: Arc<Inner>,
    ip: IpAddr,
    pos: usize,
    end: usize,
    /// Bytes this response sent.
    sent: u64,
    /// Per-connection pace: bytes sent since `began`.
    paced: u64,
    began: Instant,
    stall_at: Option<u64>,
    _open: OpenGuard,
}

fn body(s: Arc<Inner>, ip: IpAddr, start: usize, end: usize, stall_at: Option<u64>, open: OpenGuard) -> Body {
    let feed = Feed { s, ip, pos: start, end, sent: 0, paced: 0, began: Instant::now(), stall_at, _open: open };
    let stream = futures_util::stream::unfold(feed, |mut f| async move {
        if f.pos >= f.end {
            return None;
        }
        let rules = f.s.rules_for(f.ip);
        if f.stall_at.is_some_and(|at| f.sent >= at) {
            f.stall_at = None;
            match rules.stall_for {
                Some(d) => tokio::time::sleep(d).await,
                None => std::future::pending::<()>().await,
            }
            f.began = Instant::now();
            f.paced = 0;
        }
        let n = CHUNK.min(f.end - f.pos);
        if rules.conn_rate > 0 {
            let due = f.began + Duration::from_secs_f64(f.paced as f64 / rules.conn_rate as f64);
            tokio::time::sleep_until(due.into()).await;
        } else {
            f.began = Instant::now();
            f.paced = 0;
        }
        if rules.client_rate > 0 {
            let at = f.s.client_slot(f.ip, n, rules.client_rate);
            tokio::time::sleep_until(at.into()).await;
        }
        let chunk = Bytes::copy_from_slice(&f.s.data[f.pos..f.pos + n]);
        f.pos += n;
        f.sent += n as u64;
        f.paced += n as u64;
        f.s.count(f.ip, |c| c.bytes += n as u64);
        Some((Ok::<_, Infallible>(chunk), f))
    });
    Body::from_stream(stream)
}

/// Fetches an `http://` URL over one plain connection from address `from`, the way curl does:
/// one request, no Range, read to the end. Returns the bytes received and the seconds taken,
/// or None when it did not finish within `limit`.
pub fn plain_get(url: &str, from: IpAddr, limit: Duration) -> Option<(u64, f64)> {
    let rt = tokio::runtime::Builder::new_current_thread().enable_all().build().unwrap();
    rt.block_on(async { tokio::time::timeout(limit, plain_get_async(url, from)).await.ok().flatten() })
}

async fn plain_get_async(url: &str, from: IpAddr) -> Option<(u64, f64)> {
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    let rest = url.strip_prefix("http://")?;
    let (host, path) = rest.split_once('/').map(|(h, p)| (h, format!("/{p}")))?;
    let addr: SocketAddr = host.parse().ok()?;
    let started = Instant::now();
    let socket = if addr.is_ipv4() { tokio::net::TcpSocket::new_v4() } else { tokio::net::TcpSocket::new_v6() }.ok()?;
    socket.bind(SocketAddr::new(from, 0)).ok()?;
    let mut stream = socket.connect(addr).await.ok()?;
    let req = format!("GET {path} HTTP/1.1\r\nHost: {host}\r\nUser-Agent: plain\r\nAccept: */*\r\nConnection: close\r\n\r\n");
    stream.write_all(req.as_bytes()).await.ok()?;
    let mut buf = vec![0u8; 256 * 1024];
    let mut head = Vec::new();
    let body_start;
    loop {
        let n = stream.read(&mut buf).await.ok()?;
        if n == 0 {
            return None;
        }
        head.extend_from_slice(&buf[..n]);
        if let Some(i) = head.windows(4).position(|w| w == b"\r\n\r\n") {
            body_start = i + 4;
            break;
        }
    }
    let text = String::from_utf8_lossy(&head[..body_start]).to_ascii_lowercase();
    if !text.starts_with("http/1.1 200") {
        return None;
    }
    let length: Option<u64> =
        text.lines().find_map(|l| l.strip_prefix("content-length:")).and_then(|v| v.trim().parse().ok());
    let mut got = (head.len() - body_start) as u64;
    while length.is_none_or(|l| got < l) {
        let n = stream.read(&mut buf).await.ok()?;
        if n == 0 {
            break;
        }
        got += n as u64;
    }
    Some((got, started.elapsed().as_secs_f64()))
}
