//! Notices when the window's thread stops answering for over 2 seconds and writes to the
//! local log what it was doing, so "it froze" comes with a reason in the report.
//!
//! The window's thread beats every 250 ms (a timer on the foreground executor). A watcher
//! thread checks the beat; when it is late by more than STALL, the watcher logs the stall
//! with the work the window's thread said it was in (see `doing`), and logs again when it
//! answers. While the app is in the background (no window active), only stalls of
//! BACKGROUND_STALL count: systems slow down timers of apps out of sight.

use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

use gpui_kit::App;

const BEAT: Duration = Duration::from_millis(250);
/// A beat this late is a stall.
const STALL: Duration = Duration::from_secs(2);
const BACKGROUND_STALL: Duration = Duration::from_secs(10);
/// Stalls kept for the report.
const KEEP: usize = 20;

fn start_time() -> Instant {
    static START: OnceLock<Instant> = OnceLock::new();
    *START.get_or_init(Instant::now)
}

fn now_ms() -> u64 {
    start_time().elapsed().as_millis() as u64
}

/// When the window's thread last beat (ms since start).
static LAST_BEAT: AtomicU64 = AtomicU64::new(0);
/// Whether a window of the app was active at the last beat.
static ACTIVE: AtomicBool = AtomicBool::new(true);
/// What the window's thread is in now, innermost last.
static DOING: Mutex<Vec<&'static str>> = Mutex::new(Vec::new());
/// Stalls seen this run, for the report.
static STALLS: Mutex<Vec<Stall>> = Mutex::new(Vec::new());

#[derive(Clone, Debug)]
pub struct Stall {
    /// Seconds since the app started.
    pub at_secs: u64,
    pub secs: f64,
    pub doing: String,
}

fn lock<T>(m: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|p| p.into_inner())
}

/// Marks the window's thread as busy with `what` until the guard is dropped. Put it around
/// anything on that thread that could wait on the disk, the network or another program.
#[must_use]
pub fn doing(what: &'static str) -> Doing {
    lock(&DOING).push(what);
    Doing(())
}

pub struct Doing(());

impl Drop for Doing {
    fn drop(&mut self) {
        lock(&DOING).pop();
    }
}

fn current() -> String {
    let stack = lock(&DOING);
    if stack.is_empty() {
        "drawing the window or handling input".into()
    } else {
        stack.join(" > ")
    }
}

/// Stalls seen this run.
pub fn stalls() -> Vec<Stall> {
    lock(&STALLS).clone()
}

/// Starts the beat and the watcher. Call once, on the window's thread.
pub fn start(cx: &mut App) {
    LAST_BEAT.store(now_ms(), Ordering::SeqCst);
    cx.spawn(async move |cx| loop {
        cx.background_executor().timer(BEAT).await;
        let active = cx.update(|cx| cx.active_window().is_some());
        ACTIVE.store(active, Ordering::SeqCst);
        LAST_BEAT.store(now_ms(), Ordering::SeqCst);
    })
    .detach();
    let _ = std::thread::Builder::new().name("rustium-watchdog".into()).spawn(watch);
    // Test switch (never for people): RUSTIUM_TEST_STALL_MS=3000 blocks the window's thread
    // once, 3 s after start, so a test can see the stall reach the log.
    if let Some(ms) = std::env::var("RUSTIUM_TEST_STALL_MS").ok().and_then(|v| v.parse::<u64>().ok()) {
        cx.spawn(async move |cx| {
            cx.background_executor().timer(Duration::from_secs(3)).await;
            let _busy = doing("a test stall");
            std::thread::sleep(Duration::from_millis(ms));
        })
        .detach();
    }
}

fn watch() {
    let mut last_loop = Instant::now();
    // When the stall began (ms) and what the thread was doing.
    let mut stalled: Option<(u64, String)> = None;
    loop {
        std::thread::sleep(BEAT);
        // This thread slept far longer than asked: the whole computer was asleep. Not a stall.
        let gap = last_loop.elapsed();
        last_loop = Instant::now();
        if gap > STALL {
            LAST_BEAT.store(now_ms(), Ordering::SeqCst);
            stalled = None;
            continue;
        }
        let beat = LAST_BEAT.load(Ordering::SeqCst);
        let late = Duration::from_millis(now_ms().saturating_sub(beat));
        let limit = if ACTIVE.load(Ordering::SeqCst) { STALL } else { BACKGROUND_STALL };
        match &mut stalled {
            None if late > limit => {
                let doing = current();
                rustium_engine::log::line(&format!(
                    "the window stopped answering ({:.1} s so far) while {doing}",
                    late.as_secs_f64()
                ));
                stalled = Some((beat, doing));
            }
            Some((began, doing)) if late < BEAT * 2 => {
                // The beat came back: the thread was stuck from `began` until that beat.
                let secs = beat.saturating_sub(*began) as f64 / 1000.0;
                rustium_engine::log::line(&format!("the window answered again after {secs:.1} s (it was {doing})"));
                let mut all = lock(&STALLS);
                all.push(Stall { at_secs: *began / 1000, secs, doing: doing.clone() });
                let len = all.len();
                if len > KEEP {
                    all.drain(..len - KEEP);
                }
                stalled = None;
            }
            Some((_, doing)) => {
                // Still stuck: note what it is in now, if that changed.
                let now = current();
                if &now != doing {
                    rustium_engine::log::line(&format!("still not answering, now {now}"));
                    *doing = now;
                }
            }
            None => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn doing_nests_and_unwinds() {
        assert_eq!(current(), "drawing the window or handling input");
        {
            let _a = doing("saving settings");
            {
                let _b = doing("reading the clipboard");
                assert_eq!(current(), "saving settings > reading the clipboard");
            }
            assert_eq!(current(), "saving settings");
        }
        assert_eq!(current(), "drawing the window or handling input");
    }
}
