//! Settings > Help and tour: replay the guided tour, and short help pages
//! for each feature. A page opens in place, with a way back to the list.

use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::{ActiveTheme as _, Sizable as _, StyledExt as _, h_flex, v_flex};
use gpui_kit::*;

use super::help::{self, HelpPage};
use super::page_general::v_flex_page;
use super::ui::{card, heading, row};
use super::{Section, SettingsWindow};
use crate::icons;
use crate::shortcuts::{self, Id};
use crate::{dash_parts, menus, palette, tour};

pub fn render(this: &mut SettingsWindow, _: &mut Window, cx: &mut Context<SettingsWindow>) -> AnyElement {
    let pages = help::pages();
    if let Some(page) = this.help_page.and_then(|ix| pages.get(ix).copied()) {
        return one_page(page, cx);
    }
    let tour_button = Button::new("replay-tour")
        .small()
        .primary()
        .label("Take the tour")
        .tooltip(format!("A one-minute walk around the main window  {}", shortcuts::key(Id::Tour)))
        .on_click(cx.listener(|this, _, _, cx| this.with_main(cx, |app, _, cx| tour::start(app, cx))));
    // [steady] What the app did lately, for the user to paste wherever they choose.
    let report_button = Button::new("copy-report")
        .small()
        .label(if crate::report::just_copied() { "Copied" } else { "Copy a report" })
        .tooltip("Puts the report on the clipboard. Nothing is sent by itself.")
        .on_click(cx.listener(|_, _, _, cx| crate::report::copy(cx)));
    let mut grid = div().grid().grid_cols(2).gap(px(10.));
    for (ix, page) in pages.iter().enumerate() {
        grid = grid.child(tile(ix, page, cx));
    }
    v_flex_page()
        .child(heading(Section::Help.title(), "Short guides to each part of Rustium Downloader", cx))
        .child(card(None, cx).child(row(
            true,
            "The guided tour",
            Some("Points out each part of the main window, one at a time".into()),
            tour_button,
            cx,
        )))
        .child(card(None, cx).child(row(
            true,
            "Something went wrong?",
            Some(
                "Copy a report of what the app did lately and paste it into an email or a message. \
                 It has sites and speeds, never full links, file names or folders."
                    .into(),
            ),
            report_button,
            cx,
        )))
        .child(grid)
        .into_any_element()
}

/// One help page as a tile: its icon, name and what it covers.
fn tile(ix: usize, page: &'static HelpPage, cx: &mut Context<SettingsWindow>) -> impl IntoElement {
    let muted = cx.theme().muted_foreground;
    let dark = cx.theme().is_dark();
    let hover = if dark { white().opacity(0.16) } else { black().opacity(0.14) };
    dash_parts::card(cx)
        .id(("help", ix))
        .p(px(12.))
        .cursor_pointer()
        .hover(move |s| s.border_color(hover))
        .on_click(cx.listener(move |this, _, _, cx| {
            this.help_page = Some(ix);
            cx.notify();
        }))
        .child(
            h_flex()
                .gap(px(10.))
                .child(icons::sized(page.glyph, 18., cx))
                .child(
                    v_flex()
                        .min_w_0()
                        .child(div().text_size(px(13.)).font_medium().truncate().child(page.title))
                        .child(div().text_size(px(11.5)).text_color(muted).truncate().child(page.line)),
                ),
        )
}

/// A help page: its steps, numbered.
fn one_page(page: &'static HelpPage, cx: &mut Context<SettingsWindow>) -> AnyElement {
    let muted = cx.theme().muted_foreground;
    let ramp = palette::download_ramp();
    let steps = page.steps.iter().enumerate().map(|(i, step)| {
        let color = ramp[i.min(ramp.len() - 1)];
        h_flex()
            .items_start()
            .gap(px(12.))
            .px(px(14.))
            .py(px(10.))
            .child(
                div()
                    .flex_shrink_0()
                    .w(px(22.))
                    .text_size(px(15.))
                    .line_height(px(19.))
                    .font_bold()
                    .font_family(palette::FIGURES_FONT)
                    .text_color(color)
                    .child((i + 1).to_string()),
            )
            .child(div().flex_1().min_w_0().text_size(px(13.)).line_height(px(19.)).child(native(step)))
    });
    v_flex_page()
        .child(
            h_flex().child(
                Button::new("help-back")
                    .ghost()
                    .xsmall()
                    .icon(gpui_kit::assets::IconName::ChevronLeft)
                    .label("All guides")
                    .tooltip("Back to the list of guides")
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.help_page = None;
                        cx.notify();
                    })),
            ),
        )
        .child(
            h_flex()
                .gap(px(12.))
                .child(icons::sized(page.glyph, 24., cx))
                .child(heading_text(page, muted)),
        )
        .child(card(None, cx).children(steps))
        .into_any_element()
}

/// Keys in a help step as this system writes them: "Ctrl+Shift+P" stays on
/// Windows and becomes "⇧⌘P" on a Mac.
fn native(step: &str) -> String {
    if cfg!(target_os = "macos") {
        menus::native_keys(&step.replace("Ctrl+Shift+", "\u{21E7}\u{2318}"))
    } else {
        step.to_string()
    }
}

fn heading_text(page: &'static HelpPage, muted: Hsla) -> impl IntoElement {
    v_flex()
        .child(div().text_size(px(20.)).line_height(px(26.)).font_semibold().child(page.title))
        .child(div().text_size(px(12.5)).text_color(muted).child(page.line))
}
