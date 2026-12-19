//! Every download's speed over its whole life, as the phone app keeps it: the total and each
//! network's part, one point a second at first. Past `MAX_POINTS` neighbouring points merge,
//! so a long download keeps its whole shape in a small file. Speeds are kept in KB/s. The file
//! (speed-history.json) sits next to the dashboard's stats.txt and never leaves the computer.

use std::collections::{BTreeMap, HashMap};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};
use rustium_engine::{DownloadId, DownloadSnapshot, DownloadState, NetworkInfo, NetworkKind};

pub const FILE: &str = "speed-history.json";
const MAX_POINTS: usize = 600;
/// The most downloads kept; the oldest go first.
const MAX_TRACES: usize = 300;
const SAVE_EVERY: Duration = Duration::from_secs(15);

/// One download's speed over time.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
pub struct SpeedTrace {
    /// Unix seconds of the first point.
    pub start: u64,
    /// Seconds each point covers.
    pub step: u64,
    /// KB/s, one value a point.
    pub total: Vec<u32>,
    /// Network id: KB/s a point (0 where the network had no part).
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub nets: BTreeMap<String, Vec<u32>>,
    /// Network id: its kind and name, so old graphs keep their colours after it goes away.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub kinds: BTreeMap<String, String>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub names: BTreeMap<String, String>,
    /// The fastest moment, KB/s.
    pub peak: u32,
    /// Seconds added up towards the next point when a point covers several.
    #[serde(skip)]
    pending: Pending,
}

#[derive(Clone, Debug, Default, PartialEq)]
struct Pending {
    total: u64,
    nets: HashMap<String, u64>,
    seconds: u64,
}

impl SpeedTrace {
    /// Seconds the download spent running.
    pub fn seconds(&self) -> u64 {
        self.total.len() as u64 * self.step.max(1)
    }

    /// Bytes per second, for the chart.
    pub fn total_bps(&self) -> Vec<f32> {
        self.total.iter().map(|v| *v as f32 * 1000.0).collect()
    }

    pub fn peak_bps(&self) -> u64 {
        u64::from(self.peak) * 1000
    }

    /// The networks that carried part of it, with their kind and name.
    pub fn networks(&self) -> Vec<(Option<NetworkKind>, String, Vec<f32>)> {
        self.nets
            .iter()
            .filter(|(_, v)| v.iter().any(|x| *x > 0))
            .map(|(id, v)| {
                let kind = self.kinds.get(id).map(|k| kind_from(k));
                let name = self.names.get(id).cloned().unwrap_or_else(|| id.clone());
                (kind, name, v.iter().map(|x| *x as f32 * 1000.0).collect())
            })
            .collect()
    }

    /// Adds one second. Once a point covers several seconds, they are averaged into it.
    fn add_second(&mut self, total: u32, nets: &HashMap<String, u32>) {
        self.peak = self.peak.max(total);
        let p = &mut self.pending;
        p.total += u64::from(total);
        for (id, v) in nets {
            *p.nets.entry(id.clone()).or_default() += u64::from(*v);
        }
        p.seconds += 1;
        if p.seconds < self.step.max(1) {
            return;
        }
        let p = std::mem::take(&mut self.pending);
        let avg = |sum: u64| (sum / p.seconds) as u32;
        let before = self.total.len();
        self.total.push(avg(p.total));
        for id in p.nets.keys() {
            self.nets.entry(id.clone()).or_insert_with(|| vec![0; before]);
        }
        for (id, list) in &mut self.nets {
            list.push(p.nets.get(id).map_or(0, |v| avg(*v)));
        }
        if self.total.len() > MAX_POINTS {
            self.merge();
        }
    }

    /// Halves the points: each pair becomes their average and a point covers twice the time.
    fn merge(&mut self) {
        fn half(l: &[u32]) -> Vec<u32> {
            l.chunks(2).map(|c| (c.iter().map(|v| u64::from(*v)).sum::<u64>() / c.len() as u64) as u32).collect()
        }
        self.total = half(&self.total);
        for list in self.nets.values_mut() {
            *list = half(list);
        }
        self.step = self.step.max(1) * 2;
    }
}

fn kind_key(kind: NetworkKind) -> &'static str {
    match kind {
        NetworkKind::WiFi => "wifi",
        NetworkKind::Ethernet => "ethernet",
        NetworkKind::Phone => "phone",
        NetworkKind::Other => "other",
    }
}

fn kind_from(key: &str) -> NetworkKind {
    match key {
        "wifi" => NetworkKind::WiFi,
        "ethernet" => NetworkKind::Ethernet,
        "phone" => NetworkKind::Phone,
        _ => NetworkKind::Other,
    }
}

/// What one download did during the second being added up.
#[derive(Default)]
struct Second {
    sum: u64,
    nets: HashMap<String, u64>,
    samples: u32,
}

pub struct SpeedLog {
    traces: BTreeMap<u64, SpeedTrace>,
    /// The second being added up and each running download's sums in it.
    second: u64,
    open: HashMap<u64, Second>,
    file: Option<PathBuf>,
    dirty: bool,
    saved_at: Instant,
    /// Writes the file away from the window's thread, so a slow disk never holds the window.
    writer: Arc<Writer>,
}

/// The newest copy waiting to be written, and whether a thread is writing now.
#[derive(Default)]
struct Writer {
    waiting: Mutex<Option<(PathBuf, BTreeMap<u64, SpeedTrace>)>>,
    busy: AtomicBool,
}

impl Writer {
    /// Hands the newest copy over; one thread at a time writes, always the newest it finds.
    fn hand_over(self: &Arc<Self>, file: PathBuf, traces: BTreeMap<u64, SpeedTrace>) {
        *self.waiting.lock().unwrap_or_else(|p| p.into_inner()) = Some((file, traces));
        if self.busy.swap(true, Ordering::AcqRel) {
            return;
        }
        let me = self.clone();
        std::thread::spawn(move || loop {
            let next = me.waiting.lock().unwrap_or_else(|p| p.into_inner()).take();
            match next {
                Some((file, traces)) => write(&file, &traces, "json.tmp"),
                None => {
                    me.busy.store(false, Ordering::Release);
                    // A copy handed over just now, while this thread was finishing, is not lost.
                    let more = me.waiting.lock().unwrap_or_else(|p| p.into_inner()).is_some();
                    if !more || me.busy.swap(true, Ordering::AcqRel) {
                        break;
                    }
                }
            }
        });
    }
}

/// Writes the graphs: a network line only where two or more networks took part (the total
/// says the rest), through a temporary file so a cut-off write never leaves half a file.
fn write(file: &std::path::Path, traces: &BTreeMap<u64, SpeedTrace>, temp: &str) {
    let kept: BTreeMap<&u64, SpeedTrace> = traces
        .iter()
        .map(|(id, t)| {
            let mut t = t.clone();
            if t.nets.values().filter(|v| v.iter().any(|x| *x > 0)).count() < 2 {
                t.nets.clear();
            }
            (id, t)
        })
        .collect();
    let Ok(text) = serde_json::to_string(&kept) else { return };
    let temp = file.with_extension(temp);
    if let Err(err) = std::fs::write(&temp, text).and_then(|_| std::fs::rename(&temp, file)) {
        eprintln!("rustium-downloader: speed history could not be saved: {err}");
    }
}

impl SpeedLog {
    /// `file`: where the graphs are kept. None: this session only.
    pub fn new(file: Option<PathBuf>) -> Self {
        let traces = file
            .as_ref()
            .and_then(|f| std::fs::read_to_string(f).ok())
            .and_then(|text| serde_json::from_str::<BTreeMap<u64, SpeedTrace>>(&text).ok())
            .unwrap_or_default();
        Self { traces, second: 0, open: HashMap::new(), file, dirty: false, saved_at: Instant::now(), writer: Arc::default() }
    }

    pub fn get(&self, id: DownloadId) -> Option<&SpeedTrace> {
        self.traces.get(&id.0).filter(|t| t.total.len() >= 2)
    }

    /// The latest finished downloads that have a graph, newest first.
    pub fn recent<'a>(&'a self, downloads: &'a [DownloadSnapshot], count: usize) -> Vec<(&'a DownloadSnapshot, &'a SpeedTrace)> {
        let mut found: Vec<_> = downloads
            .iter()
            .filter(|d| d.state == DownloadState::Completed)
            .filter_map(|d| self.get(d.id).map(|t| (d, t)))
            .collect();
        found.sort_by_key(|(_, t)| std::cmp::Reverse(t.start + t.seconds()));
        found.truncate(count);
        found
    }

    /// Takes in the download list each time the app polls it (every quarter second).
    pub fn sample(&mut self, unix: u64, now: Instant, downloads: &[DownloadSnapshot], networks: &[NetworkInfo]) {
        if unix != self.second {
            self.close_second(unix, networks);
        }
        for d in downloads.iter().filter(|d| d.state == DownloadState::Downloading) {
            let s = self.open.entry(d.id.0).or_default();
            s.sum += d.speed_bps;
            s.samples += 1;
            for share in &d.per_network {
                *s.nets.entry(share.network.0.clone()).or_default() += share.speed_bps;
            }
        }
        if self.dirty && now.duration_since(self.saved_at) >= SAVE_EVERY {
            self.save(downloads, now);
        }
    }

    /// Adds the second that just ended to each download that ran in it.
    fn close_second(&mut self, unix: u64, networks: &[NetworkInfo]) {
        let ended = std::mem::take(&mut self.open);
        let start = self.second;
        self.second = unix;
        for (id, s) in ended {
            if s.samples == 0 {
                continue;
            }
            let kb = |sum: u64| (sum / u64::from(s.samples) / 1000) as u32;
            let trace = self.traces.entry(id).or_insert_with(|| SpeedTrace { start, step: 1, ..Default::default() });
            for net in networks.iter().filter(|n| s.nets.contains_key(&n.id.0)) {
                trace.kinds.insert(net.id.0.clone(), kind_key(net.kind).into());
                trace.names.insert(net.id.0.clone(), net.name.clone());
            }
            let nets: HashMap<String, u32> = s.nets.iter().map(|(k, v)| (k.clone(), kb(*v))).collect();
            trace.add_second(kb(s.sum), &nets);
            self.dirty = true;
        }
    }

    /// Drops graphs of downloads no longer in the list and the oldest past the limit.
    fn prune(&mut self, downloads: &[DownloadSnapshot]) {
        let listed: std::collections::HashSet<u64> = downloads.iter().map(|d| d.id.0).collect();
        self.traces.retain(|id, _| listed.contains(id));
        while self.traces.len() > MAX_TRACES {
            let Some(oldest) = self.traces.iter().min_by_key(|(_, t)| t.start).map(|(id, _)| *id) else { break };
            self.traces.remove(&oldest);
        }
    }

    /// Hands the file to the writer thread.
    pub fn save(&mut self, downloads: &[DownloadSnapshot], now: Instant) {
        self.saved_at = now;
        self.dirty = false;
        self.prune(downloads);
        if let Some(file) = &self.file {
            self.writer.hand_over(file.clone(), self.traces.clone());
        }
    }

    /// Writes the file now, on this thread: when the app closes and nothing may be lost.
    pub fn save_now(&mut self, downloads: &[DownloadSnapshot]) {
        self.dirty = false;
        self.prune(downloads);
        let Some(file) = &self.file else { return };
        // A copy still waiting is older than this one; a write under way may finish first.
        self.writer.waiting.lock().unwrap_or_else(|p| p.into_inner()).take();
        let until = Instant::now() + Duration::from_secs(2);
        while self.writer.busy.load(Ordering::Acquire) && Instant::now() < until {
            std::thread::sleep(Duration::from_millis(20));
        }
        write(file, &self.traces, "json.closing.tmp");
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rustium_engine::{NetworkId, NetworkShare};

    fn running(id: u64, bps: u64, nets: &[(&str, u64)]) -> DownloadSnapshot {
        let mut d = crate::stats::tests::snapshot(id, DownloadState::Downloading);
        d.speed_bps = bps;
        d.per_network = nets.iter().map(|(n, s)| NetworkShare { network: NetworkId((*n).into()), bytes: 0, speed_bps: *s }).collect();
        d
    }

    fn net(id: &str, kind: NetworkKind) -> NetworkInfo {
        NetworkInfo { id: NetworkId(id.into()), name: id.to_uppercase(), kind, local_ip: "10.0.0.2".parse().unwrap(), enabled: true, speed_bps: 0 }
    }

    #[test]
    fn each_second_becomes_one_point_with_each_network() {
        let mut log = SpeedLog::new(None);
        let now = Instant::now();
        let nets = [net("wifi", NetworkKind::WiFi), net("cable", NetworkKind::Ethernet)];
        for second in 100..104 {
            for _ in 0..4 {
                log.sample(second, now, &[running(7, 3_000_000, &[("wifi", 1_000_000), ("cable", 2_000_000)])], &nets);
            }
        }
        log.sample(104, now, &[], &nets);
        let t = log.get(DownloadId(7)).expect("a graph");
        assert_eq!(t.total, vec![3000; 4]);
        assert_eq!(t.nets["wifi"], vec![1000; 4]);
        assert_eq!(t.kinds["cable"], "ethernet");
        assert_eq!(t.seconds(), 4);
        assert_eq!(t.peak_bps(), 3_000_000);
    }

    #[test]
    fn a_long_download_keeps_its_whole_shape_in_few_points() {
        let mut t = SpeedTrace { step: 1, ..Default::default() };
        for i in 0..(MAX_POINTS as u32 * 3) {
            t.add_second(i, &HashMap::new());
        }
        assert!(t.total.len() <= MAX_POINTS);
        let covered = t.seconds() as i64;
        assert!((covered - MAX_POINTS as i64 * 3).abs() <= 8, "the time it covers stays right: {covered}");
    }

    #[test]
    fn saving_while_running_happens_on_another_thread() {
        let dir = std::env::temp_dir().join(format!("rustium-speedlog-bg-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join(FILE);
        let now = Instant::now();
        let mut log = SpeedLog::new(Some(file.clone()));
        for second in 20..23 {
            log.sample(second, now, &[running(5, 400_000, &[])], &[]);
        }
        log.sample(23, now, &[], &[]);
        log.save(&[crate::stats::tests::snapshot(5, DownloadState::Completed)], now);
        let until = Instant::now() + Duration::from_secs(5);
        while SpeedLog::new(Some(file.clone())).get(DownloadId(5)).is_none() {
            assert!(Instant::now() < until, "the writer thread saved it");
            std::thread::sleep(Duration::from_millis(20));
        }
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn the_file_keeps_only_listed_downloads() {
        let dir = std::env::temp_dir().join(format!("rustium-speedlog-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join(FILE);
        let now = Instant::now();
        let mut log = SpeedLog::new(Some(file.clone()));
        for second in 10..13 {
            log.sample(second, now, &[running(1, 500_000, &[]), running(2, 800_000, &[])], &[]);
        }
        log.sample(13, now, &[], &[]);
        log.save_now(&[crate::stats::tests::snapshot(2, DownloadState::Completed)]);
        let again = SpeedLog::new(Some(file));
        assert!(again.get(DownloadId(1)).is_none(), "removed from the list, graph gone");
        assert_eq!(again.get(DownloadId(2)).map(|t| t.total.clone()), Some(vec![800; 3]));
        let _ = std::fs::remove_dir_all(dir);
    }
}
