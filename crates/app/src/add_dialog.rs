//! "Add link" dialog: paste or type a link and start it, or open a .torrent file.

use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::dialog::{DialogAction, DialogClose, DialogFooter};
use gpui_kit::component::input::Input;
use gpui_kit::component::{ActiveTheme as _, WindowExt as _, h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use crate::app::RustiumApp;
use crate::icons::{self, Glyph};
use crate::open_torrent;

pub fn open(app: &mut RustiumApp, window: &mut Window, cx: &mut Context<RustiumApp>) {
    open_with(app, None, window, cx);
}

/// Opens the dialog with `link` in the field, or else a link from the clipboard.
pub fn open_with(app: &mut RustiumApp, link: Option<&str>, window: &mut Window, cx: &mut Context<RustiumApp>) {
    // Prefill with a link from the clipboard, the way IDM does.
    let clip = {
        let _busy = crate::watchdog::doing("reading the clipboard");
        cx.read_from_clipboard().and_then(|item| item.text()).unwrap_or_default()
    };
    let clip = link.map(str::to_string).unwrap_or(clip).trim().to_string();
    let prefill = if crate::app::is_link(&clip) {
        clip
    } else {
        String::new()
    };
    let input = app.link_input.clone();
    // Video sites: the link is looked up as soon as it is in the field.
    #[cfg(feature = "video-sites")]
    app.video_form.update(cx, |form, cx| form.forget(cx));
    input.update(cx, |state, cx| {
        state.set_value(prefill.clone(), window, cx);
        state.focus(window, cx);
    });
    #[cfg(feature = "video-sites")]
    app.video_form.update(cx, |form, cx| form.link_changed(&prefill, cx));
    #[cfg(feature = "video-sites")]
    let form = app.video_form.clone();
    let view = cx.entity();
    window.open_dialog(cx, move |dialog, _, cx| {
        let muted = cx.theme().muted_foreground;
        let view = view.clone();
        let input = input.clone();
        #[cfg(feature = "video-sites")]
        let (width, help) = (
            600.,
            "Web links are split across every network you're connected to. Links from YouTube, Instagram, TikTok and other video sites show their choices here. Magnet links and .torrent files download as torrents.",
        );
        #[cfg(not(feature = "video-sites"))]
        let (width, help) = (
            520.,
            "Web links are split across every network you're connected to. Magnet links and .torrent files download as torrents. You can also drop .torrent files onto the window.",
        );
        dialog
            .title("Add a download")
            .w(px(width))
            // Download (and Enter) only close the dialog when the link is
            // accepted, so a typo can be fixed instead of typed again.
            .on_ok({
                let view = view.clone();
                let input = input.clone();
                move |_, window, cx| {
                    let url = input.read(cx).value().to_string();
                    view.update(cx, |this, cx| {
                        #[cfg(feature = "video-sites")]
                        if let Some(done) = crate::video_add::confirm(this, window, cx) {
                            return done;
                        }
                        this.start_download(&url, window, cx)
                    })
                }
            })
            .child(
                v_flex()
                    // Settings branch: Ctrl+O works while the link field has the keys.
                    .key_context(crate::shortcuts::ADD_DIALOG)
                    .on_action({
                        let view = view.clone();
                        move |_: &crate::app::OpenTorrent, window, cx| {
                            window.close_dialog(cx);
                            view.update(cx, |_, cx| open_torrent::pick(window, cx));
                        }
                    })
                    .gap_2()
                    .child(Input::new(&input).cleanable(true))
                    .child(div().text_xs().text_color(muted).child(help))
                    .map(|this| {
                        #[cfg(feature = "video-sites")]
                        let this = this.child(form.clone());
                        this
                    }),
            )
            .footer(
                DialogFooter::new()
                    .gap_2()
                    .justify_between()
                    .child(
                        Button::new("open-torrent")
                            .ghost()
                            .child(icons::with_label(Glyph::Magnet, "Open .torrent file", cx))
                            .tooltip_with_action("Choose .torrent files on this computer", &crate::app::OpenTorrent, Some(crate::shortcuts::ADD_DIALOG))
                            .on_click({
                                let view = view.clone();
                                move |_, window, cx| {
                                    window.close_dialog(cx);
                                    view.update(cx, |_, cx| open_torrent::pick(window, cx));
                                }
                            }),
                    )
                    .child(
                        h_flex()
                            .gap_2()
                            .child(DialogClose::new().child(Button::new("cancel").outline().label("Cancel").tooltip_with_action("Cancel", &gpui_kit::base::actions::Cancel, Some("Dialog"))))
                            .child(DialogAction::new().child(Button::new("start").primary().label("Download").tooltip_with_action("Download", &gpui_kit::base::actions::Confirm { secondary: false }, Some("Dialog")))),
                    ),
            )
    });
}
