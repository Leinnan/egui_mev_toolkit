//! Zero-dependency civil date and relative time formatters.
//!
//! All functions accept explicit UTC offsets in seconds and timestamps in
//! milliseconds since the Unix epoch so callers control time zones and tests
//! remain deterministic.

const MONTHS: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];

/// Convert milliseconds since the Unix epoch (UTC) to `(year, month, day)`
/// using Howard Hinnant's civil-from-days algorithm.
#[must_use]
pub fn civil_date(ms: u64) -> (i64, u32, u32) {
    let z = (ms / 86_400_000) as i64 + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    (yoe + era * 400 + i64::from(m <= 2), m, d)
}

fn shifted(ms: u64, offset_secs: i64) -> u64 {
    (ms as i64 + offset_secs * 1000).max(0) as u64
}

/// Format as `"Nov 23"` when in `current_year`, or `"Nov 23, 2024"` otherwise.
#[must_use]
pub fn short_date(ms: u64, offset_secs: i64, current_year: i64) -> String {
    if ms == 0 {
        return String::new();
    }
    let (y, m, d) = civil_date(shifted(ms, offset_secs));
    let month = &MONTHS[(m - 1) as usize][..3];
    if y == current_year {
        format!("{month} {d}")
    } else {
        format!("{month} {d}, {y}")
    }
}

/// Format as `"November 23, 2026"`, or `"—"` for timestamp `0`.
#[must_use]
pub fn long_date(ms: u64, offset_secs: i64) -> String {
    if ms == 0 {
        return "—".to_owned();
    }
    let (y, m, d) = civil_date(shifted(ms, offset_secs));
    format!("{} {d}, {y}", MONTHS[(m - 1) as usize])
}

/// Format as `"November 23, 2026, 11:05"`, or `"—"` for timestamp `0`.
#[must_use]
pub fn long_datetime(ms: u64, offset_secs: i64) -> String {
    if ms == 0 {
        return "—".to_owned();
    }
    let local = shifted(ms, offset_secs);
    let minutes = (local / 60_000) % (24 * 60);
    format!(
        "{}, {:02}:{:02}",
        long_date(ms, offset_secs),
        minutes / 60,
        minutes % 60
    )
}

/// Format the elapsed duration between `then_ms` and `now_ms` as a short
/// human-readable label (`"just now"`, `"5 min ago"`, `"3 h ago"`, `"2 d ago"`).
#[must_use]
pub fn relative_ago(now_ms: u64, then_ms: u64) -> String {
    let secs = now_ms.saturating_sub(then_ms) / 1000;
    match secs {
        0..60 => "just now".to_owned(),
        60..3600 => format!("{} min ago", secs / 60),
        3600..86400 => format!("{} h ago", secs / 3600),
        _ => format!("{} d ago", secs / 86400),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn civil_and_formatted_dates_respect_utc_offsets() {
        assert_eq!(civil_date(0), (1970, 1, 1));
        assert_eq!(civil_date(1_709_634_600_000), (2024, 3, 5));
        assert_eq!(short_date(1_709_634_600_000, 0, 2024), "Mar 5");
        assert_eq!(short_date(1_709_634_600_000, 0, 2026), "Mar 5, 2024");
        assert_eq!(long_date(1_709_634_600_000, 0), "March 5, 2024");
        assert_eq!(
            long_datetime(1_797_031_800_000, 0),
            "December 11, 2026, 23:30"
        );
        assert_eq!(
            long_datetime(1_797_031_800_000, 3600),
            "December 12, 2026, 00:30"
        );
        assert_eq!(long_datetime(0, 0), "—");
    }

    #[test]
    fn relative_ago_formats_expected_buckets() {
        assert_eq!(relative_ago(50_000, 10_000), "just now");
        assert_eq!(relative_ago(300_000, 0), "5 min ago");
        assert_eq!(relative_ago(10_800_000, 0), "3 h ago");
        assert_eq!(relative_ago(172_800_000, 0), "2 d ago");
    }
}
