//! A real press on the title bar's Phone button, in a headless window: GPUI's
//! own hit test decides who hears it, as on the screen. The first version of
//! the button never opened its menu once the title bar's buttons began
//! keeping their presses for themselves, and no test pressed it.

use gpui_kit::{Context, IntoElement, Modifiers, Render, TestAppContext, Window, div, point, prelude::*, px};

use super::{MENU_OPEN, menu_open};
use std::sync::atomic::Ordering;

/// The real Phone button from the title bar, at the window's top left corner.
struct TitleBarButton;

impl Render for TitleBarButton {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div().size_full().child(crate::toolbar::phone_tile(cx))
    }
}

#[gpui_kit::test]
fn a_press_on_the_phone_button_opens_and_closes_its_menu(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    MENU_OPEN.store(false, Ordering::SeqCst);
    let (_, cx) = cx.add_window_view(|_, _| TitleBarButton);
    let on_button = point(px(10.), px(10.));
    let elsewhere = point(px(560.), px(560.));
    let frame = |cx: &mut gpui_kit::VisualTestContext| {
        cx.run_until_parked();
        cx.update(|window, cx| window.draw(cx).clear(cx));
    };
    frame(cx);
    assert!(!menu_open());

    // A press on the button opens the menu.
    cx.simulate_click(on_button, Modifiers::default());
    frame(cx);
    assert!(menu_open(), "a press on the Phone button opens the Phone menu");

    // A press anywhere else closes it.
    cx.simulate_click(elsewhere, Modifiers::default());
    frame(cx);
    assert!(!menu_open(), "a press outside the menu closes it");

    // A second press on the button closes it, and does not open it again.
    cx.simulate_click(on_button, Modifiers::default());
    frame(cx);
    assert!(menu_open());
    cx.simulate_click(on_button, Modifiers::default());
    frame(cx);
    assert!(!menu_open(), "a press on the button of an open menu closes it");

    // Escape closes it: the open menu has the focus.
    cx.simulate_click(on_button, Modifiers::default());
    frame(cx);
    assert!(menu_open());
    cx.simulate_keystrokes("escape");
    frame(cx);
    assert!(!menu_open(), "Escape closes the menu");
}
