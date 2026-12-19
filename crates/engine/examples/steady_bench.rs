//! Compares the engine with one plain connection (curl) against a local server that acts like
//! awkward real servers and networks (see tests/common/hostile.rs). Test-only tool.
//!
//!     cargo run --release -p rustium-engine --example steady_bench [-- <case>...] [--out table.md]
//!
//! Each case: curl fetches the file over one connection from 127.0.0.1, then the engine fetches
//! it with its usual settings (4 connections per network) over 127.0.0.1, plus 127.0.0.2 as a
//! second "network" where the case has one.

#[path = "../tests/common/hostile.rs"]
mod hostile;

use hostile::{Hostile, Rules};
use std::net::IpAddr;
use std::time::{Duration, Instant};
use rustium_engine::{DownloadState, Engine, EngineConfig, NetworkId, NetworkInfo, NetworkKind};

const MB: u64 = 1 << 20;
const LIMIT: Duration = Duration::from_secs(150);

struct Case {
    name: &'static str,
    what: &'static str,
    size: u64,
    rules: Rules,
    /// Rules for the second network (127.0.0.2); None: one network only.
    second: Option<Rules>,
    /// curl's address: the network that works, as Chrome would use.
    curl_from: &'static str,
}

fn cases() -> Vec<Case> {
    let line = |r: Rules| Rules { client_rate: 2 * MB, ..r };
    vec![
        Case { name: "fast", what: "no limits (loopback)", size: 256 * MB, rules: Rules::default(), second: None, curl_from: "127.0.0.1" },
        Case {
            name: "conn-cap",
            what: "1 MB/s per connection",
            size: 16 * MB,
            rules: Rules { conn_rate: MB, ..Default::default() },
            second: None,
            curl_from: "127.0.0.1",
        },
        Case {
            name: "client-cap",
            what: "2 MB/s per client",
            size: 16 * MB,
            rules: line(Rules::default()),
            second: None,
            curl_from: "127.0.0.1",
        },
        Case {
            name: "busy-429",
            what: "1 MB/s per conn, 429 past 2 open, Retry-After 2",
            size: 16 * MB,
            rules: Rules { conn_rate: MB, max_conns: 2, busy_status: 429, retry_after: Some(2), ..Default::default() },
            second: None,
            curl_from: "127.0.0.1",
        },
        Case {
            name: "busy-503",
            what: "2 MB/s per client, 503 past 1 open",
            size: 16 * MB,
            rules: line(Rules { max_conns: 1, busy_status: 503, ..Default::default() }),
            second: None,
            curl_from: "127.0.0.1",
        },
        Case {
            name: "latency",
            what: "200-300 ms per request, 2 MB/s per client",
            size: 16 * MB,
            rules: line(Rules { latency_ms: (200, 300), ..Default::default() }),
            second: None,
            curl_from: "127.0.0.1",
        },
        Case {
            name: "far-10mbps",
            what: "200-300 ms, 1.25 MB/s per client, 503 past 2 open",
            size: 12 * MB,
            rules: Rules {
                latency_ms: (200, 300),
                client_rate: 1_250_000,
                max_conns: 2,
                busy_status: 503,
                ..Default::default()
            },
            second: None,
            curl_from: "127.0.0.1",
        },
        Case {
            name: "no-ranges",
            what: "ignores Range, 2 MB/s per client",
            size: 16 * MB,
            rules: line(Rules { no_ranges: true, ..Default::default() }),
            second: None,
            curl_from: "127.0.0.1",
        },
        Case {
            name: "stall",
            what: "2 MB/s per client, every response stops 10 s after 1 MB",
            size: 16 * MB,
            rules: line(Rules {
                stall_after: MB,
                stall_for: Some(Duration::from_secs(10)),
                stall_every: 1,
                ..Default::default()
            }),
            second: None,
            curl_from: "127.0.0.1",
        },
        Case {
            name: "stall-forever",
            what: "2 MB/s per client, every 3rd response stops for good after 1 MB",
            size: 16 * MB,
            rules: line(Rules { stall_after: MB, stall_for: None, stall_every: 3, ..Default::default() }),
            second: None,
            curl_from: "127.0.0.1",
        },
        Case {
            name: "slow-net",
            what: "2 MB/s per client; 2nd network 32 KB/s per conn",
            size: 16 * MB,
            rules: line(Rules::default()),
            second: Some(Rules { conn_rate: 32 << 10, ..Default::default() }),
            curl_from: "127.0.0.1",
        },
        Case {
            name: "dead-net",
            what: "2 MB/s per client; 2nd network never answers",
            size: 16 * MB,
            rules: line(Rules::default()),
            second: Some(Rules { dead: true, ..Default::default() }),
            curl_from: "127.0.0.1",
        },
        Case {
            name: "dead-first",
            what: "best network never answers; 2nd network 2 MB/s per client",
            size: 16 * MB,
            rules: Rules { dead: true, ..Default::default() },
            second: Some(line(Rules::default())),
            curl_from: "127.0.0.2",
        },
        Case {
            name: "two-nets",
            what: "2 MB/s per client on each of 2 networks",
            size: 16 * MB,
            rules: line(Rules::default()),
            second: Some(line(Rules::default())),
            curl_from: "127.0.0.1",
        },
    ]
}

fn net(id: &str, ip: &str) -> NetworkInfo {
    NetworkInfo {
        id: NetworkId(id.into()),
        name: id.into(),
        kind: NetworkKind::Other,
        local_ip: ip.parse().unwrap(),
        enabled: true,
        speed_bps: 0,
    }
}

/// curl over one connection; falls back to the built-in plain client without curl.
fn one_connection(url: &str, from: &str) -> Option<f64> {
    let null = if cfg!(windows) { "NUL" } else { "/dev/null" };
    let out = std::process::Command::new("curl")
        .args(["-s", "-o", null, "--interface", from, "--max-time", &LIMIT.as_secs().to_string()])
        .args(["-w", "%{http_code} %{time_total}", url])
        .output();
    match out {
        Ok(o) => {
            let text = String::from_utf8_lossy(&o.stdout).to_string();
            let mut parts = text.split_whitespace();
            let code = parts.next().unwrap_or("");
            let secs: f64 = parts.next()?.parse().ok()?;
            (code == "200" && o.status.success()).then_some(secs)
        }
        Err(_) => hostile::plain_get(url, from.parse().unwrap(), LIMIT).map(|(_, s)| s),
    }
}

struct EngineRun {
    secs: Option<f64>,
    most_conns: u32,
    note: String,
}

fn engine_run(url: &str, two: bool, tag: &str) -> EngineRun {
    let root = std::env::temp_dir().join(format!("steady-bench-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    let config = EngineConfig {
        data_dir: root.join("data"),
        download_dir: root.join("dl"),
        max_active: 1,
        connections_per_network: 4,
    };
    let mut nets = vec![net("a", "127.0.0.1")];
    if two {
        nets.push(net("b", "127.0.0.2"));
    }
    let engine = Engine::with_networks(config, nets).expect("engine");
    let started = Instant::now();
    let id = engine.add(url).expect("add");
    let mut most = 0;
    let mut out = EngineRun { secs: None, most_conns: 0, note: String::new() };
    loop {
        std::thread::sleep(Duration::from_millis(50));
        let Some(s) = engine.snapshot().into_iter().find(|s| s.id == id) else { break };
        most = most.max(s.connections);
        match &s.state {
            DownloadState::Completed => {
                out.secs = Some(started.elapsed().as_secs_f64());
                let ok = std::fs::metadata(&s.path).map(|m| m.len()).ok() == s.total;
                if !ok {
                    out.note = "wrong size".into();
                }
                break;
            }
            DownloadState::Failed(m) => {
                out.note = format!("failed: {m}");
                break;
            }
            _ if started.elapsed() > LIMIT => {
                out.note = "did not finish".into();
                break;
            }
            _ => {}
        }
    }
    out.most_conns = most;
    drop(engine);
    let _ = std::fs::remove_dir_all(&root);
    out
}

fn main() {
    let mut wanted = Vec::new();
    let mut out_file = None;
    let mut args = std::env::args().skip(1);
    while let Some(a) = args.next() {
        if a == "--out" {
            out_file = args.next();
        } else {
            wanted.push(a);
        }
    }
    let mut lines = vec![
        "| Case | Server | curl (1 conn) | Engine | Engine vs curl | Most conns | Refused | Note |".to_string(),
        "|---|---|---|---|---|---|---|---|".to_string(),
    ];
    println!("{}\n{}", lines[0], lines[1]);
    let a: IpAddr = "127.0.0.1".parse().unwrap();
    let b: IpAddr = "127.0.0.2".parse().unwrap();
    for case in cases() {
        if !wanted.is_empty() && !wanted.iter().any(|w| w == case.name) {
            continue;
        }
        let data: Vec<u8> = (0..case.size).map(|i| (i.wrapping_mul(2_654_435_761) >> 13) as u8).collect();
        let server = Hostile::start(data);
        server.set_rules(case.rules.clone());
        if let Some(r) = &case.second {
            server.set_rules_for(b, r.clone());
        }
        let url = server.url(&format!("{}.bin", case.name));
        let curl = one_connection(&url, case.curl_from);
        server.reset();
        let run = engine_run(&url, case.second.is_some(), case.name);
        let refused = server.counts(a).refused + server.counts(b).refused;
        let speed = |s: Option<f64>| match s {
            Some(s) => format!("{:.2} MB/s ({s:.1} s)", case.size as f64 / MB as f64 / s),
            None => "did not finish".into(),
        };
        let ratio = match (curl, run.secs) {
            (Some(c), Some(e)) => format!("{:.2}x", c / e),
            _ => "-".into(),
        };
        let line = format!(
            "| {} | {} | {} | {} | {} | {} | {} | {} |",
            case.name,
            case.what,
            speed(curl),
            speed(run.secs),
            ratio,
            run.most_conns,
            refused,
            run.note
        );
        println!("{line}");
        lines.push(line);
    }
    if let Some(path) = out_file {
        std::fs::write(&path, lines.join("\n") + "\n").expect("write the table");
    }
}
