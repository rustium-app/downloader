//! Settings > Shortcuts: the full list with a search field, and a button for
//! the sheet that opens over the main window.

use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::input::Input;
use gpui_kit::component::{Sizable as _, h_flex};
use gpui_kit::*;

use super::page_general::v_flex_page;
use super::ui::heading;
use super::{Section, SettingsWindow};
use crate::icons::{self, Glyph};
use crate::shortcuts::{self, Id};
use crate::shortcut_sheet;

pub fn render(this: &mut SettingsWindow, _: &mut Window, cx: &mut Context<SettingsWindow>) -> AnyElement {
    let query = this.shortcut_search.read(cx).value().to_string();
    let mac = cfg!(target_os = "macos");
    v_flex_page()
        .child(heading(
            Section::Shortcuts.title(),
            if mac { t!("sheet-page-note-mac") } else { t!("sheet-page-note") },
            cx,
        ))
        .child(
            h_flex()
                .gap(px(8.))
                .child(div().flex_1().child(Input::new(&this.shortcut_search).small().prefix(icons::sized(Glyph::Search, 14., cx)).cleanable(true)))
                .child(
                    Button::new("open-sheet")
                        .small()
                        .ghost()
                        .child(icons::with_label(Glyph::Code, t!("sheet-page-open"), cx))
                        .tooltip(t!("sheet-page-open-tip", key = shortcuts::key(Id::Shortcuts)))
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.with_main(cx, |_, window, cx| shortcut_sheet::open(window, cx));
                        })),
                ),
        )
        .child(shortcut_sheet::list(&query, cx))
        .into_any_element()
}
