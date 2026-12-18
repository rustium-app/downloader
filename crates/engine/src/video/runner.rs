//! Drives one video download: finds the tools (Connecting), runs yt-dlp and follows what it
//! prints (Downloading), then records the finished file (Completed).
//!
//! Pausing stops yt-dlp and everything it started; its partial files stay in the entry's work
//! folder, and the next run carries on from them.

use super::entries::VideoLive;
use super::progress::{self, Line};
use super::{args, probe, proc, tools};
use crate::download::runner::Outcome;
use crate::lock;
use crate::state::Shared;
use crate::types::{DownloadId, DownloadState};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::Ordering;
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tokio::io::{AsyncBufReadExt as _, BufReader};
use tokio::task::JoinHandle;
use tokio_util::sync::CancellationToken;

/// How long a previous run still stopping is waited for.
const PREV_WAIT: Duration = Duration::from_secs(15);

pub(crate) async fn run(
    shared: Arc<Shared>,
    id: DownloadId,
    gen: u64,
    cancel: CancellationToken,
    prev: Option<JoinHandle<()>>,
) {
    if let Some(prev) = prev {
        let _ = tokio::time::timeout(PREV_WAIT, prev).await;
    }
    let outcome = drive(&shared, id, gen, &cancel).await;
    shared.finish_run(id, gen, &cancel, outcome);
}

/// The finished file when yt-dlp did not say where it put it: the one named after the stem.
fn find_finished(folder: &Path, stem: &str) -> Option<PathBuf> {
    std::fs::read_dir(folder).ok()?.flatten().map(|e| e.path()).find(|p| {
        p.is_file()
            && p.file_stem().is_some_and(|s| s.to_string_lossy() == stem)
            && !p.extension().is_some_and(|x| x == "part" || x == "ytdl")
    })
}

async fn drive(shared: &Arc<Shared>, id: DownloadId, gen: u64, cancel: &CancellationToken) -> Outcome {
    let Some(job) = shared.video_job(id, gen) else { return Outcome::Cancelled };
    let tools = tokio::select! {
        _ = cancel.cancelled() => return Outcome::Cancelled,
        t = tools::ensure(shared) => match t {
            Ok(t) => t,
            Err(e) => return Outcome::Failed(format!("{e:#}")),
        },
    };
    let Some(ytdlp) = tools.ytdlp.clone() else {
        return Outcome::Failed("yt-dlp, which video downloads need, is missing".into());
    };

    // Video links are signed for one address: one network for the whole download.
    let (net, ip) = probe::one_network(shared);
    let live = Arc::new(Mutex::new(VideoLive { network: Some(net.id.clone()), ..Default::default() }));
    shared.attach_video_live(id, gen, live.clone());
    if let Err(e) = tokio::fs::create_dir_all(&job.work).await {
        return Outcome::Failed(format!("Cannot write to {}: {e}", job.folder.display()));
    }
    let own = job.tuning.down.get();
    let rate = if own > 0 { own } else { shared.global_down.load(Ordering::Relaxed) };
    let plan = args::Download {
        url: &job.url,
        options: &job.options,
        folder: &job.folder,
        work: &job.work,
        stem: &job.stem,
        rate,
    };
    let args = args::download(&plan, &probe::common(shared, &tools, ip));
    let mut p = match proc::spawn(&ytdlp, &args) {
        Ok(p) => p,
        Err(e) => return Outcome::Failed(format!("Cannot start yt-dlp: {e}")),
    };
    let (Some(stdout), Some(stderr)) = (p.child.stdout.take(), p.child.stderr.take()) else {
        p.stop().await;
        return Outcome::Failed("Cannot read yt-dlp's output".into());
    };
    let mut out = BufReader::new(stdout).lines();
    let mut err = BufReader::new(stderr).lines();
    let (mut out_open, mut err_open) = (true, true);
    let (mut file, mut last_error): (Option<PathBuf>, Option<String>) = (None, None);
    let mut started = false;
    // Bytes seen per part, so only new bytes reach the network's speed meter (a resumed
    // part first reports what it already had).
    let mut seen: HashMap<String, u64> = HashMap::new();

    while out_open || err_open {
        let line = tokio::select! {
            _ = cancel.cancelled() => {
                p.stop().await;
                return Outcome::Cancelled;
            }
            l = out.next_line(), if out_open => match l {
                Ok(Some(l)) => l,
                _ => { out_open = false; continue; }
            },
            l = err.next_line(), if err_open => match l {
                Ok(Some(l)) => l,
                _ => { err_open = false; continue; }
            },
        };
        match progress::parse(&line) {
            Line::Progress { finished, downloaded, total, speed, format } => {
                if let Some(now) = downloaded {
                    if let Some(before) = seen.insert(format.clone(), now) {
                        if now > before {
                            lock(&net.meter).add(now - before);
                        }
                    }
                }
                {
                    let mut l = lock(&live);
                    l.tally.update(&format, downloaded, total, finished);
                    l.speed = if finished { 0 } else { speed.unwrap_or(0) };
                }
                if !started {
                    started = true;
                    shared.set_state(id, gen, cancel, DownloadState::Downloading);
                }
            }
            Line::Size(n) => lock(&live).tally.expected = Some(n),
            Line::File(path) => file = Some(path),
            Line::Finishing => {
                let mut l = lock(&live);
                l.finishing = true;
                l.speed = 0;
            }
            Line::Error(e) => last_error = Some(e),
            Line::Other => {}
        }
    }

    let status = tokio::select! {
        _ = cancel.cancelled() => {
            p.stop().await;
            return Outcome::Cancelled;
        }
        s = p.child.wait() => s,
    };
    let ok = status.as_ref().is_ok_and(|s| s.success());
    let finished = file.filter(|f| f.is_file()).or_else(|| ok.then(|| find_finished(&job.folder, &job.stem)).flatten());
    match (ok, finished) {
        (true, Some(path)) => {
            let size = std::fs::metadata(&path).map(|m| m.len()).ok();
            lock(&live).final_size = size;
            let _ = tokio::fs::remove_dir_all(&job.work).await;
            Outcome::Completed(path)
        }
        (true, None) => Outcome::Failed("yt-dlp finished, but no file came out".into()),
        (false, _) => {
            let reason = last_error.as_deref().unwrap_or("yt-dlp stopped with an error");
            Outcome::Failed(progress::friendly(reason))
        }
    }
}
