//! Speed limits and connections: one dialog, for everything together or for one download.
//! Numbers are typed or stepped with the arrows (or the Up and Down keys); 0 means no limit.

use std::cell::Cell;
use std::rc::Rc;

use gpui_kit::assets::IconName;
use gpui_kit::base::{Button as StepButton, NumberInput as StepField, NumberStep};
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::dialog::{DialogAction, DialogClose, DialogFooter};
use gpui_kit::component::input::{Input, InputState};
use gpui_kit::component::{ActiveTheme as _, Icon, Sizable as _, StyledExt as _, WindowExt as _, h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use rustium_engine::{DownloadId, Source, SpeedLimits, CONNECTION_CHOICES};

use crate::app::RustiumApp;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Unit {
    Kb,
    Mb,
}

impl Unit {
    pub fn bytes(self) -> u64 {
        match self {
            Unit::Kb => 1_000,
            Unit::Mb => 1_000_000,
        }
    }

    /// The unit's part of its button's element id, the same in every language.
    fn key(self) -> &'static str {
        match self {
            Unit::Kb => "kb",
            Unit::Mb => "mb",
        }
    }

    fn label(self) -> String {
        match self {
            Unit::Kb => t!("limits-unit-kb"),
            Unit::Mb => t!("limits-unit-mb"),
        }
    }

    fn tip(self) -> String {
        match self {
            Unit::Kb => t!("limits-unit-kb-tip"),
            Unit::Mb => t!("limits-unit-mb-tip"),
        }
    }

    /// One press of an arrow: 50 KB/s or 1 MB/s.
    fn step(self) -> f64 {
        match self {
            Unit::Kb => 50.,
            Unit::Mb => 1.,
        }
    }
}

/// What the dialog is setting limits for.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Target {
    All,
    One(DownloadId),
}

/// The number and unit that show a limit best: whole MB/s when it is one, else KB/s.
pub fn split(bps: u64) -> (u64, Unit) {
    if bps.is_multiple_of(Unit::Mb.bytes()) {
        (bps / Unit::Mb.bytes(), Unit::Mb)
    } else {
        (bps.div_ceil(Unit::Kb.bytes()), Unit::Kb)
    }
}

/// Bytes per second for a typed number; anything that is not a number is no limit.
pub fn to_bps(text: &str, unit: Unit) -> u64 {
    let n = text.trim().parse::<f64>().unwrap_or(0.);
    if n.is_finite() && n > 0. { (n * unit.bytes() as f64).round() as u64 } else { 0 }
}

/// One limit: its number field and unit.
pub struct Field {
    pub input: Entity<InputState>,
    pub unit: Rc<Cell<Unit>>,
}

impl Field {
    fn new(window: &mut Window, cx: &mut Context<RustiumApp>) -> Self {
        let unit = Rc::new(Cell::new(Unit::Mb));
        let step_unit = unit.clone();
        let input = cx.new(|cx| {
            InputState::new(window, cx)
                .default_value("0")
                .min(0.)
                .max(999_999.)
                .step(NumberStep::by_value(move |_, _, _| step_unit.get().step()))
        });
        Self { input, unit }
    }

    fn bps(&self, cx: &App) -> u64 {
        to_bps(&self.input.read(cx).value(), self.unit.get())
    }

    fn show(&self, bps: u64, window: &mut Window, cx: &mut App) {
        let (n, unit) = split(bps);
        self.unit.set(unit);
        self.input.update(cx, |state, cx| state.set_value(n.to_string(), window, cx));
    }

    /// Changes the unit and keeps the speed the same.
    fn set_unit(&self, unit: Unit, window: &mut Window, cx: &mut App) {
        if self.unit.get() == unit {
            return;
        }
        let bps = self.bps(cx);
        self.unit.set(unit);
        let n = if bps == 0 { 0 } else { bps.div_ceil(unit.bytes()) };
        self.input.update(cx, |state, cx| state.set_value(n.to_string(), window, cx));
    }
}

pub struct Form {
    pub down: Field,
    pub up: Field,
    pub target: Target,
    /// Connections picked for a web download; None is automatic.
    pub connections: Option<u8>,
}

impl Form {
    pub fn new(window: &mut Window, cx: &mut Context<RustiumApp>) -> Self {
        Self { down: Field::new(window, cx), up: Field::new(window, cx), target: Target::All, connections: None }
    }
}

/// A number field with up and down arrows on its right.
fn stepper(key: &'static str, field: &Field, window: &Window, cx: &App) -> impl IntoElement {
    let t = cx.theme();
    let focused = field.input.read(cx).focus_handle(cx).is_focused(window);
    let (fg, hover, pressed) = (t.muted_foreground, t.input.opacity(0.45), t.input.opacity(0.7));
    let arrow = move |button: StepButton, icon: IconName| {
        button
            .flex()
            .items_center()
            .justify_center()
            .w(px(26.))
            .text_color(fg)
            .hover(move |s| s.bg(hover))
            .active(move |s| s.bg(pressed))
            .child(Icon::new(icon).xsmall())
    };
    let (input, unit) = (field.input.clone(), field.unit.clone());
    div()
        .id(key)
        // The wheel turns the number by the unit's step, like the arrows.
        .on_scroll(move |event, window, cx| {
            let steps = crate::wheel::steps(event);
            if steps == 0 {
                return;
            }
            cx.stop_propagation();
            input.update(cx, |state, cx| {
                let now = state.value().trim().parse::<f64>().unwrap_or(0.);
                let next = crate::wheel::nudge(now, steps, unit.get().step(), (0., 999_999.));
                // "2.5" stays a half; whole numbers show no decimals.
                state.set_value(format!("{}", (next * 100.).round() / 100.), window, cx);
            });
        })
        .w(px(132.))
        .h(px(36.))
        .rounded(t.radius)
        .border_1()
        .border_color(if focused { t.ring } else { t.input })
        .bg(t.background)
        .overflow_hidden()
        .child(
            StepField::new(&field.input)
                .controls_right()
                .size_full()
                .increment_button(move |b| arrow(b, IconName::ChevronUp).border_l_1().border_color(hover))
                .decrement_button(move |b| arrow(b, IconName::ChevronDown).border_l_1().border_t_1().border_color(hover))
                .input(Input::new(&field.input).appearance(false).h_full()),
        )
}

/// "KB/s | MB/s", the chosen one filled.
fn unit_switch(key: &'static str, download: bool, field: &Field, view: &Entity<RustiumApp>) -> impl IntoElement {
    let current = field.unit.get();
    h_flex().gap_1().children([Unit::Kb, Unit::Mb].map(|unit| {
        let view = view.clone();
        let id = SharedString::from(format!("{key}-{}", unit.key()));
        let button = Button::new(id).small().label(unit.label()).tooltip(unit.tip());
        let button = if unit == current { button.primary() } else { button.outline() };
        button.on_click(move |_, window, cx| {
            view.update(cx, |this, cx| {
                let field = if download { &this.limits.down } else { &this.limits.up };
                field.set_unit(unit, window, cx);
                cx.notify();
            });
            window.refresh();
        })
    }))
}

#[allow(clippy::too_many_arguments)]
fn limit_row(
    label: String,
    icon: IconName,
    key: &'static str,
    download: bool,
    field: &Field,
    view: &Entity<RustiumApp>,
    window: &Window,
    cx: &App,
) -> impl IntoElement {
    let t = cx.theme();
    h_flex()
        .gap_3()
        .child(
            h_flex()
                .w(px(110.))
                .gap_2()
                .child(Icon::new(icon).small().text_color(t.muted_foreground))
                .child(div().text_sm().font_medium().child(label)),
        )
        .child(stepper(key, field, window, cx))
        .child(unit_switch(key, download, field, view))
}

/// The 2, 4, 6, 8 choice for a web download.
fn connections_row(current: Option<u8>, automatic: u8, view: &Entity<RustiumApp>, cx: &App) -> impl IntoElement {
    let t = cx.theme();
    let choice = |choice: Option<u8>, label: String| {
        let view = view.clone();
        // The element id stays the same in every language.
        let id = SharedString::from(match choice {
            Some(n) => format!("conns-{n}"),
            None => "conns-Auto".to_string(),
        });
        let tip = match choice {
            Some(n) => t!("limits-connections-tip", count = n),
            None => t!("limits-connections-auto-tip"),
        };
        let button = Button::new(id).small().label(label).tooltip(tip);
        let button = if choice == current { button.primary() } else { button.outline() };
        button.on_click(move |_, window, cx| {
            view.update(cx, |this, cx| {
                this.limits.connections = choice;
                cx.notify();
            });
            window.refresh();
        })
    };
    v_flex()
        .gap_2()
        .child(
            h_flex()
                .gap_3()
                .child(
                    h_flex()
                        .w(px(110.))
                        .gap_2()
                        .child(crate::icons::sized(crate::icons::Glyph::Connections, 16., cx))
                        .child(div().text_sm().font_medium().child(t!("limits-connections"))),
                )
                .child(
                    h_flex()
                        .gap_1()
                        .child(choice(None, t!("limits-connections-auto")))
                        .children(CONNECTION_CHOICES.map(|n| choice(Some(n), n.to_string()))),
                ),
        )
        .child(div().text_xs().text_color(t.muted_foreground).child(t!("limits-connections-note", count = automatic)))
}

pub fn open(app: &mut RustiumApp, target: Target, window: &mut Window, cx: &mut Context<RustiumApp>) {
    let (limits, connections) = match target {
        Target::All => (app.engine.global_limits(), None),
        Target::One(id) => match app.downloads.iter().find(|d| d.id == id) {
            Some(d) => (SpeedLimits { down_bps: d.down_limit_bps, up_bps: d.up_limit_bps }, d.connections_limit),
            None => return,
        },
    };
    app.limits.target = target;
    app.limits.connections = connections;
    app.limits.down.show(limits.down_bps, window, cx);
    app.limits.up.show(limits.up_bps, window, cx);
    app.limits.down.input.update(cx, |state, cx| state.focus(window, cx));

    let view = cx.entity();
    window.open_dialog(cx, move |dialog, window, cx| {
        let muted = cx.theme().muted_foreground;
        let this = view.read(cx);
        let form = &this.limits;
        let one = match form.target {
            Target::One(id) => this.downloads.iter().find(|d| d.id == id),
            Target::All => None,
        };
        let torrent = one.is_some_and(|d| d.source == Source::Torrent);
        let web = one.is_some_and(|d| d.source == Source::Http);
        let subject = match one {
            Some(d) => d.file_name.clone(),
            None => t!("limits-all-downloads"),
        };
        let note = if torrent {
            // A torrent's limits can't go below 16 KB/s.
            t!("limits-note-torrent", least = crate::format::limit(16_000))
        } else if web {
            t!("limits-note-web")
        } else {
            t!("limits-note-all")
        };
        let body = v_flex()
            .gap_4()
            .child(div().text_sm().text_color(muted).truncate().child(subject))
            .child(
                v_flex()
                    .gap_3()
                    .child(limit_row(t!("limits-download"), IconName::ArrowDown, "limit-down", true, &form.down, &view, window, cx))
                    .when(!web, |this| {
                        this.child(limit_row(t!("limits-upload"), IconName::ArrowUp, "limit-up", false, &form.up, &view, window, cx))
                    }),
            )
            .child(div().text_xs().text_color(muted).child(t!("limits-help", note = note)))
            .when(web, |this| {
                this.child(connections_row(form.connections, view.read(cx).engine.default_connections(), &view, cx))
            });
        dialog
            .title(t!("limits-title"))
            .w(px(500.))
            .on_ok({
                let view = view.clone();
                move |_, _, cx| {
                    view.update(cx, |this, cx| this.apply_limits(cx));
                    true
                }
            })
            .child(body)
            .footer(
                DialogFooter::new()
                    .gap_2()
                    .justify_between()
                    .child(Button::new("no-limit").ghost().label(t!("limits-no-limit")).tooltip(t!("limits-no-limit-tip")).on_click({
                        let view = view.clone();
                        move |_, window, cx| {
                            view.update(cx, |this, cx| {
                                this.limits.down.show(0, window, cx);
                                this.limits.up.show(0, window, cx);
                                cx.notify();
                            });
                        }
                    }))
                    .child(
                        h_flex()
                            .gap_2()
                            .child(DialogClose::new().child(Button::new("cancel").outline().label(t!("limits-cancel")).tooltip_with_action(t!("limits-cancel"), &gpui_kit::base::actions::Cancel, Some("Dialog"))))
                            .child(DialogAction::new().child(Button::new("apply").primary().label(t!("limits-apply")).tooltip_with_action(t!("limits-apply"), &gpui_kit::base::actions::Confirm { secondary: false }, Some("Dialog")))),
                    ),
            )
    });
}

impl RustiumApp {
    /// Applies what the dialog shows to its target.
    fn apply_limits(&mut self, cx: &mut Context<Self>) {
        let limits = SpeedLimits { down_bps: self.limits.down.bps(cx), up_bps: self.limits.up.bps(cx) };
        match self.limits.target {
            Target::All => self.engine.set_global_limits(limits),
            Target::One(id) => {
                let web = self.downloads.iter().any(|d| d.id == id && d.source == Source::Http);
                // A web download has no upload, so its upload limit stays as it was.
                self.engine.set_limits(id, if web { SpeedLimits { up_bps: 0, ..limits } } else { limits });
                if web {
                    self.engine.set_connections(id, self.limits.connections);
                }
            }
        }
        self.refresh(cx);
    }
}

#[cfg(test)]
mod tests {
    use super::{split, to_bps, Unit};

    #[test]
    fn limits_show_in_the_natural_unit() {
        assert_eq!(split(0), (0, Unit::Mb));
        assert_eq!(split(2_000_000), (2, Unit::Mb));
        assert_eq!(split(250_000), (250, Unit::Kb));
        assert_eq!(split(1_500_000), (1500, Unit::Kb));
    }

    #[test]
    fn typed_numbers_become_bytes_per_second() {
        assert_eq!(to_bps("500", Unit::Kb), 500_000);
        assert_eq!(to_bps(" 2 ", Unit::Mb), 2_000_000);
        assert_eq!(to_bps("1.5", Unit::Mb), 1_500_000);
        assert_eq!(to_bps("0", Unit::Mb), 0);
        assert_eq!(to_bps("", Unit::Kb), 0);
        assert_eq!(to_bps("-3", Unit::Kb), 0);
    }
}
