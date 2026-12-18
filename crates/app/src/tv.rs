//! "Rustium on your TV": with nothing shared yet, turns the list into the
//! stream picker (pressing TV again leaves it); while sharing, shows the one
//! address for the TV's or phone's browser, with a QR code, and lets the user
//! change what is shared or stop.

use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::dialog::{DialogClose, DialogFooter};
use gpui_kit::component::{ActiveTheme as _, WindowExt as _, v_flex};
use gpui_kit::*;
use qrcode::QrCode;

use crate::app::RustiumApp;
use crate::share::{address_row, qr_tile};
use crate::stream_picker;

pub fn open(app: &mut RustiumApp, window: &mut Window, cx: &mut Context<RustiumApp>) {
    if app.stream_select {
        stream_picker::cancel(app, cx);
        return;
    }
    let Some(server) = app.cast.clone().filter(|s| !s.items().is_empty()) else {
        stream_picker::begin(app, None, cx);
        return;
    };
    server.refresh_renderers();
    let shared = server.items().len();
    let url: SharedString = server.home_urls().first().cloned().unwrap_or_default().into();
    let qr = QrCode::new(url.as_bytes()).ok();
    let summary = match shared {
        1 => "1 file is shared.".to_string(),
        n => format!("{n} files are shared."),
    };
    let view = cx.entity();
    window.open_dialog(cx, move |dialog, _, cx| {
        let muted = cx.theme().muted_foreground;
        let stop_view = view.clone();
        let pick_view = view.clone();
        dialog
            .title(crate::icons::with_wordmark("Rustium on your TV", 15., cx))
            .w(px(480.))
            .child(
                v_flex()
                    .gap_4()
                    .items_center()
                    .child(qr_tile(qr.as_ref(), cx))
                    .child(
                        div()
                            .text_sm()
                            .text_color(muted)
                            .text_center()
                            .child("Open this address in the browser on your TV, phone or laptop. They need to be on the same Wi-Fi as this computer."),
                    )
                    .child(address_row(url.clone(), cx))
                    .child(div().text_sm().child(summary.clone())),
            )
            .footer(
                DialogFooter::new()
                    .gap_2()
                    .child(
                        Button::new("stop-sharing")
                            .outline()
                            .danger()
                            .label("Stop sharing")
                            .tooltip("Stop sharing on your Wi-Fi")
                            .on_click(move |_, window, cx| {
                                stop_view.update(cx, |this, cx| this.stop_sharing(cx));
                                window.close_dialog(cx);
                            }),
                    )
                    .child(
                        Button::new("choose-files")
                            .outline()
                            .label("Choose files")
                            .tooltip("Pick what to share")
                            .on_click(move |_, window, cx| {
                                window.close_dialog(cx);
                                pick_view.update(cx, |this, cx| stream_picker::begin(this, None, cx));
                            }),
                    )
                    .child(DialogClose::new().child(Button::new("done").primary().label("Done").tooltip_with_action("Done", &gpui_kit::base::actions::Cancel, Some("Dialog")))),
            )
    });
}
