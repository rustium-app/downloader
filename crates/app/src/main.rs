//! Rustium Downloader: a fast download manager for Mac and Windows, written in Rust.

// A windowed app: no black console window opens alongside it.
#![cfg_attr(windows, windows_subsystem = "windows")]

mod add_dialog;
mod app;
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

use gpui_kit::component::TitleBar;
use gpui_kit::*;
use rustium_engine::{Engine, EngineConfig};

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
    let mut config = EngineConfig::default();
    // Test runs keep their own download list and files apart from the real ones.
    if let Some(dir) = std::env::var_os("RUSTIUM_DATA_DIR") {
        config.data_dir = dir.into();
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
    move_old_data(&config.data_dir);
    let data_dir = config.data_dir.clone();
    let engine = match Engine::new(config) {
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
            register_fonts(cx);
            thumbs::init(&data_dir, cx);
            theme::install(None, cx);
            app::bind_keys(cx);
            menus::install(cx);
            // Closing the last window quits, which also stops the engine.
            cx.on_window_closed(|cx, _| {
                if cx.windows().is_empty() {
                    cx.quit();
                }
            })
            .detach();

            let options = WindowOptions {
                window_bounds: Some(WindowBounds::centered(None, size(px(1080.), px(700.)), cx)),
                // [integrations] RUSTIUM_OFFSCREEN=1 (tests): opens hidden and unfocused,
                // then integrations::attach moves it off screen before showing it.
                focus: !integrations::offscreen(),
                show: !integrations::open_hidden(),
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
                let view = cx.new(|cx| app::RustiumApp::new(engine, window, cx));
                integrations::attach(&view, handoff, window, cx); // [integrations]
                let focus = view.read(cx).focus_handle().clone();
                focus.focus(window, cx);
                view
            })
            .detach_and_log_err(cx);
        });
}
