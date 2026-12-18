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
    title: &'static str,
    body: &'static str,
}

const STEPS: &[Step] = &[
    Step {
        targets: &[],
        title: "Welcome to Rustium Downloader",
        body: "Here's a quick look around. It takes about a minute, and you can replay it any time from the ? button.",
    },
    Step {
        targets: &[Target::AddLink],
        title: "Add a download",
        body: "Paste a web link or a magnet link here, or open a .torrent file from it. Ctrl+N and Ctrl+O are the shortcuts, and you can drop .torrent files onto the window.",
    },
    Step {
        targets: &[Target::Paste],
        title: "Paste and go",
        body: "Copied a link somewhere else? Press Paste, or Ctrl+V anywhere in the app, and it starts right away.",
    },
    Step {
        targets: &[Target::PauseResume],
        title: "Pause or resume everything",
        body: "Amber pauses every download. Green picks them all up again from where they stopped.",
    },
    Step {
        targets: &[Target::Tv],
        title: "Watch on your TV or phone",
        body: "Press TV, tick a video or up to 20 photos in the list, then scan the QR code with your phone or open the address in your TV's browser.",
    },
    Step {
        targets: &[Target::Search],
        title: "Find a download",
        body: "Type part of a name to filter the list. Ctrl+F jumps here.",
    },
    Step {
        targets: &[Target::Sidebar],
        title: "Browse your downloads",
        body: "Show what's downloading or finished, or just your videos, music, photos and more. At the bottom are your networks: Rustium Downloader can split a web download across all of them, and you can switch one off.",
    },
    Step {
        targets: &[Target::List],
        title: "Download details",
        body: "Click any download to see its chunk map, speed, peers and files.",
    },
    Step {
        targets: &[Target::Help],
        title: "Replay this tour",
        body: "Press ? any time to see this tour again. Enjoy Rustium Downloader!",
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
    rustium_engine::EngineConfig::default().data_dir.join("tour-seen")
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
        .child(div().text_xs().text_color(muted).child(format!("{} of {}", ix + 1, STEPS.len())))
        .child(div().text_base().font_semibold().child(crate::icons::with_wordmark(step.title, 15., cx)))
        .child(div().text_sm().text_color(muted).child(crate::menus::native_keys(step.body)))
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
        0 => "Start the tour",
        _ if last => "Finish",
        _ => "Next",
    };
    h_flex()
        .pt_2()
        .justify_between()
        .child(
            Button::new("tour-skip")
                .ghost()
                .small()
                .label(if ix == 0 { "Not now" } else { "Skip tour" })
                .tooltip_with_action(if ix == 0 { "Not now" } else { "Skip tour" }, &crate::shortcuts::Back, Some(crate::app::CONTEXT))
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
                            .label("Back")
                            .tooltip_with_action("Back", &crate::shortcuts::TourBack, Some(crate::app::CONTEXT))
                            .on_click(cx.listener(move |this, _, _, cx| go(this, ix - 1, cx))),
                    )
                })
                .child(
                    Button::new("tour-next")
                        .primary()
                        .small()
                        .label(next_label)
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
            assert!(!s.title.is_empty() && !s.body.is_empty());
            assert!(!s.body.contains('\u{2014}'), "no em dashes in copy");
        }
    }
}
