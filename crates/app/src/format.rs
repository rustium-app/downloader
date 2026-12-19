//! Human-friendly sizes, speeds and times for the interface, in the language shown (the
//! words and the decimal mark come from the catalog; see `crate::i18n`).

/// A number written with this language's decimal mark: "12.4", or "12,4" in French.
pub fn decimal(text: String) -> String {
    let mark = t!("format-decimal");
    if mark == "." { text } else { text.replace('.', &mark) }
}

/// "62%", or "62 %" where that is the custom. `value` is already out of 100.
pub fn percent(value: impl Into<f64>) -> String {
    let value: f64 = value.into();
    t!("format-percent", value = format!("{value:.0}"))
}

/// "12.4 MB" (sizes count in thousands, as Windows and macOS show downloads).
pub fn bytes(n: u64) -> String {
    if n < 1000 {
        return t!("unit-b", value = n);
    }
    let mut value = n as f64;
    let mut unit = 0;
    while value >= 1000.0 && unit < 4 {
        value /= 1000.0;
        unit += 1;
    }
    let shown = decimal(if value >= 100.0 {
        format!("{value:.0}")
    } else if value >= 10.0 {
        format!("{value:.1}")
    } else {
        format!("{value:.2}")
    });
    sized(unit, shown)
}

/// `value` with its unit: 1 is KB, 2 MB, 3 GB, 4 TB.
fn sized(unit: usize, value: String) -> String {
    match unit {
        1 => t!("unit-kb", value = value),
        2 => t!("unit-mb", value = value),
        3 => t!("unit-gb", value = value),
        _ => t!("unit-tb", value = value),
    }
}

pub fn speed(bps: u64) -> String {
    let size = if bps == 0 { sized(1, "0".into()) } else { bytes(bps) };
    t!("unit-per-second", size = size)
}

/// A speed limit the way it was set: "2 MB/s", "250 KB/s", "1.5 MB/s".
pub fn limit(bps: u64) -> String {
    let (value, unit) = if bps >= 1_000_000 { (bps as f64 / 1e6, 2) } else { (bps as f64 / 1e3, 1) };
    let text = format!("{value:.2}");
    let text = if text.contains('.') { text.trim_end_matches('0').trim_end_matches('.') } else { text.as_str() };
    t!("unit-per-second", size = sized(unit, decimal(text.to_string())))
}

pub fn duration(secs: u64) -> String {
    match secs {
        0..=59 => t!("time-seconds", s = secs),
        60..=3599 => t!("time-minutes-seconds", m = secs / 60, s = secs % 60),
        _ => t!("time-hours-minutes", h = secs / 3600, m = (secs % 3600) / 60),
    }
}

/// "12.4 MB of 340 MB" or just "12.4 MB" when the size is unknown.
pub fn progress(done: u64, total: Option<u64>) -> String {
    match total {
        Some(total) if total > 0 => t!("format-progress", done = bytes(done), total = bytes(total)),
        _ => bytes(done),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sizes_read_naturally() {
        assert_eq!(bytes(512), "512 B");
        assert_eq!(bytes(1_500), "1.50 KB");
        assert_eq!(bytes(12_400_000), "12.4 MB");
        assert_eq!(bytes(340_000_000), "340 MB");
        assert_eq!(speed(0), "0 KB/s");
    }

    #[test]
    fn durations_read_naturally() {
        assert_eq!(duration(42), "42 s");
        assert_eq!(duration(125), "2 min 5 s");
        assert_eq!(duration(7_380), "2 h 3 min");
    }

    #[test]
    fn limits_read_as_they_were_set() {
        assert_eq!(limit(2_000_000), "2 MB/s");
        assert_eq!(limit(1_500_000), "1.5 MB/s");
        assert_eq!(limit(250_000), "250 KB/s");
        assert_eq!(limit(10_000_000), "10 MB/s");
    }
}
