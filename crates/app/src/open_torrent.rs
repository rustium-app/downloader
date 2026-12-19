//! Opening .torrent files: from a file picker (the Add dialog's button or
//! Ctrl+O) or by dropping them onto the window.

use std::path::{Path, PathBuf};

use gpui_kit::component::notification::Notification;
use gpui_kit::component::WindowExt as _;
use gpui_kit::*;

use crate::app::{Filter, RustiumApp};

/// Whether a path names a .torrent file (by its extension).
pub fn is_torrent(path: &Path) -> bool {
    path.extension().is_some_and(|ext| ext.eq_ignore_ascii_case("torrent"))
}

/// Shows the system file picker and starts every .torrent file chosen.
pub fn pick(window: &mut Window, cx: &mut Context<RustiumApp>) {
    let chosen = cx.prompt_for_paths(PathPromptOptions {
        files: true,
        directories: false,
        multiple: true,
        prompt: Some("Open".into()),
    });
    cx.spawn_in(window, async move |this, cx| {
        let Ok(Ok(Some(paths))) = chosen.await else { return };
        this.update_in(cx, |this, window, cx| add(this, &paths, window, cx)).ok();
    })
    .detach();
}

/// Starts each .torrent file in `paths`, and says why any could not start.
/// Returns how many started.
pub fn add(app: &mut RustiumApp, paths: &[PathBuf], window: &mut Window, cx: &mut Context<RustiumApp>) -> usize {
    let mut started = 0;
    let mut skipped = 0;
    for path in paths {
        if !is_torrent(path) {
            skipped += 1;
            continue;
        }
        let _busy = crate::watchdog::doing("adding a torrent file");
        match app.engine.add_torrent_file(path) {
            Ok(_) => started += 1,
            Err(err) => {
                let name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
                window.push_notification(
                    Notification::warning(err.to_string()).title(format!("{name} can't be downloaded")),
                    cx,
                );
            }
        }
    }
    if skipped > 0 {
        window.push_notification(
            Notification::info("Only .torrent files can be opened here. For a web or magnet link, use Add link.")
                .title(if skipped == 1 { "That isn't a .torrent file" } else { "Some files aren't .torrent files" }),
            cx,
        );
    }
    if started > 0 {
        app.downloads = app.engine.snapshot();
        app.set_filter(Filter::All, cx);
    }
    started
}

#[cfg(test)]
mod tests {
    use super::is_torrent;
    use std::path::Path;

    #[test]
    fn recognises_torrent_files() {
        assert!(is_torrent(Path::new(r"C:\Downloads\debian.torrent")));
        assert!(is_torrent(Path::new("Album.TORRENT")));
        assert!(!is_torrent(Path::new("movie.mp4")));
        assert!(!is_torrent(Path::new("torrent")));
    }
}
