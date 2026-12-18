//! Settings > General: starting with the computer, closing to the tray,
//! notifications and the language.

use gpui_kit::component::button::Button;
use gpui_kit::component::menu::{DropdownMenu as _, PopupMenuItem};
use gpui_kit::component::Sizable as _;
use gpui_kit::*;

use super::language::{self, LANGUAGES, SYSTEM};
use super::prefs::{self, update};
use super::ui::{card, heading, row, switch};
use super::{Section, SettingsWindow};

pub fn render(_: &mut SettingsWindow, _: &mut Window, cx: &mut Context<SettingsWindow>) -> AnyElement {
    let g = prefs::get(cx).general.clone();
    let system = if cfg!(target_os = "macos") { "Mac" } else { "computer" };
    v_flex_page()
        .child(heading(Section::General.title(), "How Rustium Downloader starts, closes and keeps you posted", cx))
        .child(
            card(Some("Starting and closing"), cx)
                .child(row(
                    true,
                    format!("Start with the {system}"),
                    Some("Opens quietly in the background when you sign in, so downloads pick up again".into()),
                    switch("start-with-computer", g.start_with_computer, |on, _, cx| update(cx, |p| p.general.start_with_computer = on)),
                    cx,
                ))
                .child(row(
                    false,
                    "Close to tray",
                    Some("Closing the window keeps the app and its downloads running".into()),
                    switch("close-to-tray", g.close_to_tray, |on, _, cx| update(cx, |p| p.general.close_to_tray = on)),
                    cx,
                )),
        )
        .child(
            card(Some("Notifications"), cx).child(row(
                true,
                "Tell me when a download finishes",
                Some("A short note in the corner of the window".into()),
                switch("notifications", g.notifications, |on, _, cx| update(cx, |p| p.general.notifications = on)),
                cx,
            )),
        )
        .child(card(None, cx).child(row(
            true,
            "Language",
            Some("The words in the app".into()),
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
            let choices = std::iter::once((SYSTEM, language::label(SYSTEM))).chain(LANGUAGES.iter().map(|l| (l.code, l.name.to_string())));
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
