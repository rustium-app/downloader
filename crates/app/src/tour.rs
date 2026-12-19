//! Guided tour: a short walk through the main parts of the window. It runs
//! once on first launch and again from the "?" button. Each step dims the
//! window except the part it is about, with a card that explains it.

use std::cell::RefCell;
use std::collections::HashMap;
use std::path::PathBuf;
use std::rc::Rc;

use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::StyledExt as _;
use gpui_kit::component::{ActiveTheme as _, ElementExt as _, Sizable as _, h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use crate::app::RustiumApp;

/// Parts of the window a step can point at.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Target {
    AddLink,
    Paste,
    PauseResume,
    Tv,
    Search,
    Help,
    Sidebar,
    List,
}

/// Where each part was drawn in the last frame, filled in as the window paints.
pub type Targets = Rc<RefCell<HashMap<Target, Bounds<Pixels>>>>;

struct Step {
    /// Parts to light up together; none for a card in the middle.
    targets: &'static [Target],
    /// Message ids of the card's title and words.
    title: &'static str,
    body: &'static str,
}

const STEPS: &[Step] = &[
    Step {
        targets: &[],
        title: "tour-welcome-title",
        body: "tour-welcome",
    },
    Step {
        targets: &[Target::AddLink],
        title: "tour-add-title",
        body: "tour-add",
    },
    Step {
        targets: &[Target::Paste],
        title: "tour-paste-title",
        body: "tour-paste",
    },
    Step {
        targets: &[Target::PauseResume],
        title: "tour-pause-title",
        body: "tour-pause",
    },
    Step {
        targets: &[Target::Tv],
        title: "tour-tv-title",
        body: "tour-tv",
    },
    Step {
        targets: &[Target::Search],
        title: "tour-search-title",
        body: "tour-search",
    },
    Step {
        targets: &[Target::Sidebar],
        title: "tour-sidebar-title",
        body: "tour-sidebar",
    },
    Step {
        targets: &[Target::List],
        title: "tour-details-title",
        body: "tour-details",
    },
    Step {
        targets: &[Target::Help],
        title: "tour-replay-title",
        body: "tour-replay",
    },
];

/// Wraps `el` so the tour knows where it is on screen.
pub fn mark<E: ParentElement + Sized>(el: E, target: Target, targets: &Targets) -> E {
    let targets = targets.clone();
    el.on_prepaint(move |bounds, _, _| {
        targets.borrow_mut().insert(target, bounds);
    })
}

/// A marker file in the app's data folder: present once the tour was seen.
fn seen_marker() -> PathBuf {
    crate::data_dir().join("tour-seen")
}

/// Whether to start the tour on launch: only the first time.
pub fn first_run() -> bool {
    !seen_marker().exists()
}

/// Ends the tour and remembers it was seen.
pub fn finish(app: &mut RustiumApp, cx: &mut Context<RustiumApp>) {
    app.tour = None;
    let _ = std::fs::write(seen_marker(), b"");
    cx.notify();
}

pub fn start(app: &mut RustiumApp, cx: &mut Context<RustiumApp>) {
    app.tour = Some(0);
    cx.notify();
}

pub fn go(app: &mut RustiumApp, step: usize, cx: &mut Context<RustiumApp>) {
    if step >= STEPS.len() {
        finish(app, cx);
    } else {
        app.tour = Some(step);
        cx.notify();
    }
}

pub fn render(app: &RustiumApp, ix: usize, window: &mut Window, cx: &mut Context<RustiumApp>) -> impl IntoElement {
    let step = &STEPS[ix.min(STEPS.len() - 1)];
    let viewport = window.viewport_size();
    let hole = {
        let marks = app.tour_targets.borrow();
        step.targets
            .iter()
            .filter_map(|t| marks.get(t).copied())
            .reduce(|a, b| a.union(&b))
    };
    if !step.targets.is_empty() && hole.is_none() {
        // The part hasn't been drawn yet; look again next frame.
        window.request_animation_frame();
    }
    let t = cx.theme();
    let (ring, card_bg, border, muted) = (t.primary, t.popover, t.border, t.muted_foreground);
    let dim = hsla(0., 0., 0., 0.58);
    let pad = px(6.);
    let card_w = px(340.);
    let gap = px(14.);

    let mut layer = div()
        .id("tour")
        .absolute()
        .top_0()
        .left_0()
        .w(viewport.width).h(viewport.height)
        // Nothing behind the tour reacts while it is open.
        .occlude();

    // The dimmed window with a cut-out around the highlighted part.
    match hole {
        Some(h) => {
            let (x0, y0) = (h.origin.x - pad, h.origin.y - pad);
            let (x1, y1) = (h.origin.x + h.size.width + pad, h.origin.y + h.size.height + pad);
            layer = layer
                .child(div().absolute().left_0().top_0().w(viewport.width).h(y0.max(px(0.))).bg(dim))
                .child(div().absolute().left_0().top(y1).w(viewport.width).h((viewport.height - y1).max(px(0.))).bg(dim))
                .child(div().absolute().left_0().top(y0).w(x0.max(px(0.))).h(y1 - y0).bg(dim))
                .child(div().absolute().left(x1).top(y0).w((viewport.width - x1).max(px(0.))).h(y1 - y0).bg(dim))
                .child(
                    div()
                        .absolute()
                        .left(x0)
                        .top(y0)
                        .w(x1 - x0)
                        .h(y1 - y0)
                        .rounded(px(10.))
                        .border_2()
                        .border_color(ring),
                );
        }
        None => layer = layer.child(div().absolute().top_0().left_0().w(viewport.width).h(viewport.height).bg(dim)),
    }

    // The card sits below a part in the top half of the window and above one
    // in the bottom half, kept inside the window.
    let card = v_flex()
        .absolute()
        .w(card_w)
        .p_4()
        .gap_2()
        .rounded(px(12.))
        .bg(card_bg)
        .border_1()
        .border_color(border)
        .shadow_lg()
        .child(div().text_xs().text_color(muted).child(t!("tour-step-count", step = ix + 1, total = STEPS.len())))
        .child(div().text_base().font_semibold().child(crate::icons::with_wordmark(&crate::i18n::text(step.title, None), 15., cx)))
        .child(div().text_sm().text_color(muted).child(crate::menus::native_keys(&crate::i18n::text(step.body, None))))
        .child(buttons(ix, cx));
    let card = match hole {
        // A tall part (the sidebar, the list): beside it if there is room,
        // otherwise inside it near the bottom.
        Some(h) if h.size.height > viewport.height * 0.45 => {
            let right = h.origin.x + h.size.width + pad + gap;
            if viewport.width - right > card_w + px(16.) {
                card.left(right).top(h.center().y - px(90.))
            } else {
                card.left(h.center().x - card_w / 2.).bottom(viewport.height - (h.origin.y + h.size.height) + px(28.))
            }
        }
        Some(h) => {
            let left = (h.center().x - card_w / 2.).clamp(px(16.), viewport.width - card_w - px(16.));
            if h.center().y < viewport.height / 2. {
                card.left(left).top(h.origin.y + h.size.height + pad + gap)
            } else {
                card.left(left).bottom(viewport.height - h.origin.y + pad + gap)
            }
        }
        None => card.left((viewport.width - card_w) / 2.).top(viewport.height * 0.32),
    };
    deferred(layer.child(card)).with_priority(2)
}

fn buttons(ix: usize, cx: &mut Context<RustiumApp>) -> impl IntoElement {
    let last = ix + 1 == STEPS.len();
    let next_label = match ix {
        0 => t!("tour-start"),
        _ if last => t!("tour-finish"),
        _ => t!("tour-next"),
    };
    let skip_label = if ix == 0 { t!("tour-not-now") } else { t!("tour-skip") };
    h_flex()
        .pt_2()
        .justify_between()
        .child(
            Button::new("tour-skip")
                .ghost()
                .small()
                .label(skip_label.clone())
                .tooltip_with_action(skip_label, &crate::shortcuts::Back, Some(crate::app::CONTEXT))
                .on_click(cx.listener(|this, _, _, cx| finish(this, cx))),
        )
        .child(
            h_flex()
                .gap_2()
                .when(ix > 0, |this| {
                    this.child(
                        Button::new("tour-back")
                            .outline()
                            .small()
                            .label(t!("tour-back"))
                            .tooltip_with_action(t!("tour-back"), &crate::shortcuts::TourBack, Some(crate::app::CONTEXT))
                            .on_click(cx.listener(move |this, _, _, cx| go(this, ix - 1, cx))),
                    )
                })
                .child(
                    Button::new("tour-next")
                        .primary()
                        .small()
                        .label(next_label.clone())
                        .tooltip_with_action(next_label, &crate::shortcuts::TourNext, Some(crate::app::CONTEXT))
                        .on_click(cx.listener(move |this, _, _, cx| go(this, ix + 1, cx))),
                ),
        )
}

#[cfg(test)]
mod tests {
    use super::STEPS;

    #[test]
    fn steps_read_well() {
        assert!(STEPS.len() >= 5);
        assert!(STEPS[0].targets.is_empty(), "the tour opens with a welcome card");
        for s in STEPS {
            assert!(crate::i18n::english_has(s.title) && crate::i18n::english_has(s.body), "not in English: {} {}", s.title, s.body);
            let (title, body) = (crate::i18n::text(s.title, None), crate::i18n::text(s.body, None));
            assert!(!title.is_empty() && !body.is_empty());
            assert!(!body.contains('\u{2014}'), "no em dashes in copy");
        }
    }
}
