//! Settings > Browser (the extension in each browser), Torrents (incoming
//! peers, DHT, sharing back) and TV and phone (the name and port of home
//! sharing, and what sharing on Wi-Fi means).

use gpui_kit::component::button::Button;
use gpui_kit::component::input::Input;
use gpui_kit::component::{ActiveTheme as _, Disableable as _, Sizable as _, h_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use super::browsers::{self, Link};
use super::page_general::v_flex_page;
use super::prefs::{self, update};
use super::ui::{card, choices, heading, row, stepper, switch, text_row};
use super::{Section, SettingsWindow};
use crate::icons::{self, Glyph};
use crate::palette;

pub fn browser(this: &mut SettingsWindow, _: &mut Window, cx: &mut Context<SettingsWindow>) -> AnyElement {
    let list = browsers::status();
    let mut browsers_card = card(Some("Extension in each browser"), cx);
    for (ix, status) in list.iter().enumerate() {
        let (text, color) = match status.link {
            Link::Connected => ("Connected", palette::done()),
            Link::NotConnected => ("Not connected", palette::spark_amber()),
            Link::NotInstalled => ("Not on this computer", cx.theme().muted_foreground),
        };
        let browser = status.browser;
        let installed = status.link != Link::NotInstalled;
        browsers_card = browsers_card.child(row(
            ix == 0,
            h_flex().gap(px(8.)).child(icons::sized(Glyph::Globe, 15., cx)).child(browser.name()),
            None,
            h_flex()
                .gap(px(10.))
                .child(
                    h_flex()
                        .gap(px(6.))
                        .text_size(px(12.))
                        .text_color(cx.theme().muted_foreground)
                        .child(div().size(px(6.)).rounded_full().bg(color))
                        .child(text),
                )
                .child(
                    Button::new(("repair", ix))
                        .xsmall()
                        .outline()
                        .label("Repair")
                        .disabled(!installed)
                        .tooltip(format!("Set up the link between {} and Rustium again", browser.name()))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.repair_note = Some(match browsers::repair(browser) {
                                Ok(note) | Err(note) => note,
                            });
                            cx.notify();
                        })),
                ),
            cx,
        ));
    }
    v_flex_page()
        .child(heading(
            Section::Browser.title(),
            "Right-click any link and choose Download with Rustium Downloader",
            cx,
        ))
        .child(browsers_card)
        .when_some(this.repair_note.clone(), |page, note| page.child(card(None, cx).child(text_row(true, note, cx))))
        .child(card(None, cx).child(text_row(
            true,
            "The extension hands links straight to the app on this computer. It opens no network port and sends nothing anywhere else.",
            cx,
        )))
        .into_any_element()
}

pub fn torrents(_: &mut SettingsWindow, _: &mut Window, cx: &mut Context<SettingsWindow>) -> AnyElement {
    let t = prefs::get(cx).torrents.clone();
    let later = "Applies the next time Rustium Downloader starts";
    let port_row = row(
        false,
        "Port",
        Some(later.into()),
        stepper("torrent-port", u64::from(t.port), 1024, 65535, t.port.to_string(), |n, _, cx| {
            update(cx, |p| p.torrents.port = n as u16)
        }, cx),
        cx,
    )
    .when(!t.incoming, |this| this.opacity(0.45));
    let ratios: Vec<(u32, SharedString)> = [(0u32, "Stop at once"), (5, "Half of it"), (10, "All of it"), (20, "Twice as much")].iter().map(|(v, l)| (*v, (*l).into())).collect();
    let times: Vec<(u32, SharedString)> = [(0u32, "No limit"), (30, "30 min"), (60, "1 hour"), (360, "6 hours")].iter().map(|(v, l)| (*v, (*l).into())).collect();
    v_flex_page()
        .child(heading(Section::Torrents.title(), "Magnet links and .torrent files", cx))
        .child(
            card(Some("Finding peers"), cx)
                .child(row(
                    true,
                    "Let peers connect to you",
                    Some("Helps torrents with few peers. Your computer may ask to allow it on the network".into()),
                    switch("incoming", t.incoming, |on, _, cx| update(cx, |p| p.torrents.incoming = on)),
                    cx,
                ))
                .child(port_row)
                .child(row(
                    false,
                    "DHT",
                    Some(format!("Finds peers without a tracker. {later}").into()),
                    switch("dht", t.dht, |on, _, cx| update(cx, |p| p.torrents.dht = on)),
                    cx,
                )),
        )
        .child(
            card(Some("Uploading after it finishes"), cx)
                .child(text_row(
                    true,
                    "Rustium leaves the swarm the moment a torrent finishes. These limits are saved now and take effect once uploading after the finish is built in.",
                    cx,
                ))
                .child(
                    row(
                        false,
                        "Keep uploading until it has sent back",
                        None,
                        choices("seed-ratio", &ratios, (t.seed_ratio * 10.).round() as u32, |v, _, cx| {
                            update(cx, |p| p.torrents.seed_ratio = v as f32 / 10.)
                        }, cx),
                        cx,
                    )
                    .opacity(0.55),
                )
                .child(
                    row(
                        false,
                        "Or for at most",
                        None,
                        choices("seed-time", &times, t.seed_minutes, |v, _, cx| update(cx, |p| p.torrents.seed_minutes = v), cx),
                        cx,
                    )
                    .opacity(0.55),
                ),
        )
        .into_any_element()
}

pub fn sharing(this: &mut SettingsWindow, _: &mut Window, cx: &mut Context<SettingsWindow>) -> AnyElement {
    let s = prefs::get(cx).sharing.clone();
    v_flex_page()
        .child(heading(Section::Sharing.title(), "Watch what you downloaded in any browser on the same Wi-Fi", cx))
        .child(
            card(Some("Home sharing"), cx)
                .child(row(
                    true,
                    "Name on TVs and phones",
                    Some("Leave it empty to use this computer's name".into()),
                    div().w(px(240.)).child(Input::new(&this.share_name).small()),
                    cx,
                ))
                .child(row(
                    false,
                    "Port",
                    Some("If it is taken, Rustium tries the next few".into()),
                    stepper("share-port", u64::from(s.port), 1024, 65535, s.port.to_string(), |n, _, cx| {
                        update(cx, |p| p.sharing.port = n as u16)
                    }, cx),
                    cx,
                ))
                .child(text_row(false, "Changes apply the next time you start sharing.", cx)),
        )
        .child(
            card(Some("Privacy on Wi-Fi"), cx).child(text_row(
                true,
                "While sharing is on, anyone on the same Wi-Fi can open the files you chose to share, and only those. Share at home or at work, and stop sharing on public Wi-Fi. Nothing leaves your network.",
                cx,
            )),
        )
        .into_any_element()
}
