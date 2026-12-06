//! Integration tests for format utilities

use revue::utils::format::*;

#[test]
fn test_format_duration() {
    assert_eq!(format_duration(0), "0 seconds");
    assert_eq!(format_duration(1), "1 second");
    assert_eq!(format_duration(60), "1 minute");
    assert_eq!(format_duration(90), "1 minute, 30 seconds");
    assert_eq!(format_duration(3600), "1 hour");
    assert_eq!(format_duration(3661), "1 hour, 1 minute, 1 second");
    assert_eq!(format_duration(86400), "1 day");
}

#[test]
fn test_format_duration_short() {
    assert_eq!(format_duration_short(0), "0s");
    assert_eq!(format_duration_short(90), "1m 30s");
    assert_eq!(format_duration_short(3661), "1h 1m 1s");
    assert_eq!(format_duration_short(86400), "1d");
}

#[test]
fn test_format_duration_compact() {
    assert_eq!(format_duration_compact(30), "30s");
    assert_eq!(format_duration_compact(90), "1m");
    assert_eq!(format_duration_compact(3661), "1h");
    assert_eq!(format_duration_compact(86400), "1d");
}

#[test]
fn test_format_relative_time() {
    assert_eq!(format_relative_time(30), "just now");
    assert_eq!(format_relative_time(60), "1 minute ago");
    assert_eq!(format_relative_time(120), "2 minutes ago");
    assert_eq!(format_relative_time(3600), "1 hour ago");
    assert_eq!(format_relative_time(7200), "2 hours ago");
    assert_eq!(format_relative_time(86400), "1 day ago");
}

#[test]
fn test_format_relative_time_short() {
    assert_eq!(format_relative_time_short(30), "now");
    assert_eq!(format_relative_time_short(60), "1m ago");
    assert_eq!(format_relative_time_short(3600), "1h ago");
    assert_eq!(format_relative_time_short(86400), "1d ago");
}

#[test]
fn test_format_relative_time_never_says_zero_months_or_years() {
    const DAY: u64 = 86400;
    let cases = [
        (27 * DAY, "3 weeks ago", "3w ago"),
        (28 * DAY, "1 month ago", "1mo ago"),
        (29 * DAY, "1 month ago", "1mo ago"),
        (30 * DAY, "1 month ago", "1mo ago"),
        (359 * DAY, "11 months ago", "11mo ago"),
        (360 * DAY, "1 year ago", "1y ago"),
        (364 * DAY, "1 year ago", "1y ago"),
        (365 * DAY, "1 year ago", "1y ago"),
        (730 * DAY, "2 years ago", "2y ago"),
    ];
    for (secs, long, short) in cases {
        assert_eq!(format_relative_time(secs), long, "{} days", secs / DAY);
        assert_eq!(
            format_relative_time_short(secs),
            short,
            "{} days",
            secs / DAY
        );
    }
}

#[test]
fn test_format_size() {
    assert_eq!(format_size(500), "500 B");
    assert_eq!(format_size(1024), "1.0 KB");
    assert_eq!(format_size(1536), "1.5 KB");
    assert_eq!(format_size(1048576), "1.0 MB");
    assert_eq!(format_size(1073741824), "1.0 GB");
}

#[test]
fn test_format_size_compact() {
    assert_eq!(format_size_compact(500), "500");
    assert_eq!(format_size_compact(1024), "1K");
    assert_eq!(format_size_compact(1536), "1.5K");
    assert_eq!(format_size_compact(1048576), "1M");
}

/// Each function with its base, its units above bytes, the separator
/// before a unit, and how it shows `base - 1` and `base` bytes
type SizeFormat = (
    fn(u64) -> String,
    u64,
    &'static [&'static str],
    &'static str,
    [&'static str; 2],
);

fn size_formats() -> [SizeFormat; 3] {
    [
        (
            format_size,
            1024,
            &["KB", "MB", "GB", "TB", "PB"],
            " ",
            ["1023 B", "1.0 KB"],
        ),
        (
            format_size_si,
            1000,
            &["kB", "MB", "GB", "TB", "PB"],
            " ",
            ["999 B", "1.0 kB"],
        ),
        (
            format_size_compact,
            1024,
            &["K", "M", "G", "T"],
            "",
            ["1023", "1K"],
        ),
    ]
}

#[test]
fn sizes_carry_into_the_next_unit_after_rounding() {
    assert_eq!(format_size(1_048_575), "1.0 MB");
    assert_eq!(format_size_si(999_999), "1.0 MB");
    // Not a whole number of megabytes, so the decimal stays (as 1025 is
    // "1.0K", and format_number_short(999_950) is "1.0M")
    assert_eq!(format_size_compact(1_048_575), "1.0M");
    for (format, base, units, sep, first) in size_formats() {
        // Bytes to the first unit: whole bytes, nothing to round
        assert_eq!([format(base - 1), format(base)], first);
        for (i, pair) in units.windows(2).enumerate() {
            let next = base.pow(i as u32 + 2);
            let unit = base.pow(i as u32 + 1);
            // Just below the boundary: rounds to the base, carried
            assert_eq!(
                format(next - 1),
                format!("1.0{sep}{}", pair[1]),
                "{}",
                next - 1
            );
            // The largest value that still reads below the base
            let below = unit * (base * 10 - 1) / 10 + unit / 40;
            assert_eq!(
                format(below),
                format!("{}.9{sep}{}", base - 1, pair[0]),
                "{below}"
            );
        }
        // The last unit has no next one to carry into
        let last = base.pow(units.len() as u32 + 1);
        let top = units[units.len() - 1];
        assert_eq!(
            format(last - 1),
            format!("{base}.0{sep}{top}"),
            "{}",
            last - 1
        );
    }
}

#[test]
fn test_format_number() {
    assert_eq!(format_number(100), "100");
    assert_eq!(format_number(1000), "1,000");
    assert_eq!(format_number(1234567), "1,234,567");
}

#[test]
fn test_format_number_short() {
    assert_eq!(format_number_short(500), "500");
    assert_eq!(format_number_short(1500), "1.5K");
    assert_eq!(format_number_short(1000000), "1M");
    assert_eq!(format_number_short(1500000), "1.5M");
}

#[test]
fn short_number_carries_into_the_next_unit() {
    // #1670: the unit is chosen after rounding
    assert_eq!(format_number_short(999), "999");
    assert_eq!(format_number_short(1000), "1K");
    assert_eq!(format_number_short(999_000), "999K");
    assert_eq!(format_number_short(999_499), "999.5K");
    assert_eq!(format_number_short(999_500), "999.5K");
    assert_eq!(format_number_short(999_949), "999.9K");
    assert_eq!(format_number_short(999_950), "1.0M");
    assert_eq!(format_number_short(999_999), "1.0M");
    assert_eq!(format_number_short(1_000_000), "1M");
    assert_eq!(format_number_short(1_999_950), "2.0M");
    assert_eq!(format_number_short(999_950_000), "1.0B");
    assert_eq!(format_number_short(999_999_999), "1.0B");
    assert_eq!(format_number_short(1_000_000_000), "1B");
    // B is the last unit
    assert_eq!(format_number_short(999_999_999_999), "1000.0B");
    assert_eq!(format_number_short(u64::MAX), "18446744073.7B");
}

#[test]
fn short_number_rounds_half_away_from_zero() {
    // f64 formatting rounded 1.25 to even ("1.2K")
    assert_eq!(format_number_short(1250), "1.3K");
    assert_eq!(format_number_short(1249), "1.2K");
    assert_eq!(format_number_short(1_050_000), "1.1M");
    assert_eq!(format_number_short(1_000_040), "1.0M");
}

#[test]
fn test_format_percent() {
    assert_eq!(format_percent(0.0), "0%");
    assert_eq!(format_percent(0.5), "50%");
    assert_eq!(format_percent(1.0), "100%");
    assert_eq!(format_percent(0.333), "33%");
}

#[test]
fn percent_reads_done_and_empty_only_at_the_ends() {
    assert_eq!(format_percent(0.996), "99%");
    assert_eq!(format_percent(0.995), "99%");
    assert_eq!(format_percent(0.994), "99%");
    assert_eq!(format_percent(0.999_999), "99%");
    assert_eq!(format_percent(0.004), "1%");
    assert_eq!(format_percent(0.000_001), "1%");
    assert_eq!(format_percent(0.005), "1%");
    assert_eq!(format_percent(0.015), "2%");
    // Past the ends: one step outside 100% and 0%
    assert_eq!(format_percent(1.004), "101%");
    assert_eq!(format_percent(-0.004), "-1%");
    assert_eq!(format_percent(-0.0), "0%");
}

#[test]
fn precise_percent_reads_done_and_empty_only_at_the_ends() {
    assert_eq!(format_percent_precise(0.0, 2), "0.00%");
    assert_eq!(format_percent_precise(1.0, 2), "100.00%");
    assert_eq!(format_percent_precise(0.5, 2), "50.00%");
    assert_eq!(format_percent_precise(0.12345, 2), "12.35%");
    assert_eq!(format_percent_precise(0.99999, 2), "99.99%");
    assert_eq!(format_percent_precise(0.99994, 2), "99.99%");
    assert_eq!(format_percent_precise(0.00001, 2), "0.01%");
    assert_eq!(format_percent_precise(0.000_000_1, 1), "0.1%");
    assert_eq!(format_percent_precise(0.999_999, 0), "99%");
    assert_eq!(format_percent_precise(0.25, 0), "25%");
    // Past the ends: one step outside 100% and 0%
    assert_eq!(format_percent_precise(1.00001, 2), "100.01%");
    assert_eq!(format_percent_precise(-0.00001, 2), "-0.01%");
    assert_eq!(format_percent_precise(-0.0, 1), "0.0%");
    assert_eq!(format_percent_precise(f64::NAN, 1), "NaN%");
}

#[test]
fn test_pluralize() {
    assert_eq!(pluralize(0, "item", "items"), "0 items");
    assert_eq!(pluralize(1, "item", "items"), "1 item");
    assert_eq!(pluralize(5, "item", "items"), "5 items");
}

#[test]
fn test_ordinal() {
    assert_eq!(ordinal(1), "1st");
    assert_eq!(ordinal(2), "2nd");
    assert_eq!(ordinal(3), "3rd");
    assert_eq!(ordinal(4), "4th");
    assert_eq!(ordinal(11), "11th");
    assert_eq!(ordinal(12), "12th");
    assert_eq!(ordinal(13), "13th");
    assert_eq!(ordinal(21), "21st");
    assert_eq!(ordinal(22), "22nd");
    assert_eq!(ordinal(23), "23rd");
}

#[test]
fn test_format_rate() {
    assert_eq!(format_rate(1024), "1.0 KB/s");
    assert_eq!(format_rate(1048576), "1.0 MB/s");
}

// Edge case tests for large values

#[test]
fn test_format_size_petabyte_range() {
    // Test very large values that might lose precision with f64
    let pb = 1_000_000_000_000_000_u64; // 1 PB
    let result = format_size(pb);
    // Should handle without panic, format may vary
    assert!(result.contains("PB") || result.contains("TB") || result.contains("EB"));
}
