//! Settings > General: starting with the computer, closing to the tray,
//! notifications and the language.

use gpui_kit::component::button::Button;
use gpui_kit::component::menu::{DropdownMenu as _, PopupMenuItem};
use gpui_kit::component::Sizable as _;
use gpui_kit::*;

use super::language::{self, SYSTEM};
use super::prefs::{self, update};
use super::ui::{card, heading, row, switch};
use super::{Section, SettingsWindow};

pub fn render(_: &mut SettingsWindow, _: &mut Window, cx: &mut Context<SettingsWindow>) -> AnyElement {
    let g = prefs::get(cx).general.clone();
    let start_with = if cfg!(target_os = "macos") { t!("settings-general-start-mac") } else { t!("settings-general-start-computer") };
    v_flex_page()
        .child(heading(Section::General.title(), t!("settings-general-line"), cx))
        .child(
            card(Some(t!("settings-general-starting")), cx)
                .child(row(
                    true,
                    start_with,
                    Some(t!("settings-general-start-note").into()),
                    switch("start-with-computer", g.start_with_computer, |on, _, cx| update(cx, |p| p.general.start_with_computer = on)),
                    cx,
                ))
                .child(row(
                    false,
                    t!("settings-general-tray"),
                    Some(t!("settings-general-tray-note").into()),
                    switch("close-to-tray", g.close_to_tray, |on, _, cx| update(cx, |p| p.general.close_to_tray = on)),
                    cx,
                )),
        )
        .child(
            card(Some(t!("settings-general-notifications")), cx).child(row(
                true,
                t!("settings-general-notify"),
                Some(t!("settings-general-notify-note").into()),
                switch("notifications", g.notifications, |on, _, cx| update(cx, |p| p.general.notifications = on)),
                cx,
            )),
        )
        .child(card(None, cx).child(row(
            true,
            t!("settings-general-language"),
            Some(t!("settings-general-language-note").into()),
            language_picker(&g.language),
            cx,
        )))
        .into_any_element()
}

/// The pages stack their cards with even gaps.
pub fn v_flex_page() -> Div {
    gpui_kit::component::v_flex().gap(px(14.))
}

/// A menu of every language the app has, plus following the computer.
fn language_picker(current: &str) -> impl IntoElement {
    let current = current.to_string();
    Button::new("language")
        .outline()
        .xsmall()
        .label(language::label(&current))
        .dropdown_caret(true)
        .dropdown_menu(move |mut menu, _, _| {
            let choices = std::iter::once((SYSTEM, language::label(SYSTEM))).chain(language::available().into_iter().map(|l| (l.code, l.name.to_string())));
            for (code, name) in choices {
                menu = menu.item(
                    PopupMenuItem::new(name)
                        .checked(code == current)
                        .on_click(move |_, _, cx| update(cx, |p| p.general.language = code.to_string())),
                );
            }
            menu
        })
}
