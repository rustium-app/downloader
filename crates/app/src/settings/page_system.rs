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
    let mut browsers_card = card(Some(t!("settings-browser-card")), cx);
    for (ix, status) in list.iter().enumerate() {
        let (text, color) = match status.link {
            Link::Connected => (t!("settings-browser-connected"), palette::done()),
            Link::NotConnected => (t!("settings-browser-not-connected"), palette::spark_amber()),
            Link::NotInstalled => (t!("settings-browser-not-installed"), cx.theme().muted_foreground),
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
                        .label(t!("settings-browser-repair"))
                        .disabled(!installed)
                        .tooltip(t!("settings-browser-repair-tip", browser = browser.name()))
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
        .child(heading(Section::Browser.title(), t!("settings-browser-line"), cx))
        .child(browsers_card)
        .when_some(this.repair_note.clone(), |page, note| page.child(card(None, cx).child(text_row(true, note, cx))))
        .child(card(None, cx).child(text_row(true, t!("settings-browser-privacy"), cx)))
        .into_any_element()
}

pub fn torrents(_: &mut SettingsWindow, _: &mut Window, cx: &mut Context<SettingsWindow>) -> AnyElement {
    let t = prefs::get(cx).torrents.clone();
    let port_row = row(
        false,
        t!("settings-port"),
        Some(t!("settings-torrents-later").into()),
        stepper("torrent-port", u64::from(t.port), 1024, 65535, t.port.to_string(), |n, _, cx| {
            update(cx, |p| p.torrents.port = n as u16)
        }, cx),
        cx,
    )
    .when(!t.incoming, |this| this.opacity(0.45));
    let ratios: Vec<(u32, SharedString)> = vec![
        (0, t!("settings-torrents-ratio-none").into()),
        (5, t!("settings-torrents-ratio-half").into()),
        (10, t!("settings-torrents-ratio-all").into()),
        (20, t!("settings-torrents-ratio-twice").into()),
    ];
    let times: Vec<(u32, SharedString)> = vec![
        (0, t!("settings-torrents-time-none").into()),
        (30, t!("time-minutes", m = 30u64).into()),
        (60, t!("settings-torrents-time-hours", count = 1u64).into()),
        (360, t!("settings-torrents-time-hours", count = 6u64).into()),
    ];
    v_flex_page()
        .child(heading(Section::Torrents.title(), t!("settings-torrents-line"), cx))
        .child(
            card(Some(t!("settings-torrents-peers")), cx)
                .child(row(
                    true,
                    t!("settings-torrents-incoming"),
                    Some(t!("settings-torrents-incoming-note").into()),
                    switch("incoming", t.incoming, |on, _, cx| update(cx, |p| p.torrents.incoming = on)),
                    cx,
                ))
                .child(port_row)
                .child(row(
                    false,
                    t!("settings-torrents-dht"),
                    Some(t!("settings-torrents-dht-note").into()),
                    switch("dht", t.dht, |on, _, cx| update(cx, |p| p.torrents.dht = on)),
                    cx,
                )),
        )
        .child(
            card(Some(t!("settings-torrents-seeding")), cx)
                .child(text_row(true, t!("settings-torrents-seeding-note"), cx))
                .child(
                    row(
                        false,
                        t!("settings-torrents-ratio"),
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
                        t!("settings-torrents-time"),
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
        .child(heading(Section::Sharing.title(), t!("settings-sharing-line"), cx))
        .child(
            card(Some(t!("settings-sharing-home")), cx)
                .child(row(
                    true,
                    t!("settings-sharing-name"),
                    Some(t!("settings-sharing-name-note").into()),
                    div().w(px(240.)).child(Input::new(&this.share_name).small()),
                    cx,
                ))
                .child(row(
                    false,
                    t!("settings-port"),
                    Some(t!("settings-sharing-port-note").into()),
                    stepper("share-port", u64::from(s.port), 1024, 65535, s.port.to_string(), |n, _, cx| {
                        update(cx, |p| p.sharing.port = n as u16)
                    }, cx),
                    cx,
                ))
                .child(text_row(false, t!("settings-sharing-apply"), cx)),
        )
        .child(
            card(Some(t!("settings-sharing-privacy")), cx).child(text_row(true, t!("settings-sharing-privacy-note"), cx)),
        )
        .into_any_element()
}
