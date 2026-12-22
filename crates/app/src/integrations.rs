//! The app's side of `rustium-handoff`: the browser helper mode, one copy at
//! a time, and what arrives from the browser extension, Explorer, Finder,
//! .torrent files and magnet links.
//!
//! Hooks for other branches:
//! - Settings > Browser (`settings::browsers`) reads `browser_status()` and
//!   calls `repair_browser()` and `repair_shell()`; `--browsers` and the
//!   extension's Browsers button open that page.
//! - Video: `open_video()` is where a page that plays a video arrives from
//!   the extension's video button (marked VIDEO SLOT).

use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

use gpui_kit::component::notification::Notification;
use gpui_kit::component::WindowExt as _;
use gpui_kit::*;
use rustium_handoff::{Bind, Browser, BrowserStatus, Endpoint, Listener, Reply, Request, Setup};
use rustium_handoff::{endpoint, host, protocol, shell};

use crate::app::RustiumApp;
use crate::{add_dialog, open_torrent, share};

const VERSION: &str = env!("CARGO_PKG_VERSION");

/// Requests waiting for the window: from the listener thread, Finder, and
/// the command line that started this copy.
static QUEUE: Mutex<Vec<Request>> = Mutex::new(Vec::new());
static DATA_DIR: OnceLock<PathBuf> = OnceLock::new();

fn push(requests: impl IntoIterator<Item = Request>) {
    QUEUE.lock().unwrap_or_else(|e| e.into_inner()).extend(requests);
}

/// What `early` decided.
pub enum Early {
    /// This process was a helper, an installer step or a second launch, and is done.
    Exit(i32),
    /// Open the window; `Handoff` goes to `attach`.
    Run(Handoff),
}

pub struct Handoff {
    listener: Option<Listener>,
    pending: Vec<Request>,
}

/// Runs before the engine starts. Handles:
/// - the browser starting the app as its helper (`chrome-extension://...`,
///   or Firefox's manifest and add-on id);
/// - `--register` and `--unregister`, for an installer;
/// - a second launch: hands `--stream FILE`, .torrent files, magnet and web
///   links (or "come to the front") to the running copy and exits.
pub fn early(data_dir: &Path) -> Early {
    let _ = DATA_DIR.set(data_dir.to_path_buf());
    let args: Vec<OsString> = std::env::args_os().collect();
    if let Some(caller) = host::Caller::from_args(&args) {
        return match Setup::current(data_dir) {
            Ok(setup) => Early::Exit(host::run(&caller, &setup, VERSION)),
            Err(_) => Early::Exit(1),
        };
    }
    if args.iter().any(|a| a == "--register" || a == "--unregister") {
        return Early::Exit(installer_step(data_dir, args.iter().any(|a| a == "--register")));
    }
    let mut requests = protocol::requests_from_args(&args);
    let endpoint = Endpoint::for_data_dir(data_dir);
    for _ in 0..2 {
        match endpoint::bind(&endpoint) {
            Ok(Bind::Primary(listener)) => return Early::Run(Handoff { listener: Some(listener), pending: requests }),
            Ok(Bind::Running) => {
                if requests.is_empty() {
                    requests.push(Request::Show);
                }
                let gone = requests.iter().any(|request| match endpoint::send(&endpoint, request, Duration::from_secs(5)) {
                    Ok(_) => false,
                    Err(err) if endpoint::is_not_running(&err) => true,
                    Err(err) => {
                        eprintln!("rustium-downloader: the running copy didn't take the request: {err}");
                        false
                    }
                });
                if !gone {
                    return Early::Exit(0);
                }
                // The other copy has just quit: try again to be the one.
            }
            Err(err) => {
                eprintln!("rustium-downloader: can't check for another copy: {err}");
                break;
            }
        }
    }
    Early::Run(Handoff { listener: None, pending: requests })
}

/// `--register`: set up every browser and the Explorer or Finder entries for
/// this copy. `--unregister`: remove them.
fn installer_step(data_dir: &Path, register: bool) -> i32 {
    let Ok(setup) = Setup::current(data_dir) else { return 1 };
    let result = if register {
        setup.register_all().and_then(|_| shell::register(&setup.exe).map(|_| ()))
    } else {
        setup.unregister_all().and_then(|_| shell::unregister(&setup.exe))
    };
    match result {
        Ok(()) => 0,
        Err(err) => {
            eprintln!("rustium-downloader: {err}");
            1
        }
    }
}

/// The app's data folder (the test folder in test copies).
pub fn data_dir() -> Option<PathBuf> {
    DATA_DIR.get().cloned()
}

/// Mac: Finder's Open With, .torrent files and magnet links arrive as URLs.
pub fn on_open_urls(application: &Application) {
    application.on_open_urls(|urls| push(protocol::requests_from(&urls)));
}

/// Test switch: `RUSTIUM_OFFSCREEN=1` keeps the window off the screen and
/// never brings it forward, so tests never cover the user's screen.
pub fn offscreen() -> bool {
    std::env::var_os("RUSTIUM_OFFSCREEN").is_some()
}

/// Starts listening, sets browsers and Explorer up in the background, and
/// handles requests as they arrive.
pub fn attach(view: &Entity<RustiumApp>, handoff: Handoff, window: &mut Window, cx: &mut App) {
    push(handoff.pending);
    if let Some(listener) = handoff.listener {
        listener.serve(|request| {
            push([request]);
            Reply::ok(VERSION)
        });
    }
    // Test copies (their own data folder) leave the real setup alone.
    if std::env::var_os("RUSTIUM_DATA_DIR").is_none() {
        if let Some(setup) = setup() {
            std::thread::spawn(move || {
                for (browser, result) in setup.ensure_installed() {
                    if let Err(err) = result {
                        eprintln!("rustium-downloader: couldn't set up {}: {err}", browser.name());
                    }
                }
                if let Err(err) = shell::register(&setup.exe) {
                    eprintln!("rustium-downloader: couldn't add the Explorer entries: {err}");
                }
            });
        }
    }
    crate::phone::attach(view, window, cx);
    view.update(cx, |_, cx| {
        cx.spawn_in(window, async move |this, cx| loop {
            cx.background_executor().timer(Duration::from_millis(150)).await;
            let requests = std::mem::take(&mut *QUEUE.lock().unwrap_or_else(|e| e.into_inner()));
            if requests.is_empty() {
                continue;
            }
            let alive = this.update_in(cx, |app, window, cx| {
                for request in requests {
                    handle(app, request, window, cx);
                }
            });
            if alive.is_err() {
                break;
            }
        })
        .detach();
    });
}

fn handle(app: &mut RustiumApp, request: Request, window: &mut Window, cx: &mut Context<RustiumApp>) {
    match request {
        Request::Show => {}
        // The referrer and suggested name travel with each link; the engine
        // doesn't take extra headers yet, so only the address is used.
        Request::Add { links, .. } => {
            for link in links {
                app.start_download(&link.url, window, cx);
            }
        }
        Request::Video { url, page } => open_video(app, &url, page.as_deref(), window, cx),
        Request::Stream { paths } => stream_file(app, &paths, window, cx),
        Request::Torrent { paths } => {
            open_torrent::add(app, &paths, window, cx);
        }
        Request::Browsers => crate::settings::open(app, Some(crate::settings::Section::Browser), window, cx),
    }
    if !offscreen() {
        window.activate_window();
    }
}

/// VIDEO SLOT: a page that plays a video, from the extension's video button.
/// `url` is the page (or frame) address, `page` the tab's address when the
/// video plays inside a frame. The video branch replaces this body with its
/// own flow; until then the Add dialog opens with the address filled in.
pub fn open_video(app: &mut RustiumApp, url: &str, _page: Option<&str>, window: &mut Window, cx: &mut Context<RustiumApp>) {
    add_dialog::open(app, window, cx);
    app.link_input.update(cx, |state, cx| state.set_value(url.to_string(), window, cx));
}

/// "Stream with Rustium Downloader" from Explorer or Finder: shares the file
/// on the home network and shows its address and QR code, like the TV
/// button does for a finished download.
fn stream_file(app: &mut RustiumApp, paths: &[PathBuf], window: &mut Window, cx: &mut Context<RustiumApp>) {
    let Some(path) = paths.iter().find(|p| p.is_file()) else {
        window.push_notification(Notification::warning(t!("integrations-file-gone")).title(t!("integrations-file-gone-title")), cx);
        return;
    };
    let name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    let server = match share::ensure_server(app) {
        Ok(server) => server,
        Err(err) => {
            window.push_notification(Notification::error(err.to_string()).title(t!("integrations-share-failed")), cx);
            return;
        }
    };
    // Share only this file, so the TV shows exactly what was chosen.
    for item in server.items() {
        server.unshare(&item.id);
    }
    match server.share(path.clone(), Some(name.clone())) {
        Ok(item) => {
            server.refresh_renderers();
            share::show_address(&server, &item, name, false, window, cx);
        }
        Err(err) => {
            window.push_notification(Notification::error(err.to_string()).title(t!("integrations-share-file-failed", name = name.as_str())), cx)
        }
    }
}

fn setup() -> Option<Setup> {
    Setup::current(DATA_DIR.get()?).ok()
}

/// Each browser on this computer and its connection, refreshed at most every
/// few seconds (it reads the registry and a few small files).
pub fn browser_status() -> Vec<BrowserStatus> {
    static CACHE: Mutex<Option<(Instant, Vec<BrowserStatus>)>> = Mutex::new(None);
    let mut cache = CACHE.lock().unwrap_or_else(|e| e.into_inner());
    if let Some((at, list)) = cache.as_ref() {
        if at.elapsed() < Duration::from_secs(4) && !STALE.swap(false, std::sync::atomic::Ordering::Relaxed) {
            return list.clone();
        }
    }
    let list = setup().map(|s| s.status_all()).unwrap_or_default();
    *cache = Some((Instant::now(), list.clone()));
    list
}

static STALE: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Sets `browser` up again for this copy and tests the helper. Slow (it runs
/// the helper once): call it off the main thread. The error is a sentence.
pub fn repair_browser(browser: Browser) -> Result<(), String> {
    let result = setup().ok_or_else(|| t!("integrations-cant-find-itself"))?.repair(browser);
    STALE.store(true, std::sync::atomic::Ordering::Relaxed);
    result
}

/// Adds the Explorer (or Finder) entries again for this copy.
pub fn repair_shell() -> Result<(), String> {
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    shell::register(&exe).map(|_| ()).map_err(|e| t!("integrations-shell-failed", error = e.to_string()))
}

