//! Asks before a finished file is deleted from the PC: that cannot be undone.

use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::dialog::{DialogAction, DialogClose, DialogFooter};
use gpui_kit::component::{ActiveTheme as _, WindowExt as _};
use gpui_kit::*;
use rustium_engine::DownloadId;

use crate::app::RustiumApp;

pub fn open(id: DownloadId, name: String, window: &mut Window, cx: &mut Context<RustiumApp>) {
    let view = cx.entity();
    window.open_dialog(cx, move |dialog, _, cx| {
        let muted = cx.theme().muted_foreground;
        let view = view.clone();
        dialog
            .title("Delete this file?")
            .w(px(440.))
            .on_ok(move |_, _, cx| {
                view.update(cx, |this, cx| this.remove(id, true, cx));
                true
            })
            .child(div().text_sm().text_color(muted).child(format!(
                "\"{name}\" will be deleted from this computer and taken off the list. This can't be undone."
            )))
            .footer(
                DialogFooter::new()
                    .gap_2()
                    .child(DialogClose::new().child(Button::new("keep").outline().label("Keep the file").tooltip_with_action("Keep the file", &gpui_kit::base::actions::Cancel, Some("Dialog"))))
                    .child(DialogAction::new().child(Button::new("delete").danger().label("Delete").tooltip_with_action("Delete the file", &gpui_kit::base::actions::Confirm { secondary: false }, Some("Dialog")))),
            )
    });
}
