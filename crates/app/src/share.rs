//! "Watch on TV or phone": shares a finished file on the home network and
//! shows its address as a QR code and a link any browser on the same Wi-Fi
//! can open. Can also push it to a DLNA TV found on the network.

use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::clipboard::Clipboard;
use gpui_kit::component::notification::Notification;
use gpui_kit::component::{ActiveTheme as _, Sizable as _, WindowExt as _, h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use qrcode::{Color, QrCode};
use rustium_cast::{CastConfig, CastServer, SharedItem};

use crate::app::RustiumApp;
use crate::icons::{self, Glyph};

/// Start the sharing server the first time it is needed, so Windows only
/// asks about network access when the user actually shares something.
pub fn ensure_server(app: &mut RustiumApp) -> anyhow::Result<CastServer> {
    if let Some(server) = &app.cast {
        return Ok(server.clone());
    }
    // Developer switch: RUSTIUM_CAST_LOOPBACK=1 keeps sharing on this PC only,
    // for testing without opening the home network or a firewall prompt.
    let mut config = if std::env::var_os("RUSTIUM_CAST_LOOPBACK").is_some() {
        CastConfig::loopback()
    } else {
        CastConfig::default()
    };
    // The TV identity lives with the app's own data, so it survives restarts.
    config.uuid_file = Some(crate::data_dir().join("cast-uuid.txt"));
    // Settings > TV and phone: the name TVs see and the port (settings branch).
    crate::settings::prefs::fill_cast(&mut config);
    let _busy = crate::watchdog::doing("starting TV and phone sharing");
    let server = CastServer::start(config)?;
    app.cast = Some(server.clone());
    Ok(server)
}

/// How the address plays what is shared.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Play {
    /// One file, on its own.
    One,
    /// Photos, one after another, moving on by themselves.
    Slideshow,
    /// Several files of any kind, one after another in the order they were
    /// picked: a video or song moves on when it ends, a photo after a while.
    InOrder,
}

/// Shows the QR code and address for a shared item. With `slideshow`, the
/// address opens the photos as a slideshow that moves on by itself.
pub fn show_address(
    server: &CastServer,
    item: &SharedItem,
    title: String,
    slideshow: bool,
    window: &mut Window,
    cx: &mut Context<RustiumApp>,
) {
    show(server, item, title, if slideshow { Play::Slideshow } else { Play::One }, window, cx);
}

/// Shows the QR code and address for a shared item, starting it as `play` says:
/// a slideshow or files in order open with the page's play-in-order switch on.
pub fn show(server: &CastServer, item: &SharedItem, title: String, play: Play, window: &mut Window, cx: &mut Context<RustiumApp>) {
    let server = server.clone();
    let item = item.clone();
    let page = server.page_url(&item.id).unwrap_or(item.url.clone());
    let url: SharedString = if play == Play::One { page } else { format!("{page}?show=1") }.into();
    let renderers = server.renderers();
    let qr = QrCode::new(url.as_bytes()).ok();
    window.open_dialog(cx, move |dialog, _, cx| {
        let t = cx.theme();
        let muted = t.muted_foreground;
        dialog
            .title(t!("home-title"))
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
                            .child(match play {
                                Play::One => t!("home-scan-play", title = title.as_str()),
                                Play::Slideshow => t!("home-scan-slideshow", title = title.as_str()),
                                Play::InOrder => t!("home-scan-in-order", title = title.as_str()),
                            }),
                    )
                    .child(address_row(url.clone(), cx))
                    .when(!renderers.is_empty(), |this| {
                        this.child(
                            v_flex()
                                .w_full()
                                .gap_1()
                                .child(div().text_xs().text_color(muted).child(t!("home-tvs")))
                                .children(renderers.iter().enumerate().map(|(ix, r)| {
                                    let server = server.clone();
                                    let rid = r.id.clone();
                                    let iid = item.id.clone();
                                    h_flex()
                                        .gap_2()
                                        .child(icons::sized(Glyph::Tv, 16., cx))
                                        .child(div().flex_1().child(r.name.clone()))
                                        .child(
                                            Button::new(SharedString::from(format!("play-{ix}")))
                                                .small()
                                                .primary()
                                                // On a filled button the icon stays a plain dark line.
                                                .icon(IconName::Play)
                                                .label(t!("home-play-on-tv"))
                                                .tooltip(t!("home-play-on-tip", name = r.name.to_string()))
                                                .on_click(move |_, window, cx| {
                                                    let server = server.clone();
                                                    let rid = rid.clone();
                                                    let iid = iid.clone();
                                                    let task = cx
                                                        .background_executor()
                                                        .spawn(async move { server.play_on(&rid, &iid) });
                                                    window
                                                        .spawn(cx, async move |cx| {
                                                            let result = task.await;
                                                            cx.update(|window, cx| {
                                                                let note = match result {
                                                                    Ok(()) => Notification::success(t!("home-play-started")),
                                                                    Err(err) => Notification::error(err.to_string()).title(t!("home-play-failed")),
                                                                };
                                                                window.push_notification(note, cx);
                                                            })
                                                            .ok();
                                                        })
                                                        .detach();
                                                }),
                                        )
                                })),
                        )
                    }),
            )
    });
}

/// The link in a quiet box with a copy button.
pub(crate) fn address_row(url: SharedString, cx: &App) -> impl IntoElement {
    let t = cx.theme();
    h_flex()
        .w_full()
        .gap_2()
        .px_3()
        .py_2()
        .rounded(t.radius)
        .bg(t.muted)
        .child(icons::sized(Glyph::Globe, 16., cx))
        .child(div().flex_1().min_w_0().truncate().text_sm().child(url.clone()))
        .child(Clipboard::new("copy-url").value(url))
}

/// The QR code on a white tile, so phones can read it in dark mode too.
pub(crate) fn qr_tile(code: Option<&QrCode>, cx: &App) -> impl IntoElement {
    div().p_3().rounded(cx.theme().radius_lg).bg(gpui_kit::white()).child(qr_grid(code))
}

/// The QR code drawn as crisp squares.
fn qr_grid(code: Option<&QrCode>) -> AnyElement {
    let Some(code) = code else {
        return div().into_any_element();
    };
    let width = code.width();
    let colors = code.to_colors();
    let cell = px(if width > 37 { 4. } else { 5. });
    let rows = (0..width).map(|y| {
        h_flex().children((0..width).map(|x| {
            let dark = colors[y * width + x] == Color::Dark;
            div().size(cell).when(dark, |this| this.bg(gpui_kit::black()))
        }))
    });
    v_flex().children(rows).into_any_element()
}
