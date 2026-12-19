//! Unit tests for the speed test's sums and order.

use super::*;

#[test]
fn the_ramp_up_is_left_out() {
    let start = Instant::now();
    let settled = Some((4_000_000, start + Duration::from_secs(1)));
    let end = start + Duration::from_secs(5);
    assert_eq!(final_rate(24_000_000, settled, start, end), Some(5_000_000));
}

#[test]
fn a_short_stage_counts_from_the_start() {
    let start = Instant::now();
    let end = start + Duration::from_millis(1200);
    let settled = Some((1_000_000, start + Duration::from_secs(1)));
    assert_eq!(final_rate(1_200_000, settled, start, end), Some(1_000_000));
    assert_eq!(final_rate(0, None, start, end), None);
}

#[test]
fn the_phone_warning_matches_the_caps() {
    assert_eq!(PHONE_PLAN_MB, 250);
}

#[test]
fn upload_bytes_do_not_repeat_in_a_pattern() {
    let n = noise(CHUNK);
    assert_eq!(n.len(), CHUNK);
    assert_ne!(&n[..8], &n[8..16]);
}

#[test]
fn wifi_comes_first_and_the_phone_last() {
    let mut kinds = [NetworkKind::Phone, NetworkKind::Ethernet, NetworkKind::WiFi];
    kinds.sort_by_key(|k| order(*k));
    assert_eq!(kinds, [NetworkKind::WiFi, NetworkKind::Ethernet, NetworkKind::Phone]);
}
