//! Settings > Networks: combine every network on one download, or use one;
//! each network with a switch, and what it is carrying right now.

use gpui_kit::component::{ActiveTheme as _, StyledExt as _, h_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use rustium_engine::{DownloadState, NetworkId};

use super::page_general::v_flex_page;
use super::prefs::{self, Store};
use super::system;
use super::ui::{card, choices, heading, row, switch, text_row};
use super::{Section, SettingsWindow};
use crate::{format, icons, theme};

pub fn render(this: &mut SettingsWindow, _: &mut Window, cx: &mut Context<SettingsWindow>) -> AnyElement {
    let nets = prefs::get(cx).networks.clone();
    let networks = cx.global::<Store>().engine.networks();
    let downloads = this.main.upgrade().map(|m| m.read(cx).downloads.clone()).unwrap_or_default();

    let mut combine = card(Some("Every network at once"), cx).child(row(
        true,
        "Combine networks",
        Some("Splits each web download across Wi-Fi, Ethernet and a connected phone together".into()),
        switch("combine", nets.combine, |on, _, cx| {
            if on {
                system::combine(cx);
            } else {
                let first = cx.global::<Store>().engine.networks().into_iter().find(|n| n.enabled).map(|n| n.id);
                match first {
                    Some(id) => system::use_only(&id, cx),
                    None => prefs::update(cx, |p| p.networks.combine = false),
                }
            }
        }),
        cx,
    ));
    if !nets.combine && networks.len() > 1 {
        let options: Vec<(usize, SharedString)> = networks.iter().enumerate().map(|(ix, n)| (ix, n.name.clone().into())).collect();
        let current = networks.iter().position(|n| Some(&n.id.0) == nets.only.as_ref()).unwrap_or(0);
        let ids: Vec<NetworkId> = networks.iter().map(|n| n.id.clone()).collect();
        combine = combine.child(row(
            false,
            "Use only",
            Some("Downloads go over this network alone".into()),
            choices("only", &options, current, move |ix, _, cx| system::use_only(&ids[ix], cx), cx),
            cx,
        ));
    }

    let mut list = card(Some("Your networks"), cx);
    if networks.is_empty() {
        list = list.child(text_row(true, "No networks found yet. Downloads use this computer's usual connection.", cx));
    }
    for (ix, net) in networks.iter().enumerate() {
        let carrying: Vec<_> = downloads
            .iter()
            .filter(|d| crate::app::is_active(&d.state) && d.per_network.iter().any(|s| s.network == net.id && s.speed_bps > 0))
            .collect();
        let moved: u64 = downloads
            .iter()
            .filter(|d| d.state != DownloadState::Completed || d.per_network.iter().any(|s| s.network == net.id))
            .flat_map(|d| d.per_network.iter().filter(|s| s.network == net.id).map(|s| s.bytes))
            .sum();
        let detail = match carrying.len() {
            0 => format!("{}  ·  {} moved", net.local_ip, format::bytes(moved)),
            1 => format!("{}  ·  carrying 1 download", net.local_ip),
            n => format!("{}  ·  carrying {n} downloads", net.local_ip),
        };
        let id = net.id.clone();
        let color = theme::network_color(ix, cx);
        let muted = cx.theme().muted_foreground;
        let (speed, enabled) = (net.speed_bps, net.enabled);
        let key = crate::shortcuts::key(crate::shortcuts::Id::Network((ix + 1).min(5) as u8));
        list = list.child(
            row(
                ix == 0,
                // The network's colour and kind sit in front of its name.
                h_flex()
                    .gap(px(8.))
                    .child(div().size(px(7.)).rounded_full().bg(color))
                    .child(icons::sized(theme::network_icon(net.kind), 15., cx))
                    .child(net.name.clone()),
                Some(detail.into()),
                h_flex()
                    .gap(px(12.))
                    .when(speed > 0, |this| {
                        this.child(div().text_size(px(12.)).font_medium().font_features(crate::premium::tabular()).child(format::speed(speed)))
                    })
                    .when(ix < 5, |this| this.child(div().text_size(px(11.)).text_color(muted).child(key)))
                    .child(switch(SharedString::from(format!("net-{}", net.id.0)), enabled, move |on, _, cx| {
                        let engine = cx.global::<Store>().engine.clone();
                        let others_on = engine.networks().iter().any(|n| n.id != id && n.enabled);
                        if on || others_on {
                            engine.set_network_enabled(&id, on);
                        }
                        cx.refresh_windows();
                    })),
                cx,
            ),
        );
    }

    v_flex_page()
        .child(heading(Section::Networks.title(), "Rustium can pull one file over every connection you have", cx))
        .child(combine)
        .child(list)
        .child(card(None, cx).child(text_row(
            true,
            "The last network that is on always stays on, so downloads have a way out. Torrents use the computer's usual route.",
            cx,
        )))
        .into_any_element()
}
