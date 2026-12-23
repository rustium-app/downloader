//! The public handle. Every method is synchronous and non-blocking: it changes shared state or
//! hands work to the engine's own tokio runtime.

use crate::config::EngineConfig;
use crate::limit::Limiter;
use crate::lock;
use crate::net::{self, NetworkTable};
use crate::state::Shared;
use crate::store;
use crate::types::{DownloadDetails, DownloadId, DownloadSnapshot, NetworkId, NetworkInfo, SpeedLimits};
use anyhow::Context;
use std::path::Path;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tokio::runtime::Runtime;
use tokio::sync::Notify;
use tokio::task::JoinHandle;
use tokio_util::sync::CancellationToken;

const RESCAN_EVERY: Duration = Duration::from_secs(5);
/// How long starting waits for the first network scan. It usually takes milliseconds; on a
/// laptop with many virtual adapters it can take seconds, and then the rescan finishes it.
const FIRST_SCAN_WAIT: Duration = Duration::from_millis(1500);
const SAVE_DEBOUNCE: Duration = Duration::from_millis(300);
/// How long dropping the engine waits for downloads to save their progress.
const SHUTDOWN_WAIT: Duration = Duration::from_secs(5);

/// The download engine. Cheap to clone; all clones share one engine, which shuts down (saving
/// every download's progress) when the last clone is dropped.
#[derive(Clone)]
pub struct Engine {
    inner: Arc<Inner>,
}

struct Inner {
    rt: Option<Runtime>,
    shared: Arc<Shared>,
}

impl Engine {
    /// Starts the engine: its own multi-thread runtime, network detection, and the saved list
    /// (unfinished downloads come back Paused).
    pub fn new(config: EngineConfig) -> anyhow::Result<Engine> {
        Self::build(config, None)
    }

    /// Test hook: uses exactly `networks` (each bound to its `local_ip`, no adapter pinning)
    /// instead of detecting adapters, and never rescans.
    #[doc(hidden)]
    pub fn with_networks(config: EngineConfig, networks: Vec<NetworkInfo>) -> anyhow::Result<Engine> {
        Self::build(config, Some(networks))
    }

    fn build(config: EngineConfig, fixed: Option<Vec<NetworkInfo>>) -> anyhow::Result<Engine> {
        let config = config.normalized();
        std::fs::create_dir_all(&config.data_dir)
            .with_context(|| format!("Cannot create {}", config.data_dir.display()))?;
        let rt = tokio::runtime::Builder::new_multi_thread()
            .worker_threads(4)
            .thread_name("rustium-engine")
            .enable_all()
            .build()
            .context("Cannot start the engine runtime")?;
        let _guard = rt.enter();

        let mut stored = store::load(&config.data_dir.join(store::FILE_NAME));
        // Saved torrent details are recorded by full path. If the data folder
        // moved (a portable copy taken elsewhere, say), find them in the new place.
        for d in &mut stored.downloads {
            if d.metainfo.as_ref().is_some_and(|p| !p.exists()) {
                let here = crate::torrent::metainfo_path(&config.data_dir, d.id);
                if here.exists() {
                    d.metainfo = Some(here);
                }
            }
        }
        let rescan = fixed.is_none();
        let table = match fixed {
            Some(nets) => NetworkTable::fixed(nets),
            None => {
                let disabled = stored.disabled_networks.iter().cloned().map(NetworkId).collect();
                let mut table = NetworkTable::new(disabled);
                let (tx, rx) = std::sync::mpsc::channel();
                let _ = std::thread::Builder::new().name("rustium-scan".into()).spawn(move || {
                    let _ = tx.send(net::scan());
                });
                match rx.recv_timeout(FIRST_SCAN_WAIT) {
                    Ok(Ok(found)) => table.update(found),
                    Ok(Err(e)) => crate::note!("network scan failed: {e}"),
                    Err(_) => crate::note!("network scan took over {} ms; finishing it in the background", FIRST_SCAN_WAIT.as_millis()),
                }
                table
            }
        };
        let shared = Arc::new(Shared {
            live: crate::prefs::Live::new(&config),
            config,
            list: Mutex::new(store::restore(&stored)),
            nets: Mutex::new(table),
            save_notify: Notify::new(),
            shutdown: CancellationToken::new(),
            rt: rt.handle().clone(),
            cleanups: Mutex::new(Vec::new()),
            torrent_session: tokio::sync::OnceCell::new(),
            torrent_dht: AtomicBool::new(true),
            global_down: AtomicU64::new(stored.down_limit),
            global_up: AtomicU64::new(stored.up_limit),
            web_limit: Arc::new(Limiter::new(stored.down_limit)),
            disk_facts: Mutex::new(Default::default()),
            #[cfg(feature = "video-sites")]
            video: Default::default(),
        });
        // The download folder may be on a sleeping or network drive: make it in the
        // background (each download makes its own folder again before it writes).
        let dir = shared.config.download_dir.clone();
        rt.spawn_blocking(move || {
            if let Err(e) = std::fs::create_dir_all(&dir) {
                crate::note!("cannot make the download folder: {e}");
            }
        });
        #[cfg(feature = "video-sites")]
        {
            *lock(&shared.video.cookies) =
                stored.video_cookies.as_deref().and_then(crate::video::CookieBrowser::from_key);
        }
        rt.spawn(saver(shared.clone()));
        if rescan {
            rt.spawn(monitor(shared.clone()));
        }
        shared.request_save();
        Ok(Engine { inner: Arc::new(Inner { rt: Some(rt), shared }) })
    }

    fn shared(&self) -> &Arc<Shared> {
        &self.inner.shared
    }

    /// Detected networks with their current speed.
    pub fn networks(&self) -> Vec<NetworkInfo> {
        lock(&self.shared().nets).infos()
    }

    /// Every network a speed test can measure: each detected one, switched on or not (or the
    /// system default route when none is detected).
    pub fn speed_test_networks(&self) -> Vec<NetworkInfo> {
        lock(&self.shared().nets).all_bound().into_iter().map(|(info, _)| info).collect()
    }

    /// Starts a speed test on the engine's runtime: each network of `plan` alone, then (with
    /// `plan.together`) all of them at once. Read its progress from the handle; dropping the
    /// handle stops it.
    pub fn start_speed_test(&self, plan: crate::speedtest::SpeedPlan) -> crate::speedtest::SpeedTest {
        let nets = lock(&self.shared().nets).all_bound();
        crate::speedtest::start(&self.shared().rt, nets, plan)
    }

    /// Turns a network on or off for every download; running downloads adjust within a second.
    pub fn set_network_enabled(&self, id: &NetworkId, enabled: bool) {
        lock(&self.shared().nets).set_enabled(id, enabled);
        self.shared().request_save();
    }

    /// Adds an http(s) download or a `magnet:?` link; it starts now or waits as Queued.
    pub fn add(&self, url: &str) -> anyhow::Result<DownloadId> {
        self.shared().add(url)
    }

    /// Adds a .torrent file (its content is copied, so the file may be deleted afterwards).
    pub fn add_torrent_file(&self, path: &Path) -> anyhow::Result<DownloadId> {
        self.shared().add_torrent_file(path)
    }

    /// Test hook: turns the BitTorrent DHT off, so tests stay on the local machine. Only
    /// takes effect before the first torrent starts.
    #[doc(hidden)]
    pub fn set_torrent_dht(&self, enabled: bool) {
        self.shared().torrent_dht.store(enabled, Ordering::Relaxed);
    }

    pub fn pause(&self, id: DownloadId) {
        self.shared().pause(id);
    }

    /// Resumes a paused download, or retries a failed one.
    pub fn resume(&self, id: DownloadId) {
        self.shared().resume(id);
    }

    /// Removes a download from the list. Unfinished working files are always deleted; a finished
    /// file only when `delete_file` is true.
    pub fn remove(&self, id: DownloadId, delete_file: bool) {
        self.shared().remove(id, delete_file);
    }

    pub fn pause_all(&self) {
        self.shared().pause_all();
    }

    /// Resumes every paused or failed download (queued behind `max_active`).
    pub fn resume_all(&self) {
        self.shared().resume_all();
    }

    /// Every download, newest first.
    pub fn snapshot(&self) -> Vec<DownloadSnapshot> {
        self.shared().snapshot()
    }

    /// Chunk map, peers, trackers and files of one download, for a details panel. `None` when
    /// the download is gone.
    pub fn details(&self, id: DownloadId) -> Option<DownloadDetails> {
        self.shared().details(id)
    }

    /// Combined speed of all networks, bytes per second.
    pub fn total_speed_bps(&self) -> u64 {
        let http = lock(&self.shared().nets).total_speed();
        http + self.shared().torrent_speed()
    }

    /// Combined upload speed (torrents share what they have while they download).
    pub fn total_upload_bps(&self) -> u64 {
        self.shared().torrent_upload_speed()
    }

    /// Starts a download now, whatever the queue limit says. One that is already running
    /// keeps running and stops counting towards the limit.
    pub fn force_start(&self, id: DownloadId) {
        self.shared().force_start(id);
    }

    /// Torrents: announces again and dials the peers it knew (the data on disk is checked
    /// on the way). For a torrent that sits with nobody connected.
    pub fn reconnect(&self, id: DownloadId) {
        self.shared().reconnect(id);
    }

    /// Torrents: verifies the data on disk again and carries on from what is really there.
    pub fn recheck(&self, id: DownloadId) {
        self.shared().recheck(id);
    }

    /// Sets one download's own speed limits (0: none). Torrents cannot go below 16 KB/s.
    pub fn set_limits(&self, id: DownloadId, limits: SpeedLimits) {
        self.shared().set_limits(id, limits);
    }

    /// Sets how many connections one web download uses: 2, 4, 6 or 8, or None for the default.
    pub fn set_connections(&self, id: DownloadId, connections: Option<u8>) {
        self.shared().set_connections(id, connections);
    }

    /// Connections a web download uses on each network when the user chose none.
    pub fn default_connections(&self) -> u8 {
        self.shared().live.connections() as u8
    }

    /// Speed limits for all downloads together.
    pub fn global_limits(&self) -> SpeedLimits {
        self.shared().global_limits()
    }

    pub fn set_global_limits(&self, limits: SpeedLimits) {
        self.shared().set_global_limits(limits);
    }

    // ---- Settings the app changes while running (settings branch) ----

    /// How many downloads run at once; raising it starts waiting ones now.
    pub fn set_max_active(&self, n: usize) {
        self.shared().live.set_max_active(n);
        self.shared().pump();
    }

    pub fn max_active(&self) -> usize {
        self.shared().live.max_active()
    }

    /// Connections each network opens per web download (1 to 16). Running
    /// downloads adjust on their next check.
    pub fn set_connections_per_network(&self, n: usize) {
        self.shared().live.set_connections(n);
    }

    /// Where new downloads are saved. Downloads already named keep their place.
    pub fn set_folders(&self, folders: crate::prefs::Folders) {
        self.shared().live.set_folders(folders);
    }

    pub fn folders(&self) -> crate::prefs::Folders {
        self.shared().live.folders()
    }

    /// Torrents: the port other peers may connect in on (0: none) and whether
    /// to find peers over DHT. Both take effect when the first torrent starts,
    /// so the app sets them right after starting the engine.
    pub fn set_torrent_network(&self, port: u16, dht: bool) {
        self.shared().live.torrent_port.store(port, Ordering::Relaxed);
        self.shared().torrent_dht.store(dht, Ordering::Relaxed);
    }

    /// Failed tries in a row before one connection gives up (1 to 50).
    pub fn set_retries(&self, n: u32) {
        crate::prefs::set_retries(n);
    }
}

/// Video and social sites (video-sites builds only).
#[cfg(feature = "video-sites")]
impl Engine {
    /// Looks a link up for the Add dialog: one video's title, picture, length, qualities and
    /// subtitles, or a playlist's or channel's items. Fetches yt-dlp first if it is missing.
    pub fn probe_video(
        &self,
        url: &str,
    ) -> impl std::future::Future<Output = anyhow::Result<crate::video::VideoProbe>> + Send + 'static {
        let (tx, rx) = tokio::sync::oneshot::channel();
        let (shared, url) = (self.shared().clone(), url.to_string());
        self.shared().rt.spawn(async move {
            let _ = tx.send(crate::video::probe::run(shared, url).await);
        });
        async move { rx.await.unwrap_or_else(|_| Err(anyhow::anyhow!("The download engine stopped"))) }
    }

    /// Adds one video; it starts now or waits as Queued, like any download.
    pub fn add_video(&self, request: crate::video::VideoRequest) -> anyhow::Result<DownloadId> {
        self.shared().add_video(request)
    }

    /// yt-dlp's version, whether ffmpeg and a JavaScript runtime are there, and how the
    /// last update check went.
    pub fn video_tools(&self) -> crate::video::VideoTools {
        crate::video::tools::status(self.shared())
    }

    /// Checks for a newer yt-dlp and installs it once its checksum matches. `forced` (the
    /// user asked) checks now; otherwise at most once a day.
    pub fn check_video_tools(&self, forced: bool) {
        let shared = self.shared().clone();
        self.shared().rt.spawn(crate::video::tools::check(shared, forced));
    }

    /// Whether the one-time video setup (yt-dlp, ffmpeg, Deno) is needed, running, failed or
    /// done. Cheap: it only looks at files.
    pub fn video_setup(&self) -> crate::video::VideoSetup {
        crate::video::kit::state(self.shared())
    }

    /// Starts the one-time video setup in the background; `video_setup` follows it.
    pub fn start_video_setup(&self) {
        let shared = self.shared().clone();
        self.shared().rt.spawn(crate::video::kit::install(shared));
    }

    /// The browser whose sign-in video downloads may use. None (the default): no cookies.
    pub fn video_cookies(&self) -> Option<crate::video::CookieBrowser> {
        *lock(&self.shared().video.cookies)
    }

    pub fn set_video_cookies(&self, browser: Option<crate::video::CookieBrowser>) {
        *lock(&self.shared().video.cookies) = browser;
        self.shared().request_save();
    }
}

fn serialize(shared: &Shared) -> Vec<u8> {
    let disabled = lock(&shared.nets).disabled_ids();
    #[allow(unused_mut)]
    let mut file = {
        let list = lock(&shared.list);
        store::to_file(&list, disabled, shared.global_limits())
    };
    #[cfg(feature = "video-sites")]
    {
        file.video_cookies = lock(&shared.video.cookies).map(|b| b.key().to_string());
    }
    serde_json::to_vec_pretty(&file).unwrap_or_default()
}

/// Writes the list shortly after each change (changes in a burst are written once).
async fn saver(shared: Arc<Shared>) {
    loop {
        tokio::select! {
            _ = shared.shutdown.cancelled() => return,
            _ = shared.save_notify.notified() => {}
        }
        tokio::select! {
            _ = shared.shutdown.cancelled() => return,
            _ = tokio::time::sleep(SAVE_DEBOUNCE) => {}
        }
        let bytes = serialize(&shared);
        let path = shared.config.data_dir.join(store::FILE_NAME);
        let _ = tokio::task::spawn_blocking(move || store::write_atomic(&path, &bytes)).await;
    }
}

/// Rescans adapters so a phone plugged in mid-download joins it.
async fn monitor(shared: Arc<Shared>) {
    let mut tick = tokio::time::interval(RESCAN_EVERY);
    // The first tick is now: scan again at once only if starting could not wait for it.
    if lock(&shared.nets).detected() > 0 {
        tick.tick().await;
    }
    let mut last: Vec<String> = Vec::new();
    loop {
        tokio::select! {
            _ = shared.shutdown.cancelled() => return,
            _ = tick.tick() => {}
        }
        let started = std::time::Instant::now();
        if let Ok(Ok(found)) = tokio::task::spawn_blocking(net::scan).await {
            // The local log hears of changes only: kinds and tags, never names or addresses.
            let now: Vec<String> = found.iter().map(|f| format!("{:?} {}", f.kind, crate::log::net(&f.id))).collect();
            if now != last {
                crate::note!("networks: {}", if now.is_empty() { "none detected".into() } else { now.join(", ") });
                last = now;
            }
            lock(&shared.nets).update(found);
        }
        if started.elapsed() > Duration::from_secs(2) {
            crate::note!("network scan took {} ms", started.elapsed().as_millis());
        }
    }
}

impl Drop for Inner {
    fn drop(&mut self) {
        let shared = self.shared.clone();
        shared.shutdown.cancel();
        let mut joins: Vec<JoinHandle<()>> = {
            let mut list = lock(&shared.list);
            list.entries
                .iter_mut()
                .flat_map(|e| e.run.take().map(|r| r.join).into_iter().chain(e.last_join.take()))
                .collect()
        };
        joins.append(&mut lock(&shared.cleanups));
        if let Some(rt) = self.rt.take() {
            if tokio::runtime::Handle::try_current().is_err() {
                // Let every download stop its connections and write its sidecar.
                rt.block_on(async {
                    let _ = tokio::time::timeout(SHUTDOWN_WAIT, async {
                        for j in joins {
                            let _ = j.await;
                        }
                        if let Some(session) = shared.torrent_session.get() {
                            session.stop().await;
                        }
                    })
                    .await;
                });
                rt.shutdown_timeout(Duration::from_secs(2));
            } else {
                rt.shutdown_background();
            }
        }
        let bytes = serialize(&shared);
        let _ = store::write_atomic(&shared.config.data_dir.join(store::FILE_NAME), &bytes);
    }
}
