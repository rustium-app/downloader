//! Tests for the speed test page's choices and words.

// Named: a glob would bring in GPUI's own `test`.
use super::{chosen, doing, Page};
use rustium_engine::{NetworkId, NetworkInfo, NetworkKind, SpeedResult, SpeedStage, SpeedTarget, SpeedTestState};

fn net(id: &str, kind: NetworkKind) -> NetworkInfo {
    NetworkInfo { id: NetworkId(id.into()), name: id.into(), kind, local_ip: "10.0.0.2".parse().unwrap(), enabled: true, speed_bps: 0 }
}

#[test]
fn one_network_starts_on_the_first_that_is_not_a_phone() {
    let page = Page::new();
    let nets = [net("phone", NetworkKind::Phone), net("wifi", NetworkKind::WiFi)];
    assert_eq!(chosen(&page, &nets), Some(NetworkId("wifi".into())));
    let picked = Page { alone: Some(NetworkId("phone".into())), ..Page::new() };
    assert_eq!(chosen(&picked, &nets), Some(NetworkId("phone".into())));
    let gone = Page { alone: Some(NetworkId("old".into())), ..Page::new() };
    assert_eq!(chosen(&gone, &nets), Some(NetworkId("wifi".into())));
}

#[test]
fn the_page_says_what_it_is_doing() {
    let mut state = SpeedTestState::default();
    assert_eq!(doing(&state, 2), "Choose how to test, then start");
    assert_eq!(doing(&state, 1), "Press Start to measure");
    state.results.push(SpeedResult {
        target: SpeedTarget::Network(NetworkId("wifi".into())),
        name: "Wi-Fi".into(),
        kind: Some(NetworkKind::WiFi),
        ping_ms: None,
        down_bps: None,
        up_bps: None,
        samples: Vec::new(),
        failed: false,
    });
    state.now = Some((0, SpeedStage::Upload));
    assert_eq!(doing(&state, 1), "Upload  \u{b7}  Wi-Fi");
}

#[test]
fn a_tethered_phone_is_named_plainly() {
    assert_eq!(super::shown_name(Some(NetworkKind::Phone), "Ethernet 3 (Remote NDIS based Internet Sharing Device)"), "Phone (mobile data)");
    assert_eq!(super::shown_name(Some(NetworkKind::WiFi), "Wi-Fi 2"), "Wi-Fi 2");
}
