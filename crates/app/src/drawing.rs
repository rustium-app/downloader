//! Safe drawing on Windows, for graphics drivers that crash: the window is drawn by WARP,
//! Direct3D's software renderer (through the patched GPUI renderer in vendor/), without
//! DirectComposition and without the window glass. Slower to draw, but it does not touch the
//! graphics driver.
//!
//! It turns on when the setting says so (`set_safe`, for the Settings view), when
//! RUSTIUM_SAFE_DRAWING=1 is set, or by itself: the app marks each start and clears the mark
//! once it has run for a few seconds or quits. A mark still there at the next start means the
//! last start crashed early, so the app tries safe drawing once. If it crashes in safe drawing
//! too, the graphics were not the cause: it goes back and does not switch again. A Rust panic
//! clears the mark, since that is a bug of ours, not the driver.
//!
//! Other platforms draw with Metal and are left as they are.

use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use std::time::Duration;

/// How long a start must run before it counts as having drawn fine.
const SETTLE: Duration = Duration::from_secs(12);

static MARK: OnceLock<PathBuf> = OnceLock::new();

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
struct Choice {
    /// Draw in software.
    safe: bool,
    /// Turned on by the app after a crash, not by the user.
    auto: bool,
    /// The app may no longer switch by itself: the user chose, or safe drawing crashed too.
    settled: bool,
}

impl Choice {
    /// `drawing.txt`: one `name=0|1` per line.
    fn parse(text: &str) -> Choice {
        let on = |key: &str| text.lines().any(|l| l.trim() == format!("{key}=1"));
        Choice { safe: on("safe"), auto: on("auto"), settled: on("settled") }
    }

    fn text(self) -> String {
        let b = |v: bool| u8::from(v);
        format!("safe={}\nauto={}\nsettled={}\n", b(self.safe), b(self.auto), b(self.settled))
    }
}

fn choice_path(data_dir: &Path) -> PathBuf {
    data_dir.join("drawing.txt")
}

fn read(data_dir: &Path) -> Choice {
    std::fs::read_to_string(choice_path(data_dir)).map(|t| Choice::parse(&t)).unwrap_or_default()
}

fn write(data_dir: &Path, c: Choice) {
    let _ = std::fs::create_dir_all(data_dir);
    let _ = std::fs::write(choice_path(data_dir), c.text());
}

/// What to do at this start, given the saved choice and whether the last start crashed early.
fn decide(c: Choice, crashed_last_time: bool) -> Choice {
    if !crashed_last_time || c.settled {
        c
    } else if !c.safe {
        Choice { safe: true, auto: true, settled: false }
    } else {
        // Crashed in safe drawing as well: not the graphics.
        Choice { safe: false, auto: false, settled: true }
    }
}

/// Decides how to draw and sets it up. Call at the start of `main`, before any thread starts
/// (it sets environment variables that GPUI reads).
pub fn choose(data_dir: &Path) {
    if !cfg!(windows) {
        return;
    }
    let mark = data_dir.join("drawing-start.mark");
    let saved = read(data_dir);
    let now = decide(saved, mark.exists());
    if now != saved {
        write(data_dir, now);
    }
    let forced = std::env::var_os("RUSTIUM_SAFE_DRAWING").is_some_and(|v| v != "0");
    if now.safe || forced {
        // Read by GPUI's renderer (GPUI_FORCE_WARP is our patch, the other is GPUI's own) and
        // by premium::glass(). Safe here: no other thread exists yet.
        std::env::set_var("GPUI_FORCE_WARP", "1");
        std::env::set_var("GPUI_DISABLE_DIRECT_COMPOSITION", "1");
        std::env::set_var("RUSTIUM_NO_GLASS", "1");
    }

    let _ = std::fs::create_dir_all(data_dir);
    let _ = std::fs::write(&mark, if now.safe { "safe" } else { "gpu" });
    let _ = MARK.set(mark);
    // A panic is a bug of ours, not a driver crash: clear the mark so it does not count.
    let previous = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        clean_exit();
        previous(info);
    }));
    // Still running after a few seconds: this start drew fine.
    let _ = std::thread::Builder::new().name("rustium-drawing-check".into()).spawn(|| {
        std::thread::sleep(SETTLE);
        clean_exit();
    });
}

/// The app is quitting normally (or has run long enough): this start did not crash.
pub fn clean_exit() {
    if let Some(mark) = MARK.get() {
        let _ = std::fs::remove_file(mark);
    }
}

/// Whether safe drawing is on (it takes effect at the next start).
#[allow(dead_code)] // For the Settings view.
pub fn safe(data_dir: &Path) -> bool {
    read(data_dir).safe
}

/// The Settings switch: on or off from the next start. The user's choice also stops the app
/// switching by itself.
#[allow(dead_code)] // For the Settings view.
pub fn set_safe(data_dir: &Path, safe: bool) {
    write(data_dir, Choice { safe, auto: false, settled: true });
}

#[cfg(test)]
mod tests {
    use super::*;

    const GPU: Choice = Choice { safe: false, auto: false, settled: false };

    #[test]
    fn a_clean_start_changes_nothing() {
        assert_eq!(decide(GPU, false), GPU);
        let user_safe = Choice { safe: true, auto: false, settled: true };
        assert_eq!(decide(user_safe, false), user_safe);
    }

    #[test]
    fn an_early_crash_tries_safe_drawing_once() {
        let first = decide(GPU, true);
        assert_eq!(first, Choice { safe: true, auto: true, settled: false });
        // Crashed again in safe drawing: back to the graphics card, for good.
        let second = decide(first, true);
        assert_eq!(second, Choice { safe: false, auto: false, settled: true });
        assert_eq!(decide(second, true), second);
    }

    #[test]
    fn the_users_choice_wins() {
        for safe in [true, false] {
            let user = Choice { safe, auto: false, settled: true };
            assert_eq!(decide(user, true), user);
        }
    }

    #[test]
    fn choices_persist() {
        let dir = std::env::temp_dir().join(format!("rustium-drawing-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        assert!(!safe(&dir));
        set_safe(&dir, true);
        assert!(safe(&dir));
        assert!(Choice::parse(&Choice { safe: true, auto: true, settled: false }.text()).auto);
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
