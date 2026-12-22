//! Rustium Downloader: a fast download manager for Mac and Windows, written in Rust.

// A windowed app: no black console window opens alongside it.
#![cfg_attr(windows, windows_subsystem = "windows")]

// The app's words in every language; `t!` is usable in every module below.
#[macro_use]
mod i18n;

mod add_dialog;
mod app;
// Just ask: the command bar, push-to-talk and the orb.
mod ask;
mod details;
mod flow;
mod flow_graph;
mod flow_view;
mod icons;
mod format;
// [integrations] Browser extension helper, one copy at a time, Explorer and Finder.
mod integrations;
mod limits;
mod list;
mod menus;
mod open_torrent;
// palette.rs imports from `gpui`; GPUI comes to this app through gpui-kit.
extern crate gpui_kit as gpui;
mod palette;
// [integrations] Your phone: pair a phone so it can send links here.
mod phone;
mod premium;
mod remove_dialog;
mod row;
mod row_menu;
mod sankey;
mod share;
mod sidebar;
mod status_bar;
mod stream_picker;
mod theme;
mod thumbs;
mod toolbar;
mod tour;
mod tv;
// [steady] Local log, "Copy a report", and the watch on the window's thread.
mod disk_check;
mod report;
mod watchdog;
// Platform branch: automatic updates, and safe (software) drawing for graphics that crash.
mod drawing;
mod offscreen;
mod updates;

// Settings branch: the Settings window, the shortcut list and its keys.
mod key_actions;
mod settings;
mod shortcut_sheet;
mod shortcuts;

// [video] Video and social sites in the Add dialog (not in store editions).
#[cfg(feature = "video-sites")]
mod video_add;

// The dashboard: its numbers, its charts and the view that shows them.
mod breakdown;
mod charts;
mod dash_cards;
mod dash_figures;
mod dash_parts;
mod dashboard;
mod heat;
mod orb;
mod plot;
mod ridge;
mod stats;

// Matching the phone app: the speed test and the picture it is shared as, each download's
// speed over time, and the mouse wheel on number fields.
mod clip_image;
mod share_card;
mod share_picture;
mod speed_history;
mod speed_log;
mod speed_test;
mod trace_chart;
mod wheel;

use gpui_kit::component::{ActiveTheme as _, TitleBar};
use gpui_kit::*;
use rustium_engine::{Engine, EngineConfig};

/// The app's data folder as `main` chose it: RUSTIUM_DATA_DIR for tests, the folder beside a
/// portable copy, or the normal place. Read it here instead of `EngineConfig::default()`.
static DATA_DIR: std::sync::OnceLock<std::path::PathBuf> = std::sync::OnceLock::new();

pub fn data_dir() -> std::path::PathBuf {
    DATA_DIR
        .get()
        .cloned()
        .or_else(|| std::env::var_os("RUSTIUM_DATA_DIR").map(Into::into))
        .unwrap_or_else(|| EngineConfig::default().data_dir)
}

/// Rustium was this app's working name. The first time Rustium Downloader
/// runs, it moves Rustium's data folder (download list, torrent details,
/// settings) to its own place, so nothing is lost.
fn move_old_data(new_dir: &std::path::Path) {
    let Some(roaming) = new_dir.parent().and_then(|p| p.parent()) else { return };
    let old = roaming.join("Rustium");
    if !old.is_dir() || new_dir.exists() {
        return;
    }
    if let Some(parent) = new_dir.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    if let Err(err) = std::fs::rename(&old, new_dir) {
        eprintln!("rustium-downloader: could not move {} to {}: {err}", old.display(), new_dir.display());
    }
}

/// Rustium's own block font ("Rustium Block", `palette::FIGURES_FONT`),
/// drawn from the logo's R. The files in assets/fonts are unchanged copies
/// of `rustium-block-*.ttf` from the brand kit's fonts folder, which owns
/// them: to update, copy those files over again; to add a weight, copy it
/// and add one line here. Use it for figures at 14 px and up only: smaller,
/// its 0 reads as an 8, so small figures stay in the UI font.
const BLOCK_FONTS: &[&[u8]] = &[
    include_bytes!("../assets/fonts/rustium-block-regular.ttf"),
    include_bytes!("../assets/fonts/rustium-block-bold.ttf"),
];

/// Registers the block font. It ships inside the app, so nothing is
/// installed on the system.
fn register_fonts(cx: &mut App) {
    let fonts = BLOCK_FONTS.iter().map(|bytes| std::borrow::Cow::Borrowed(*bytes)).collect();
    if let Err(err) = cx.text_system().add_fonts(fonts) {
        eprintln!("rustium-downloader: could not load the Rustium Block font: {err:#}");
    }
}

fn main() {
    // Platform branch, keep first: a copy started by "Restart to update" waits for the old
    // one to quit.
    rustium_engine::update::wait_for_previous();
    let mut config = EngineConfig::default();
    // A portable copy (portable.txt beside the exe) keeps its data in a folder beside it.
    let portable = rustium_engine::update::portable_data_dir();
    // Test runs keep their own download list and files apart from the real ones.
    if let Some(dir) = std::env::var_os("RUSTIUM_DATA_DIR") {
        config.data_dir = dir.into();
    } else if let Some(dir) = portable.clone() {
        config.data_dir = dir;
    }
    if let Some(dir) = std::env::var_os("RUSTIUM_DOWNLOAD_DIR") {
        config.download_dir = dir.into();
    }
    // [integrations] The browser's helper, installer steps and second launches
    // (Explorer, .torrent files, magnet links) end here without a window.
    let handoff = match integrations::early(&config.data_dir) {
        integrations::Early::Exit(code) => std::process::exit(code),
        integrations::Early::Run(handoff) => handoff,
    };
    if portable.is_none() {
        move_old_data(&config.data_dir);
    }
    // Platform branch: an update downloaded last time installs now, before any window opens;
    // the installer (or the new copy) then starts the app again.
    if rustium_engine::update::apply_pending(&config.data_dir, env!("CARGO_PKG_VERSION")) {
        return;
    }
    // Platform branch: Windows draws in software when the graphics driver crashed last time.
    drawing::choose(&config.data_dir);
    let updater = rustium_engine::update::Updater::new(&config.data_dir, env!("CARGO_PKG_VERSION"));
    let data_dir = config.data_dir.clone();
    let _ = DATA_DIR.set(data_dir.clone());
    // [steady] The local log behind "Copy a report" (a few MB at most, never sent).
    rustium_engine::log::open(&data_dir.join("logs"));
    rustium_engine::log::line(&format!("app {} started", env!("CARGO_PKG_VERSION")));
    // Settings branch: saved settings set the engine's start values.
    let prefs = settings::prefs::Prefs::load(&data_dir);
    prefs.fill_config(&mut config);
    // The app's language: the saved choice, or the computer's.
    settings::language::apply(&prefs.general.language);
    let background = std::env::args().any(|a| a == settings::system::BACKGROUND_FLAG);
    // Just ask: where the voice model lives and the folder "open the folder" opens.
    ask::init(&config.data_dir, &config.download_dir);
    let engine = match speed_test::test_engine(&config).unwrap_or_else(|| Engine::new(config)) {
        Ok(engine) => engine,
        Err(err) => {
            eprintln!("rustium-downloader: could not start the download engine: {err:#}");
            std::process::exit(1);
        }
    };

    let application = gpui_kit::application().with_assets(gpui_kit::assets::AllAssets);
    integrations::on_open_urls(&application); // [integrations] Mac: Finder and magnet links
    application.run(move |cx| {
            gpui_kit::init(cx);
            watchdog::start(cx); // [steady]
            register_fonts(cx);
            thumbs::init(&data_dir, cx);
            theme::install(None, cx);
            settings::prefs::init(prefs, data_dir.clone(), engine.clone(), cx); // settings branch
            app::bind_keys(cx);
            updates::init(updater.clone(), cx);
            menus::install(cx);
            // Closing the last window quits, which also stops the engine.
            // Settings left open on its own does not keep the app running.
            cx.on_window_closed(|cx, _| {
                if cx.windows().is_empty() || settings::only_settings_left(cx) {
                    drawing::clean_exit();
                    settings::prefs::flush_saves(); // [steady] settings are written in the background
                    cx.quit();
                }
            })
            .detach();

            // Test switch (platform branch): RUSTIUM_TEST_OFFSCREEN=1 opens the window hidden,
            // then offscreen::show moves it off the screen (see offscreen.rs).
            let hidden = offscreen::on() || integrations::offscreen(); // both test switches open hidden, then move off screen
            let options = WindowOptions {
                window_bounds: Some(WindowBounds::centered(None, size(px(1080.), px(700.)), cx)),
                focus: !hidden,
                show: !hidden,
                window_min_size: Some(size(px(760.), px(480.))),
                // Windows 11 glass behind the title bar and sidebar; opaque
                // elsewhere (macOS included).
                window_background: if premium::glass() {
                    WindowBackgroundAppearance::MicaBackdrop
                } else {
                    WindowBackgroundAppearance::Opaque
                },
                // The app draws its own title bar; macOS keeps its native
                // traffic lights, placed to suit the bar.
                titlebar: Some(toolbar::titlebar_options()),
                ..TitleBar::window_options()
            };
            let engine = engine.clone();
            gpui_kit::open_window(options, cx, move |window, cx| {
                window.set_window_title("Rustium Downloader");
                // Settings branch: close to tray, and opening quietly at sign-in.
                settings::system::guard_close(window, cx);
                if background {
                    window.defer(cx, |window, _| window.minimize_window());
                }
                let view = cx.new(|cx| app::RustiumApp::new(engine, window, cx));
                // Test switches (platform branch), for screenshots: RUSTIUM_THEME=dark|light
                // picks the look, RUSTIUM_START_VIEW=dashboard opens the dashboard first.
                if let Ok(theme) = std::env::var("RUSTIUM_THEME") {
                    if (theme == "dark") != cx.theme().is_dark() && matches!(theme.as_str(), "dark" | "light") {
                        theme::toggle(cx);
                    }
                }
                if std::env::var("RUSTIUM_START_VIEW").as_deref() == Ok("dashboard") {
                    view.update(cx, |app, cx| app.open_dashboard(cx));
                }
                if hidden {
                    offscreen::show(window);
                }
                integrations::attach(&view, handoff, window, cx); // [integrations]
                let focus = view.read(cx).focus_handle().clone();
                focus.focus(window, cx);
                view
            })
            .detach_and_log_err(cx);
        });
}
