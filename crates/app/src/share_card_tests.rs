//! Tests for the share picture: names, figures and both shapes.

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
fn networks_are_named_by_kind_and_failed_ones_stay_off() {
    let mut gone = result("{guid-3}", Some(NetworkKind::WiFi), 10);
    gone.failed = true;
    let results = [
        result("{guid-1}", Some(NetworkKind::Ethernet), 10),
        result("{guid-2}", Some(NetworkKind::Ethernet), 10),
        result("hotspot", Some(NetworkKind::Phone), 10),
        gone,
    ];
    let names: Vec<String> = lines(&results).0.into_iter().map(|n| n.name).collect();
    assert_eq!(names, ["Ethernet", "Ethernet 2", "Mobile data"]);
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
    let sets = [("one", vec![wifi.clone()]), ("two", vec![wifi.clone(), phone.clone(), all.clone()]), ("three", vec![wifi, phone, cable, all])];
    // RUSTIUM_SHARE_LANGS="hi,ta,ja": the three-network story in each of these languages too.
    let langs = std::env::var("RUSTIUM_SHARE_LANGS").unwrap_or_default();
    for (name, results) in &sets {
        for (shape, tag) in [(Shape::Story, "story"), (Shape::Square, "square")] {
            let png = png(results, shape, &details("HP Laptop 15")).unwrap();
            std::fs::write(dir.join(format!("sample-{tag}-{name}.png")), png).unwrap();
        }
    }
    for code in langs.split(',').filter(|c| !c.is_empty()) {
        crate::i18n::set_language(code);
        let png = png(&sets[2].1, Shape::Story, &details("HP Laptop 15")).unwrap();
        std::fs::write(dir.join(format!("sample-story-{code}.png")), png).unwrap();
    }
    crate::i18n::set_language("en");
}

#[test]
fn both_shapes_are_made_for_every_shape_of_result() {
    let wifi = result("wifi", Some(NetworkKind::WiFi), 17_825_000);
    let phone = result("phone", Some(NetworkKind::Phone), 21_050_000);
    let all = result("all", None, 36_825_000);
    for results in [vec![wifi.clone()], vec![wifi, phone, all]] {
        for shape in [Shape::Story, Shape::Square] {
            let png = png(&results, shape, "Test 15  \u{b7}  19 Dec").expect("rendered");
            assert_eq!(&png[1..4], b"PNG");
            assert!(png.len() > 40_000, "a full picture, not an empty one: {} bytes", png.len());
        }
    }
}

#[test]
fn nothing_measured_is_not_shareable() {
    let mut failed = result("wifi", Some(NetworkKind::WiFi), 0);
    failed.failed = true;
    assert!(!shareable(&[failed]));
    assert!(shareable(&[result("wifi", Some(NetworkKind::WiFi), 5)]));
}

#[test]
fn placeholder_models_are_left_out() {
    assert!(details("").ends_with(char::is_alphabetic));
    assert!(details("HP Laptop 15").starts_with("HP Laptop 15  \u{b7}  "));
}
