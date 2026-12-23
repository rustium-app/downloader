//! Source-list sidebar, Finder style: the dashboard, library filters, file
//! kinds and the networks Rustium Downloader can use, each with a switch;
//! Settings on its own at the foot, under a thin line level with the status
//! bar's.
//! The rows are drawn here rather than with the kit's sidebar, so they carry
//! Rustium's own coloured icons.

use gpui_kit::component::switch::Switch;
use gpui_kit::component::{ActiveTheme as _, Sizable as _, StyledExt as _, h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use rustium_engine::FileKind;

use crate::app::{Filter, RustiumApp};
use crate::icons::{self, Glyph};
use crate::tour::{self, Target};
use crate::{format, premium, theme};

const KINDS: [FileKind; 6] = [
    FileKind::Video,
    FileKind::Music,
    FileKind::Document,
    FileKind::Archive,
    FileKind::Program,
    FileKind::Image,
];

/// Width of the sidebar.
const WIDTH: f32 = 236.;
/// Height of one row.
const ROW: f32 = 32.;

pub fn render(app: &RustiumApp, _: &mut Window, cx: &mut Context<RustiumApp>) -> impl IntoElement {
    let targets = app.tour_targets.clone();
    let t = cx.theme();
    let glass = premium::glass();
    let (bg, edge) = (t.sidebar, t.sidebar_border);

    let mut list = v_flex()
        .id("sidebar")
        .flex_1()
        .min_h_0()
        .px_3()
        .py_2()
        .overflow_y_scroll()
        .child(heading(t!("sidebar-library"), cx))
        .child(dashboard_row(app, cx))
        .child(speed_test_row(app, cx))
        .child(filter_row(app, Filter::All, Glyph::Inbox, cx))
        .child(filter_row(app, Filter::Active, Glyph::Download, cx))
        .child(filter_row(app, Filter::Completed, Glyph::Done, cx))
        .child(heading(t!("sidebar-kinds"), cx));
    for kind in KINDS {
        list = list.child(filter_row(app, Filter::Kind(kind), theme::kind_icon(kind), cx));
    }
    list = list.child(heading(t!("sidebar-networks"), cx));
    for (ix, net) in app.networks.iter().enumerate() {
        let row = network_row(net.id.clone(), net.name.clone(), net.kind, net.enabled, net.speed_bps, cx);
        // Settings branch: Ctrl+Alt+1 to 5 switch the first five networks.
        let row = match ix {
            0..5 => row.tooltip(crate::shortcuts::labelled(
                t!("sidebar-network-tip", name = net.name.as_str()),
                crate::shortcuts::Id::Network(ix as u8 + 1),
            )),
            _ => row,
        };
        list = list.child(row);
    }
    let column = v_flex()
        .w(px(WIDTH))
        .h_full()
        .flex_shrink_0()
        // On Windows 11 the sidebar is clear glass; the content layer's edge
        // separates the two.
        .when(!glass, |this| this.bg(bg).border_r_1().border_color(edge))
        .child(list)
        .child(settings_foot(cx));
    tour::mark(div().h_full().flex_shrink_0().child(column), Target::Sidebar, &targets)
}

/// Settings, on its own in the bottom-left corner: a sidebar row under a thin
/// line, as tall as the status bar beside it so the two lines meet.
fn settings_foot(cx: &mut Context<RustiumApp>) -> Div {
    use crate::shortcuts::{self, Id};
    let line = cx.theme().status_bar_border;
    div()
        .flex_shrink_0()
        .h(px(crate::status_bar::HEIGHT))
        .px_3()
        .flex()
        .items_center()
        .border_t_1()
        .border_color(line)
        .child(
            row("settings-item", Glyph::Control, shortcuts::get(Id::Settings).text(), false, cx)
                .tooltip(shortcuts::tooltip(Id::Settings))
                .cursor_pointer()
                .on_click(cx.listener(|this, _, window, cx| crate::settings::open(this, None, window, cx))),
        )
}

/// A group's small heading.
fn heading(label: String, cx: &App) -> Div {
    let t = cx.theme();
    div()
        .mt_1()
        .px_2()
        .h(px(28.))
        .flex()
        .items_center()
        .text_xs()
        .text_color(t.sidebar_foreground.opacity(0.7))
        .child(label)
}

/// One row: its icon, its name and what sits at its end. The chosen row
/// carries the sidebar's accent; the others light up under the pointer.
fn row(id: impl Into<ElementId>, glyph: Glyph, label: impl Into<SharedString>, active: bool, cx: &App) -> Stateful<Div> {
    let t = cx.theme();
    let (accent, accent_fg) = (t.sidebar_accent, t.sidebar_accent_foreground);
    h_flex()
        .id(id.into())
        .w_full()
        .h(px(ROW))
        .px_2()
        .gap_2()
        .rounded(t.radius)
        .text_sm()
        .text_color(t.sidebar_foreground)
        .map(|this| {
            if active {
                this.bg(accent).font_medium().text_color(accent_fg)
            } else {
                this.hover(move |s| s.bg(accent.opacity(0.8)).text_color(accent_fg))
            }
        })
        .child(icons::glyph(glyph, cx))
        .child(div().flex_1().min_w_0().truncate().child(label.into()))
}

fn dashboard_row(app: &RustiumApp, cx: &mut Context<RustiumApp>) -> Stateful<Div> {
    row("dashboard-item", Glyph::Dashboard, t!("sidebar-dashboard"), app.on_dashboard(), cx)
        .tooltip(crate::shortcuts::tooltip(crate::shortcuts::Id::Dashboard))
        .cursor_pointer()
        .on_click(cx.listener(|this, _, _, cx| this.open_dashboard(cx)))
}

fn speed_test_row(app: &RustiumApp, cx: &mut Context<RustiumApp>) -> Stateful<Div> {
    row("speed-test-item", Glyph::Speed, t!("sidebar-speed-test"), app.on_speed_test(), cx)
        .tooltip(crate::shortcuts::tooltip(crate::shortcuts::Id::SpeedTest))
        .cursor_pointer()
        .on_click(cx.listener(|this, _, _, cx| this.open_speed_test(cx)))
}

fn filter_row(app: &RustiumApp, filter: Filter, glyph: Glyph, cx: &mut Context<RustiumApp>) -> Stateful<Div> {
    let count = app.count(filter);
    let muted = cx.theme().muted_foreground;
    let id = match filter {
        Filter::All => "all".to_string(),
        Filter::Active => "active".to_string(),
        Filter::Completed => "completed".to_string(),
        // Not the shown name, which changes with the language.
        Filter::Kind(kind) => format!("kind-{kind:?}"),
    };
    // Stream mode lists everything that can be streamed, so All Downloads lights.
    let active = if app.stream_select { filter == Filter::All } else { app.filter == filter && app.on_list() };
    row(SharedString::from(id), glyph, filter.title(), active, cx)
        // Settings branch: Ctrl+1 to Ctrl+9 pick the rows.
        .tooltip(crate::shortcuts::labelled(filter.title(), match filter {
            Filter::All => crate::shortcuts::Id::All,
            Filter::Active => crate::shortcuts::Id::Active,
            Filter::Completed => crate::shortcuts::Id::Completed,
            Filter::Kind(FileKind::Video) => crate::shortcuts::Id::Videos,
            Filter::Kind(FileKind::Music) => crate::shortcuts::Id::Music,
            Filter::Kind(FileKind::Document) => crate::shortcuts::Id::Documents,
            Filter::Kind(FileKind::Archive) => crate::shortcuts::Id::Archives,
            Filter::Kind(FileKind::Program) => crate::shortcuts::Id::Programs,
            Filter::Kind(_) => crate::shortcuts::Id::Images,
        }))
        .cursor_pointer()
        .on_click(cx.listener(move |this, _, _, cx| this.set_filter(filter, cx)))
        .when(count > 0, |this| this.child(div().text_xs().text_color(muted).child(count.to_string())))
}

/// A network: its speed while it carries data, and a switch to leave it out.
fn network_row(
    id: rustium_engine::NetworkId,
    name: String,
    kind: rustium_engine::NetworkKind,
    enabled: bool,
    speed: u64,
    cx: &mut Context<RustiumApp>,
) -> Stateful<Div> {
    let muted = cx.theme().muted_foreground;
    let view = cx.entity();
    row(SharedString::from(format!("net-{}", id.0)), theme::network_icon(kind), name, false, cx).child(
        h_flex()
            .gap_2()
            .when(speed > 0, |this| this.child(div().text_xs().text_color(muted).child(format::speed(speed))))
            .child(
                Switch::new(SharedString::from(format!("net-switch-{}", id.0)))
                    .xsmall()
                    .checked(enabled)
                    .on_click(move |checked, window, cx| {
                        let checked = *checked;
                        view.update(cx, |this, cx| this.set_network_enabled(&id, checked, window, cx));
                    }),
            ),
    )
}
