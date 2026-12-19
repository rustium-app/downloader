//! The shortcuts sheet: every key from `shortcuts::ALL`, grouped and
//! searchable. Opens over the main window with Ctrl+/ (⌘/ on a Mac) and
//! fills Settings > Shortcuts.

use gpui_kit::component::input::{Input, InputEvent, InputState};
use gpui_kit::component::kbd::Kbd;
use gpui_kit::component::{ActiveTheme as _, Sizable as _, StyledExt as _, WindowExt as _, h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use crate::icons::{self, Glyph};
use crate::shortcuts::{self, Group, Shortcut};

/// The shortcuts that match a search, in list order.
pub fn matching(query: &str) -> Vec<&'static Shortcut> {
    let words: Vec<String> = query.split_whitespace().map(str::to_lowercase).collect();
    shortcuts::ALL
        .iter()
        .filter(|s| s.applies_here())
        .filter(|s| {
            let hay = format!("{} {} {}", s.text(), s.display(), s.group.title()).to_lowercase();
            words.iter().all(|w| hay.contains(w.as_str()))
        })
        .collect()
}

/// The grouped list, as cards of rows with the key on the right.
pub fn list(query: &str, cx: &App) -> Div {
    let found = matching(query);
    let muted = cx.theme().muted_foreground;
    let dark = cx.theme().is_dark();
    let line = if dark { white().opacity(0.07) } else { black().opacity(0.07) };
    let mut out = v_flex().gap(px(12.));
    if found.is_empty() {
        return out.child(div().py(px(20.)).text_center().text_size(px(12.5)).text_color(muted).child(t!("sheet-no-match")));
    }
    for group in Group::ALL {
        let rows: Vec<_> = found.iter().filter(|s| s.group == group).collect();
        if rows.is_empty() {
            continue;
        }
        out = out.child(
            crate::dash_parts::card(cx)
                .p(px(0.))
                .gap(px(0.))
                .child(div().px(px(14.)).pt(px(12.)).pb(px(6.)).text_size(px(12.5)).font_semibold().child(group.title()))
                .children(rows.iter().enumerate().map(|(ix, s)| {
                    h_flex()
                        .px(px(14.))
                        .h(px(34.))
                        .justify_between()
                        .when(ix > 0, |this| this.border_t_1().border_color(line))
                        .child(div().text_size(px(12.5)).child(s.text()))
                        .child(Kbd::label(s.display()))
                })),
        );
    }
    out
}

/// The sheet's content: a search field over the list.
pub struct Sheet {
    search: Entity<InputState>,
    _sub: Subscription,
}

impl Sheet {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let search = cx.new(|cx| InputState::new(window, cx).placeholder(t!("sheet-search-placeholder")));
        let sub = cx.subscribe(&search, |_, _, event: &InputEvent, cx| {
            if matches!(event, InputEvent::Change) {
                cx.notify();
            }
        });
        Sheet { search, _sub: sub }
    }
}

impl Render for Sheet {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let query = self.search.read(cx).value().to_string();
        v_flex()
            .gap(px(12.))
            .child(Input::new(&self.search).small().prefix(icons::sized(Glyph::Search, 14., cx)).cleanable(true))
            .child(div().id("sheet-list").max_h(px(460.)).overflow_y_scroll().child(list(&query, cx)))
    }
}

/// Opens the sheet over the main window.
pub fn open(window: &mut Window, cx: &mut App) {
    let sheet = cx.new(|cx| Sheet::new(window, cx));
    let focus = sheet.read(cx).search.clone();
    window.open_dialog(cx, move |dialog, _, cx| {
        dialog
            .title(
                h_flex()
                    .gap(px(8.))
                    .child(icons::sized(Glyph::Code, 16., cx))
                    .child(t!("sheet-title"))
                    .child(div().text_size(px(11.)).text_color(cx.theme().muted_foreground).child(shortcuts::key(shortcuts::Id::Shortcuts))),
            )
            .w(px(600.))
            .child(sheet.clone())
    });
    focus.update(cx, |state, cx| state.focus(window, cx));
}

#[cfg(test)]
mod tests {
    use super::matching;

    #[test]
    fn search_finds_by_label_and_key() {
        assert!(matching("pause").iter().any(|s| s.text() == "Pause all"));
        assert!(matching("").len() > 30);
        assert!(matching("zzzz").is_empty());
    }
}
