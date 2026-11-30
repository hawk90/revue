//! Formatting utilities
//!
//! Provides human-friendly formatting for durations, sizes, numbers, and more.
//!
//! # Example
//!
//! ```
//! use revue::utils::format::{format_duration_short, format_relative_time, format_size};
//!
//! assert_eq!(format_duration_short(3661), "1h 1m 1s");
//! assert_eq!(format_size(1536), "1.5 KB");
//! assert_eq!(format_relative_time(3600), "1 hour ago");
//! ```

use std::time::Duration;

// ============================================================================
// Duration Formatting
// ============================================================================

/// Decomposed duration parts
struct DurationParts {
    days: u64,
    hours: u64,
    minutes: u64,
    seconds: u64,
}

impl DurationParts {
    fn from_seconds(seconds: u64) -> Self {
        Self {
            days: seconds / 86400,
            hours: (seconds % 86400) / 3600,
            minutes: (seconds % 3600) / 60,
            seconds: seconds % 60,
        }
    }
}

/// Format a duration in seconds to a human-readable string
///
/// # Example
///
/// ```
/// use revue::utils::format::format_duration;
///
/// assert_eq!(format_duration(90), "1 minute, 30 seconds");
/// assert_eq!(format_duration(3661), "1 hour, 1 minute, 1 second");
/// ```
pub fn format_duration(seconds: u64) -> String {
    if seconds == 0 {
        return "0 seconds".to_string();
    }

    let p = DurationParts::from_seconds(seconds);
    let mut parts = Vec::new();

    if p.days > 0 {
        parts.push(format!(
            "{} {}",
            p.days,
            if p.days == 1 { "day" } else { "days" }
        ));
    }
    if p.hours > 0 {
        parts.push(format!(
            "{} {}",
            p.hours,
            if p.hours == 1 { "hour" } else { "hours" }
        ));
    }
    if p.minutes > 0 {
        parts.push(format!(
            "{} {}",
            p.minutes,
            if p.minutes == 1 { "minute" } else { "minutes" }
        ));
    }
    if p.seconds > 0 || parts.is_empty() {
        parts.push(format!(
            "{} {}",
            p.seconds,
            if p.seconds == 1 { "second" } else { "seconds" }
        ));
    }

    parts.join(", ")
}

/// Format a duration in short form
///
/// # Example
///
/// ```
/// use revue::utils::format::format_duration_short;
///
/// assert_eq!(format_duration_short(90), "1m 30s");
/// assert_eq!(format_duration_short(3661), "1h 1m 1s");
/// assert_eq!(format_duration_short(86400), "1d");
/// ```
pub fn format_duration_short(seconds: u64) -> String {
    if seconds == 0 {
        return "0s".to_string();
    }

    let p = DurationParts::from_seconds(seconds);
    let mut parts = Vec::new();

    if p.days > 0 {
        parts.push(format!("{}d", p.days));
    }
    if p.hours > 0 {
        parts.push(format!("{}h", p.hours));
    }
    if p.minutes > 0 {
        parts.push(format!("{}m", p.minutes));
    }
    if p.seconds > 0 || parts.is_empty() {
        parts.push(format!("{}s", p.seconds));
    }

    parts.join(" ")
}

/// Format a duration showing only the largest unit
///
/// # Example
///
/// ```
/// use revue::utils::format::format_duration_compact;
///
/// assert_eq!(format_duration_compact(90), "1m");
/// assert_eq!(format_duration_compact(3661), "1h");
/// assert_eq!(format_duration_compact(86400), "1d");
/// ```
pub fn format_duration_compact(seconds: u64) -> String {
    if seconds == 0 {
        return "0s".to_string();
    }

    let p = DurationParts::from_seconds(seconds);

    if p.days > 0 {
        format!("{}d", p.days)
    } else if p.hours > 0 {
        format!("{}h", p.hours)
    } else if p.minutes > 0 {
        format!("{}m", p.minutes)
    } else {
        format!("{}s", p.seconds)
    }
}

/// Format a Duration struct
pub fn format_std_duration(duration: Duration) -> String {
    format_duration(duration.as_secs())
}

/// Format a Duration struct in short form
pub fn format_std_duration_short(duration: Duration) -> String {
    format_duration_short(duration.as_secs())
}

// ============================================================================
// Relative Time Formatting
// ============================================================================

/// Format seconds as relative time (time ago)
///
/// # Example
///
/// ```
/// use revue::utils::format::format_relative_time;
///
/// assert_eq!(format_relative_time(30), "just now");
/// assert_eq!(format_relative_time(90), "1 minute ago");
/// assert_eq!(format_relative_time(7200), "2 hours ago");
/// ```
pub fn format_relative_time(seconds_ago: u64) -> String {
    if seconds_ago < 60 {
        return "just now".to_string();
    }

    let minutes = seconds_ago / 60;
    if minutes < 60 {
        return format!(
            "{} {} ago",
            minutes,
            if minutes == 1 { "minute" } else { "minutes" }
        );
    }

    let hours = seconds_ago / 3600;
    if hours < 24 {
        return format!(
            "{} {} ago",
            hours,
            if hours == 1 { "hour" } else { "hours" }
        );
    }

    let days = seconds_ago / 86400;
    if days < 7 {
        return format!("{} {} ago", days, if days == 1 { "day" } else { "days" });
    }

    let weeks = days / 7;
    if weeks < 4 {
        return format!(
            "{} {} ago",
            weeks,
            if weeks == 1 { "week" } else { "weeks" }
        );
    }

    // 28 and 29 days are past four weeks but short of a 30-day month
    let months = (days / 30).max(1);
    if months < 12 {
        return format!(
            "{} {} ago",
            months,
            if months == 1 { "month" } else { "months" }
        );
    }

    // 360 to 364 days are twelve 30-day months but short of a 365-day year
    let years = (days / 365).max(1);
    format!(
        "{} {} ago",
        years,
        if years == 1 { "year" } else { "years" }
    )
}

/// Format relative time in short form
///
/// # Example
///
/// ```
/// use revue::utils::format::format_relative_time_short;
///
/// assert_eq!(format_relative_time_short(30), "now");
/// assert_eq!(format_relative_time_short(90), "1m ago");
/// assert_eq!(format_relative_time_short(7200), "2h ago");
/// ```
pub fn format_relative_time_short(seconds_ago: u64) -> String {
    if seconds_ago < 60 {
        return "now".to_string();
    }

    let minutes = seconds_ago / 60;
    if minutes < 60 {
        return format!("{}m ago", minutes);
    }

    let hours = seconds_ago / 3600;
    if hours < 24 {
        return format!("{}h ago", hours);
    }

    let days = seconds_ago / 86400;
    if days < 7 {
        return format!("{}d ago", days);
    }

    let weeks = days / 7;
    if weeks < 4 {
        return format!("{}w ago", weeks);
    }

    // 28 and 29 days are past four weeks but short of a 30-day month
    let months = (days / 30).max(1);
    if months < 12 {
        return format!("{}mo ago", months);
    }

    // 360 to 364 days are twelve 30-day months but short of a 365-day year
    let years = (days / 365).max(1);
    format!("{}y ago", years)
}

// ============================================================================
// Size Formatting
// ============================================================================

/// Format bytes as a human-readable size
///
/// Uses binary units (1 KB = 1024 bytes).
///
/// # Example
///
/// ```
/// use revue::utils::format::format_size;
///
/// assert_eq!(format_size(500), "500 B");
/// assert_eq!(format_size(1024), "1.0 KB");
/// assert_eq!(format_size(1536), "1.5 KB");
/// assert_eq!(format_size(1048576), "1.0 MB");
/// ```
pub fn format_size(bytes: u64) -> String {
    const UNITS: [&str; 5] = ["KB", "MB", "GB", "TB", "PB"];
    match scale_bytes(bytes, 1024, UNITS.len()) {
        None => format!("{} B", bytes),
        Some((val, unit)) => format!("{:.1} {}", val, UNITS[unit]),
    }
}

/// `bytes` in the largest unit (a power of `base`, up to `units` of them)
/// it reaches, or None below the first unit
///
/// The unit is chosen after rounding to one decimal: 1_048_575 bytes is
/// 1023.999 KB, which rounds to 1024.0 KB, so it is 1.0 MB (#1680).
fn scale_bytes(bytes: u64, base: u64, units: usize) -> Option<(f64, usize)> {
    if bytes < base {
        return None;
    }
    let mut unit = 0;
    let mut size = base;
    while unit + 1 < units && bytes / size >= base {
        unit += 1;
        size *= base;
    }
    let mut val = bytes as f64 / size as f64;
    let rounded: f64 = format!("{:.1}", val).parse().unwrap_or(val);
    if unit + 1 < units && rounded >= base as f64 {
        unit += 1;
        val /= base as f64;
    }
    Some((val, unit))
}

/// Format bytes using SI units (1 KB = 1000 bytes)
pub fn format_size_si(bytes: u64) -> String {
    const UNITS: [&str; 5] = ["kB", "MB", "GB", "TB", "PB"];
    match scale_bytes(bytes, 1000, UNITS.len()) {
        None => format!("{} B", bytes),
        Some((val, unit)) => format!("{:.1} {}", val, UNITS[unit]),
    }
}

/// Format bytes in compact form (no space, shorter units)
///
/// # Example
///
/// ```
/// use revue::utils::format::format_size_compact;
///
/// assert_eq!(format_size_compact(1536), "1.5K");
/// assert_eq!(format_size_compact(1048576), "1M");
/// ```
pub fn format_size_compact(bytes: u64) -> String {
    const UNITS: [&str; 4] = ["K", "M", "G", "T"];
    match scale_bytes(bytes, 1024, UNITS.len()) {
        None => format!("{}", bytes),
        Some((val, unit)) if val == val.trunc() => format!("{}{}", val as u64, UNITS[unit]),
        Some((val, unit)) => format!("{:.1}{}", val, UNITS[unit]),
    }
}

/// Format a transfer rate (bytes per second)
///
/// # Example
///
/// ```
/// use revue::utils::format::format_rate;
///
/// assert_eq!(format_rate(1536), "1.5 KB/s");
/// assert_eq!(format_rate(1048576), "1.0 MB/s");
/// ```
pub fn format_rate(bytes_per_second: u64) -> String {
    format!("{}/s", format_size(bytes_per_second))
}

/// Format a transfer rate in compact form
pub fn format_rate_compact(bytes_per_second: u64) -> String {
    format!("{}/s", format_size_compact(bytes_per_second))
}

// ============================================================================
// Number Formatting
// ============================================================================

/// Format a number with thousand separators
///
/// # Example
///
/// ```
/// use revue::utils::format::format_number;
///
/// assert_eq!(format_number(1234567), "1,234,567");
/// ```
pub fn format_number(n: u64) -> String {
    let s = n.to_string();
    let mut result = String::new();
    let chars: Vec<char> = s.chars().collect();

    for (i, ch) in chars.iter().enumerate() {
        if i > 0 && (chars.len() - i).is_multiple_of(3) {
            result.push(',');
        }
        result.push(*ch);
    }

    result
}

/// Format a number with K/M/B suffixes
///
/// One decimal, unless the number is a whole number of its unit. The
/// decimal is rounded half away from zero, and a value that rounds to 1000
/// of a unit is written in the next one.
///
/// # Example
///
/// ```
/// use revue::utils::format::format_number_short;
///
/// assert_eq!(format_number_short(1500), "1.5K");
/// assert_eq!(format_number_short(1500000), "1.5M");
/// // Rounded half away from zero, then carried into the next unit
/// assert_eq!(format_number_short(999_950), "1.0M");
/// ```
pub fn format_number_short(n: u64) -> String {
    use super::number_fit::Dec;

    const UNITS: [&str; 3] = ["K", "M", "B"];
    if n < 1000 {
        return n.to_string();
    }
    let dec = Dec::from_u64(n);
    let lead = dec.lead().unwrap_or(0);
    // The unit is chosen after rounding: 999_950 rounds to 1000.0K, which
    // is 1.0M (#1670)
    let mut unit = (lead / 3).clamp(1, 3) as usize;
    loop {
        let scale = 3 * unit as i32;
        let decimals = if dec.is_multiple_of(scale) { 0 } else { 1 };
        let rounded = dec.round_to(scale - decimals as i32);
        if unit < 3 && rounded.lead().is_some_and(|l| l >= scale + 3) {
            unit += 1;
            continue;
        }
        return format!("{}{}", dec.mantissa(scale, decimals), UNITS[unit - 1]);
    }
}

/// Format a percentage
///
/// Rounded to a whole percent, but it reads `100%` only when `ratio` is
/// exactly 1 and `0%` only when it is exactly 0: a ratio that rounds to
/// either is shown one percent toward its real value (#1665).
///
/// # Example
///
/// ```
/// use revue::utils::format::format_percent;
///
/// assert_eq!(format_percent(0.5), "50%");
/// assert_eq!(format_percent(0.333), "33%");
/// // Not done yet, and started
/// assert_eq!(format_percent(0.996), "99%");
/// assert_eq!(format_percent(0.004), "1%");
/// ```
pub fn format_percent(ratio: f64) -> String {
    if !ratio.is_finite() {
        // Clamp to i32 range to prevent overflow, then format
        let percent = (ratio * 100.0).round();
        let clamped = percent.clamp(i32::MIN as f64, i32::MAX as f64) as i32;
        return format!("{}%", clamped);
    }
    super::number_fit::fit_percent(ratio, usize::MAX, Some(0))
}

/// Format a percentage with exactly `decimals` decimals
///
/// Like [`format_percent`], it reads 100% only at exactly 1 and 0% only at
/// exactly 0: a value that rounds to either is shown one step (one unit of
/// the last decimal) toward its real value.
///
/// # Example
///
/// ```
/// use revue::utils::format::format_percent_precise;
///
/// assert_eq!(format_percent_precise(0.5, 2), "50.00%");
/// assert_eq!(format_percent_precise(0.99999, 2), "99.99%");
/// assert_eq!(format_percent_precise(0.00001, 2), "0.01%");
/// ```
pub fn format_percent_precise(ratio: f64, decimals: usize) -> String {
    if !ratio.is_finite() {
        return format!("{:.1$}%", ratio * 100.0, decimals);
    }
    super::number_fit::fit_percent(ratio, usize::MAX, Some(decimals))
}

// ============================================================================
// Miscellaneous
// ============================================================================

/// Pluralize a word based on count
///
/// # Example
///
/// ```
/// use revue::utils::format::pluralize;
///
/// assert_eq!(pluralize(1, "item", "items"), "1 item");
/// assert_eq!(pluralize(5, "item", "items"), "5 items");
/// ```
pub fn pluralize(count: u64, singular: &str, plural: &str) -> String {
    if count == 1 {
        format!("{} {}", count, singular)
    } else {
        format!("{} {}", count, plural)
    }
}

/// Pluralize with "s" suffix
pub fn pluralize_s(count: u64, word: &str) -> String {
    if count == 1 {
        format!("{} {}", count, word)
    } else {
        format!("{} {}s", count, word)
    }
}

/// Ordinal suffix for a number
///
/// # Example
///
/// ```
/// use revue::utils::format::ordinal;
///
/// assert_eq!(ordinal(1), "1st");
/// assert_eq!(ordinal(2), "2nd");
/// assert_eq!(ordinal(3), "3rd");
/// assert_eq!(ordinal(4), "4th");
/// assert_eq!(ordinal(11), "11th");
/// assert_eq!(ordinal(21), "21st");
/// ```
pub fn ordinal(n: u64) -> String {
    let suffix = match (n % 10, n % 100) {
        (1, 11) => "th",
        (2, 12) => "th",
        (3, 13) => "th",
        (1, _) => "st",
        (2, _) => "nd",
        (3, _) => "rd",
        _ => "th",
    };
    format!("{}{}", n, suffix)
}
