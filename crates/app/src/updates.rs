//! Automatic updates in the app: starts the checks, shows "Restart to update" in the status bar
//! once an update is downloaded and checked, and adds Check for Updates to the Mac menu.
//!
//! The on/off switch belongs in Settings: `updates::updater(cx).enabled()` and
//! `.set_enabled(bool)` (kept in `<data>/update.json`). The engine does the work
//! (`rustium_engine::update`); the update installs when the app next starts.

use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::{h_flex, Sizable as _};
use gpui_kit::*;
use rustium_engine::update::{Status, Updater};

use crate::icons::{self, Glyph};

actions!(rustium, [CheckForUpdates, RestartToUpdate]);

struct UpdaterGlobal(Updater);

impl Global for UpdaterGlobal {}

/// Keeps the updater for the whole app and starts its background checks.
pub fn init(updater: Updater, cx: &mut App) {
    updater.start();
    cx.set_global(UpdaterGlobal(updater));
    cx.on_action(|_: &CheckForUpdates, cx| updater_of(cx).check_now());
    cx.on_action(|_: &RestartToUpdate, cx| restart(cx));
}

/// The app's updater, for the settings switch and a "Check now" button.
#[allow(dead_code)] // Used by the Settings view once it has the switch.
pub fn updater(cx: &App) -> Updater {
    updater_of(cx).clone()
}

fn updater_of(cx: &App) -> &Updater {
    &cx.global::<UpdaterGlobal>().0
}

/// Quits and starts again into the downloaded update.
pub fn restart(cx: &mut App) {
    match rustium_engine::update::restart_to_update() {
        Ok(()) => {
            crate::drawing::clean_exit();
            cx.quit()
        }
        Err(err) => eprintln!("rustium-downloader: could not restart to update: {err}"),
    }
}

/// The status bar button: "Restart to update" once an update is ready, or a link to a newer
/// release for builds that cannot update themselves. Nothing otherwise.
pub fn status_chip(cx: &App) -> Option<AnyElement> {
    let status = cx.try_global::<UpdaterGlobal>()?.0.status();
    match status {
        Status::Ready { version } => Some(
            Button::new("update-ready")
                .xsmall()
                .ghost()
                .child(h_flex().gap_1().child(icons::sized(Glyph::Retry, 13., cx)).child(t!("update-restart")))
                .tooltip(t!("update-ready-tip", version = version.as_str()))
                .on_click(|_, _, cx| restart(cx))
                .into_any_element(),
        ),
        Status::Available { version, page } => Some(
            Button::new("update-available")
                .xsmall()
                .ghost()
                .child(h_flex().gap_1().child(icons::sized(Glyph::Globe, 13., cx)).child(t!("update-available", version = version.as_str())))
                .tooltip(t!("update-available-tip"))
                .on_click(move |_, _, cx| cx.open_url(&page))
                .into_any_element(),
        ),
        _ => None,
    }
}
