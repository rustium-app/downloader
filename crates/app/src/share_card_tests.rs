//! Tests for the share picture: names, figures and every shape of result.

use super::*;
use rustium_engine::NetworkId;

fn result(id: &str, kind: Option<NetworkKind>, down: u64) -> SpeedResult {
    let target = if kind.is_some() { SpeedTarget::Network(NetworkId(id.into())) } else { SpeedTarget::Together };
    SpeedResult { target, name: id.into(), kind, ping_ms: Some(12), down_bps: Some(down), up_bps: Some(down / 4), samples: vec![down; 20], failed: false }
}

#[test]
fn speeds_read_as_mbps() {
    assert_eq!(mbps(17_825_000), "142.6");
    assert_eq!(mbps(155_000_000), "1240");
    assert_eq!(mbps(0), "0.0");
}

#[test]
fn networks_are_named_by_kind() {
    let results = [
        result("{guid-1}", Some(NetworkKind::Ethernet), 10),
        result("{guid-2}", Some(NetworkKind::Ethernet), 10),
        result("hotspot", Some(NetworkKind::Phone), 10),
    ];
    let names: Vec<String> = networks(&results).0.into_iter().map(|n| n.name).collect();
    assert_eq!(names, ["Ethernet", "Ethernet 2", "Mobile data"]);
}

#[test]
fn the_picture_is_made_for_every_shape_of_result() {
    let wifi = result("wifi", Some(NetworkKind::WiFi), 17_825_000);
    let phone = result("phone", Some(NetworkKind::Phone), 21_050_000);
    let cable = result("cable", Some(NetworkKind::Ethernet), 11_000_000);
    let all = result("all", None, 36_825_000);
    for results in [vec![wifi.clone()], vec![wifi.clone(), phone.clone(), all.clone()], vec![wifi, phone, cable, all]] {
        let svg = svg(&results);
        assert!(svg.starts_with("<svg") && svg.ends_with("</svg>") && svg.contains("url(#figure)"));
        let png = png(&results).expect("rendered");
        assert_eq!(&png[1..4], b"PNG");
        assert!(png.len() > 40_000, "a full picture, not an empty one: {} bytes", png.len());
    }
}

/// Writes sample pictures (made-up numbers) to look at:
/// `RUSTIUM_SHARE_SAMPLES=<folder> cargo test -p rustium-downloader -- --ignored share_card`.
#[test]
#[ignore]
fn write_samples() {
    let Some(dir) = std::env::var_os("RUSTIUM_SHARE_SAMPLES").map(std::path::PathBuf::from) else { return };
    std::fs::create_dir_all(&dir).unwrap();
    let wifi = result("wifi", Some(NetworkKind::WiFi), 17_825_000);
    let phone = result("phone", Some(NetworkKind::Phone), 21_050_000);
    let cable = result("cable", Some(NetworkKind::Ethernet), 11_012_500);
    let all = result("all", None, 36_825_000);
    let shapes = [
        ("sample-one-network", vec![wifi.clone()]),
        ("sample-two-networks", vec![wifi.clone(), phone.clone(), all.clone()]),
        ("sample-three-networks", vec![wifi, phone, cable, all]),
    ];
    for (name, results) in shapes {
        std::fs::write(dir.join(format!("{name}.png")), png(&results).unwrap()).unwrap();
    }
}

#[test]
fn nothing_measured_is_not_shareable() {
    let mut failed = result("wifi", Some(NetworkKind::WiFi), 0);
    failed.failed = true;
    assert!(!shareable(&[failed]));
    assert!(shareable(&[result("wifi", Some(NetworkKind::WiFi), 5)]));
}
