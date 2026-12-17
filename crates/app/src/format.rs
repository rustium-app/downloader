//! Human-friendly sizes, speeds and times for the interface.

pub fn bytes(n: u64) -> String {
    const UNITS: [&str; 5] = ["B", "KB", "MB", "GB", "TB"];
    if n < 1000 {
        return format!("{n} B");
    }
    let mut value = n as f64;
    let mut unit = 0;
    while value >= 1000.0 && unit < UNITS.len() - 1 {
        value /= 1000.0;
        unit += 1;
    }
    if value >= 100.0 {
        format!("{value:.0} {}", UNITS[unit])
    } else if value >= 10.0 {
        format!("{value:.1} {}", UNITS[unit])
    } else {
        format!("{value:.2} {}", UNITS[unit])
    }
}

pub fn speed(bps: u64) -> String {
    if bps == 0 {
        return "0 KB/s".into();
    }
    format!("{}/s", bytes(bps))
}

/// A speed limit the way it was set: "2 MB/s", "250 KB/s", "1.5 MB/s".
pub fn limit(bps: u64) -> String {
    let (value, unit) = if bps >= 1_000_000 { (bps as f64 / 1e6, "MB/s") } else { (bps as f64 / 1e3, "KB/s") };
    let text = format!("{value:.2}");
    let text = if text.contains('.') { text.trim_end_matches('0').trim_end_matches('.') } else { text.as_str() };
    format!("{text} {unit}")
}

pub fn duration(secs: u64) -> String {
    match secs {
        0..=59 => format!("{secs} s"),
        60..=3599 => format!("{} min {} s", secs / 60, secs % 60),
        _ => format!("{} h {} min", secs / 3600, (secs % 3600) / 60),
    }
}

/// "12.4 MB of 340 MB" or just "12.4 MB" when the size is unknown.
pub fn progress(done: u64, total: Option<u64>) -> String {
    match total {
        Some(total) if total > 0 => format!("{} of {}", bytes(done), bytes(total)),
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
