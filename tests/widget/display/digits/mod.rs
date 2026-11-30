//! Digits widget tests

mod format_1066;
mod view;

use revue::layout::Rect;
use revue::render::Buffer;
use revue::style::Color;
use revue::widget::clock;
use revue::widget::digits;
use revue::widget::traits::RenderContext;
use revue::widget::DigitStyle;
use revue::widget::Digits;
use revue::widget::StyledView;
use revue::widget::View;

/// Block glyph rows, written out here rather than read from the library:
/// digits, then `:`, `.` and `-`; anything else is three blank columns.
pub(crate) fn block_glyph(c: char) -> [&'static str; 5] {
    const DIGITS: [[&str; 5]; 10] = [
        ["███", "█ █", "█ █", "█ █", "███"],
        ["  █", "  █", "  █", "  █", "  █"],
        ["███", "  █", "███", "█  ", "███"],
        ["███", "  █", "███", "  █", "███"],
        ["█ █", "█ █", "███", "  █", "  █"],
        ["███", "█  ", "███", "  █", "███"],
        ["███", "█  ", "███", "█ █", "███"],
        ["███", "  █", "  █", "  █", "  █"],
        ["███", "█ █", "███", "█ █", "███"],
        ["███", "█ █", "███", "  █", "███"],
    ];
    match c {
        '0'..='9' => DIGITS[c as usize - '0' as usize],
        ':' => [" ", "█", " ", "█", " "],
        '.' => [" ", " ", " ", " ", "█"],
        '-' => ["   ", "   ", "███", "   ", "   "],
        _ => ["   "; 5],
    }
}

/// The five Block rows for `shown`: each glyph followed by one blank column.
pub(crate) fn block_lines(shown: &str) -> Vec<String> {
    (0..5)
        .map(|y| {
            shown
                .chars()
                .map(|c| format!("{} ", block_glyph(c)[y]))
                .collect()
        })
        .collect()
}

// =========================================================================
// Digits creation tests
// =========================================================================

#[test]
fn test_digits_new() {
    let d = Digits::new(42);
    // Public API available: format_value()
    assert_eq!(d.format_value(), "42");
}

#[test]
fn test_digits_from_float() {
    let d = Digits::from_float(12.345, 2);
    assert_eq!(d.format_value(), "12.35");

    // from_float 메서드 테스트
    let d = Digits::from_float(12.3456, 2);
    let lines = d.render_lines();
    assert_eq!(lines.len(), 5);
    // 점이 렌더링되어야 함
    assert!(lines[4].contains('█')); // 점은 마지막 줄
}

#[test]
fn test_digits_time() {
    let d = Digits::time(12, 34, 56);
    assert_eq!(d.format_value(), "12:34:56");

    // 시간 형식 생성 테스트 (HH:MM:SS)
    let d = Digits::time(12, 34, 56);
    let lines = d.render_lines();
    assert_eq!(lines.len(), 5);
    // 콜론이 있어야 함
    assert!(lines.iter().any(|l| l.contains('█')));
}

#[test]
fn test_digits_clock() {
    let d = Digits::clock(9, 30);
    assert_eq!(d.format_value(), "09:30");

    // 시계 형식 생성 테스트 (HH:MM)
    let d = Digits::clock(9, 30);
    let lines = d.render_lines();
    assert_eq!(lines.len(), 5);
}

#[test]
fn test_digits_timer() {
    let d = Digits::timer(3661); // 1h 1m 1s
    assert_eq!(d.format_value(), "01:01:01");

    let d2 = Digits::timer(65); // 1m 5s
    assert_eq!(d2.format_value(), "01:05");
}

#[test]
fn test_digits_separator() {
    let d = Digits::new(1234567).separator(',');
    assert_eq!(d.format_value(), "1,234,567");
}

#[test]
fn test_digits_min_width() {
    let d = Digits::new(42).min_width(5);
    assert_eq!(d.format_value(), "00042");
}

#[test]
fn test_digits_negative() {
    let d = Digits::new(-42).separator(',');
    let formatted = d.format_value();
    assert!(formatted.starts_with('-'));
}

#[test]
fn test_digits_decimal_separator() {
    // Only the integer part is grouped; the decimals are left alone
    let d = Digits::new("1234.5678").separator(',');
    assert_eq!(d.format_value(), "1,234.5678");
}

#[test]
fn test_helper_functions() {
    let d = digits(100);
    assert_eq!(d.format_value(), "100");

    let c = clock(12, 0);
    assert_eq!(c.format_value(), "12:00");

    let t = Digits::timer(90);
    assert_eq!(t.format_value(), "01:30");
}

// =========================================================================
// Thousands separator and format_value tests (public API)
// =========================================================================

#[test]
fn test_add_thousands_separator_small_number() {
    let d = Digits::new(123).separator(',');
    assert_eq!(d.format_value(), "123");
}

#[test]
fn test_thousands_separator_negative() {
    let d = Digits::new(-1234).separator(',');
    assert_eq!(d.format_value(), "-1,234");
}

#[test]
fn test_thousands_separator_large_negative() {
    let d = Digits::new(-1234567).separator(',');
    assert_eq!(d.format_value(), "-1,234,567");
}

#[test]
fn test_thousands_separator_with_decimal() {
    let d = Digits::new("1234.56").separator(',');
    assert_eq!(d.format_value(), "1,234.56");
}

#[test]
fn test_thousands_separator_negative_decimal() {
    let d = Digits::new("-1234.56").separator(',');
    assert_eq!(d.format_value(), "-1,234.56");
}

#[test]
fn test_thousands_separator_custom_char() {
    let d = Digits::new(1234567).separator('.');
    assert_eq!(d.format_value(), "1.234.567");

    let d = Digits::new(1234567).separator(' ');
    assert_eq!(d.format_value(), "1 234 567");
}

#[test]
fn test_thousands_separator_exact_thousands() {
    let d = Digits::new(1000).separator(',');
    assert_eq!(d.format_value(), "1,000");

    let d = Digits::new(1000000).separator(',');
    assert_eq!(d.format_value(), "1,000,000");
}

// =========================================================================
// format_value edge cases (public API)
// =========================================================================

#[test]
fn test_format_value_empty() {
    let d = Digits::new("");
    assert_eq!(d.format_value(), "");
}

#[test]
fn test_format_value_with_min_width_greater_than_length() {
    let d = Digits::new("42").min_width(6);
    assert_eq!(d.format_value(), "000042");
}

#[test]
fn test_format_value_with_min_width_equal_to_length() {
    let d = Digits::new("123456").min_width(6);
    assert_eq!(d.format_value(), "123456");
}

#[test]
fn test_format_value_with_min_width_less_than_length() {
    let d = Digits::new("123456").min_width(3);
    assert_eq!(d.format_value(), "123456");
}

#[test]
fn test_format_value_both_min_width_and_separator() {
    let d = Digits::new("123456").min_width(6).separator(',');
    assert_eq!(d.format_value(), "123,456");
}

#[test]
fn test_format_value_leading_zeros_with_separator() {
    let d = Digits::new("123").min_width(6).separator(',');
    // First pad with zeros, then add separator
    let result = d.format_value();
    assert_eq!(result, "000,123");
}

// =========================================================================
// render_lines with different styles (public API)
// =========================================================================

#[test]
fn test_render_lines_thin_style() {
    let d = Digits::new("05").style(DigitStyle::Thin);
    let lines = d.render_lines();
    assert_eq!(lines.len(), 5);
    assert!(lines[0].contains('┌'));
}

#[test]
fn test_render_lines_ascii_style() {
    let d = Digits::new("56").style(DigitStyle::Ascii);
    let lines = d.render_lines();
    assert_eq!(lines.len(), 5);
    assert!(lines[0].contains('+'));
}

#[test]
fn test_render_lines_braille_style() {
    let d = Digits::new("78").style(DigitStyle::Braille);
    let lines = d.render_lines();
    assert_eq!(lines.len(), 4); // Braille is 4 rows high
    assert!(lines[0].contains('⣰'));
}

#[test]
fn test_render_lines_unknown_chars_use_space() {
    let d = Digits::new("abc").style(DigitStyle::Block);
    let lines = d.render_lines();
    assert_eq!(lines.len(), 5);
    // Unknown chars should render as spaces
    assert!(lines[0].contains("   "));
}

// =========================================================================
// Builder setter tests (public API)
// =========================================================================

#[test]
fn test_from_int() {
    let d = Digits::from_int(-12345);
    assert_eq!(d.format_value(), "-12345");
}

#[test]
fn test_timer_zero_seconds() {
    let d = Digits::timer(0);
    assert_eq!(d.format_value(), "00:00");
}

#[test]
fn test_timer_exactly_one_hour() {
    let d = Digits::timer(3600);
    assert_eq!(d.format_value(), "01:00:00");
}

#[test]
fn test_digit_style_default() {
    assert_eq!(DigitStyle::default(), DigitStyle::Block);
}

#[test]
fn test_leading_zeros_changes_output() {
    let with = Digits::new(42).min_width(5).leading_zeros(true);
    let without = Digits::new(42).min_width(5).leading_zeros(false);
    assert_ne!(with.format_value(), without.format_value());
    assert_eq!(with.format_value(), "00042");
    assert_eq!(without.format_value(), "   42");
    // Zero padding stays the default
    assert_eq!(Digits::new(42).min_width(5).format_value(), "00042");
    // Blank padding goes before the sign and the separators
    assert_eq!(
        Digits::new(-42)
            .min_width(5)
            .leading_zeros(false)
            .format_value(),
        "  -42"
    );
    assert_eq!(
        Digits::new(1234)
            .min_width(7)
            .separator(',')
            .leading_zeros(false)
            .format_value(),
        // The width "0,001,234" takes with zeros (#1066)
        "    1,234"
    );
}

#[test]
fn test_leading_zeros_off_renders_blank_columns() {
    let lines = Digits::new(7)
        .min_width(3)
        .leading_zeros(false)
        .render_lines();
    let zeros = Digits::new(7).min_width(3).render_lines();
    assert_ne!(lines, zeros);
    // The two padding digits are blank, only the 7 draws
    assert!(lines[0].trim_start().starts_with("███"));
    assert!(zeros[0].starts_with("███"));
}

// ─────────────────────────────────────────────────────────────────────────
// Constructor tests - 생성자 테스트
// ─────────────────────────────────────────────────────────────────────────

#[test]
fn test_digits_new_with_integer() {
    // 정수로 생성 테스트
    let d = Digits::new(42);
    assert_eq!(d.render_lines(), block_lines("42"));
}

#[test]
fn test_digits_new_with_string() {
    // 문자열로 생성 테스트
    let d = Digits::new("123");
    assert_eq!(d.render_lines(), block_lines("123"));
}

#[test]
fn test_digits_new_with_negative() {
    // 음수로 생성 테스트
    let d = Digits::new(-100);
    let lines = d.render_lines();
    // 마이너스 기호가 렌더링되어야 함
    assert!(lines.len() > 2); // 마이너스는 3번째 줄에 있음
    assert!(lines[2].contains('█')); // Block 스타일 기본
}

#[test]
fn test_digits_from_int() {
    // from_int 메서드 테스트
    let d = Digits::from_int(999);
    assert_eq!(d.format_value(), "999");
    assert_eq!(d.render_lines(), block_lines("999"));
}

#[test]
fn test_digits_from_float_zero_decimals() {
    // 소수점 없는 float 테스트: no dot is drawn
    let d = Digits::from_float(42.0, 0);
    assert_eq!(d.format_value(), "42");
    assert_eq!(d.render_lines(), block_lines("42"));
}

#[test]
fn test_digits_from_float_rounding() {
    // float 반올림 테스트
    let d = Digits::from_float(1.23456, 3);
    assert_eq!(d.format_value(), "1.235");
    let lines = d.render_lines();
    assert_eq!(lines.len(), 5);
}

// ─────────────────────────────────────────────────────────────────────────
// Time and clock methods - 시간 및 시계 메서드 테스트
// ─────────────────────────────────────────────────────────────────────────

#[test]
fn test_digits_time_single_digits() {
    // 한 자리 숫자 시간 테스트 (0 패딩)
    let d = Digits::time(5, 7, 9);
    assert_eq!(d.format_value(), "05:07:09");
    assert_eq!(d.render_lines(), block_lines("05:07:09"));
}

#[test]
fn test_digits_time_midnight() {
    // 자정 테스트
    let d = Digits::time(0, 0, 0);
    assert_eq!(d.render_lines(), block_lines("00:00:00"));
}

#[test]
fn test_digits_time_max_values() {
    // 최대값 테스트 (23:59:59)
    let d = Digits::time(23, 59, 59);
    assert_eq!(d.render_lines(), block_lines("23:59:59"));
}

#[test]
fn test_digits_clock_no_padding_needed() {
    // 패딩이 필요 없는 시간 테스트
    let d = Digits::clock(12, 45);
    assert_eq!(d.format_value(), "12:45");
    assert_eq!(d.render_lines(), block_lines("12:45"));
}

#[test]
fn test_digits_timer_with_hours() {
    // 시간이 포함된 타이머 테스트: two colons
    let d = Digits::timer(3661); // 1시간 1분 1초
    assert_eq!(d.render_lines(), block_lines("01:01:01"));
}

#[test]
fn test_digits_timer_minutes_only() {
    // 분만 있는 타이머 테스트
    let d = Digits::timer(65); // 1분 5초
    assert_eq!(d.render_lines(), block_lines("01:05"));
}

#[test]
fn test_digits_timer_seconds_only() {
    // 초만 있는 타이머 테스트
    let d = Digits::timer(45);
    assert_eq!(d.format_value(), "00:45");
}

#[test]
fn test_digits_timer_zero() {
    // 0초 타이머 테스트
    let d = Digits::timer(0);
    assert_eq!(d.render_lines(), block_lines("00:00"));
}

#[test]
fn test_digits_timer_large_value() {
    // 큰 타이머 값 테스트
    let d = Digits::timer(86400); // 24시간
    assert_eq!(d.format_value(), "24:00:00");
}

// ─────────────────────────────────────────────────────────────────────────
// Builder methods - 빌더 메서드 테스트
// ─────────────────────────────────────────────────────────────────────────

#[test]
fn test_digits_style_block() {
    // Block 스타일 테스트
    let d = Digits::new(123).style(DigitStyle::Block);
    let lines = d.render_lines();
    assert_eq!(lines.len(), 5);
    // Block 스타일은 █ 문자 사용
    assert!(lines[0].contains('█'));
}

#[test]
fn test_digits_style_thin() {
    // Thin 스타일 테스트
    let d = Digits::new(456).style(DigitStyle::Thin);
    let lines = d.render_lines();
    assert_eq!(lines.len(), 5);
    // Thin 스타일은 박스 드로잉 문자 사용
    assert!(lines[0].contains('┌') || lines[0].contains('─') || lines[0].contains('┐'));
}

#[test]
fn test_digits_style_ascii() {
    // ASCII 스타일 테스트
    let d = Digits::new(789).style(DigitStyle::Ascii);
    let lines = d.render_lines();
    assert_eq!(lines.len(), 5);
    // ASCII 스타일은 +, -, | 문자 사용
    assert!(lines[0].contains('+') || lines[0].contains('-'));
}

#[test]
fn test_digits_style_braille() {
    // Braille 스타일 테스트
    let d = Digits::new(999).style(DigitStyle::Braille);
    assert_eq!(
        d.render_lines(),
        ["⣰⣆ ⣰⣆ ⣰⣆ ", "⡧⡦ ⡧⡦ ⡧⡦ ", " ⢸  ⢸  ⢸ ", "⠤⠴ ⠤⠴ ⠤⠴ "]
    );
}

#[test]
fn test_digits_style_default() {
    // 기본 스타일 테스트
    let d = Digits::new(111);
    let height = d.height();
    assert_eq!(height, 5); // 기본값은 Block (높이 5)
}

// ─────────────────────────────────────────────────────────────────────────
// Dimension methods - 차원 메서드 테스트
// ─────────────────────────────────────────────────────────────────────────

#[test]
fn test_digits_height_default_styles() {
    // 기본 스타일의 높이 테스트 (5)
    assert_eq!(Digits::new(0).style(DigitStyle::Block).height(), 5);
    assert_eq!(Digits::new(0).style(DigitStyle::Thin).height(), 5);
    assert_eq!(Digits::new(0).style(DigitStyle::Ascii).height(), 5);
}

#[test]
fn test_digits_height_braille() {
    // Braille 스타일의 높이 테스트 (4)
    assert_eq!(Digits::new(0).style(DigitStyle::Braille).height(), 4);
}

#[test]
fn test_digits_digit_width_default_styles() {
    // 기본 스타일의 숫자 너비 테스트 (3)
    assert_eq!(Digits::new(0).style(DigitStyle::Block).digit_width(), 3);
    assert_eq!(Digits::new(0).style(DigitStyle::Thin).digit_width(), 3);
    assert_eq!(Digits::new(0).style(DigitStyle::Ascii).digit_width(), 3);
}

#[test]
fn test_digits_digit_width_braille() {
    // Braille 스타일의 숫자 너비 테스트 (2)
    assert_eq!(Digits::new(0).style(DigitStyle::Braille).digit_width(), 2);
}

// ─────────────────────────────────────────────────────────────────────────
// Render lines tests - 렌더링 라인 테스트
// ─────────────────────────────────────────────────────────────────────────

#[test]
fn test_digits_render_lines_single_digit() {
    // 한 자리 숫자 렌더링 테스트
    let d = Digits::new("5").style(DigitStyle::Block);
    assert_eq!(d.render_lines(), ["███ ", "█   ", "███ ", "  █ ", "███ "]);
}

#[test]
fn test_digits_render_lines_multiple_digits() {
    // 여러 자리 숫자 렌더링 테스트: three columns and a space per digit
    let d = Digits::new("123").style(DigitStyle::Block);
    let lines = d.render_lines();
    assert_eq!(lines, block_lines("123"));
    assert!(lines.iter().all(|l| l.chars().count() == 12));
}

#[test]
fn test_digits_render_lines_with_colon() {
    // 콜론이 포함된 시간 형식 렌더링 테스트: one column, dots on rows 1 and 3
    let d = Digits::new("12:34").style(DigitStyle::Block);
    let lines = d.render_lines();
    assert_eq!(lines, block_lines("12:34"));
    let colon: String = lines.iter().map(|l| l.chars().nth(8).unwrap()).collect();
    assert_eq!(colon, " █ █ ");
}

#[test]
fn test_digits_render_lines_with_decimal() {
    // 소수점이 포함된 숫자 렌더링 테스트: the dot is on the last row only
    let d = Digits::new("12.5").style(DigitStyle::Block);
    let lines = d.render_lines();
    assert_eq!(lines, block_lines("12.5"));
    let dot: String = lines.iter().map(|l| l.chars().nth(8).unwrap()).collect();
    assert_eq!(dot, "    █");
}

#[test]
fn test_digits_render_lines_with_negative() {
    // 음수 렌더링 테스트
    let d = Digits::new("-42").style(DigitStyle::Block);
    let lines = d.render_lines();
    assert_eq!(lines.len(), 5);
    // 마이너스 기호가 렌더링되어야 함
    assert!(lines[2].contains('█')); // 마이너스는 가운데 줄
}

#[test]
fn test_digits_render_lines_empty_value() {
    // 빈 값 렌더링 테스트
    let d = Digits::new("").style(DigitStyle::Block);
    let lines = d.render_lines();
    assert_eq!(lines.len(), 5);
    assert!(lines.iter().all(|l| l.is_empty()));
}

#[test]
fn test_digits_render_lines_with_separator_formatted() {
    // 구분자가 적용된 값 렌더링 테스트
    let d = Digits::new("10000").separator(',');
    let lines = d.render_lines();
    assert_eq!(lines.len(), 5);
    // 콤마는 공백으로 렌더링됨
    assert!(lines[0].contains(' '));
}

// ─────────────────────────────────────────────────────────────────────────
// Helper function tests - 헬퍼 함수 테스트
// ─────────────────────────────────────────────────────────────────────────

#[test]
fn test_helper_digits() {
    // digits() 헬퍼 함수 테스트
    let d = digits(42);
    assert_eq!(d.format_value(), "42");
    assert_eq!(d.render_lines(), Digits::new(42).render_lines());
}

#[test]
fn test_helper_digits_with_string() {
    // 문자열을 사용한 digits() 헬퍼 함수 테스트
    let d = digits("12345");
    assert_eq!(d.render_lines(), block_lines("12345"));
}

#[test]
fn test_helper_clock() {
    // clock() 헬퍼 함수 테스트
    let c = clock(9, 41);
    assert_eq!(c.format_value(), "09:41");
    assert_eq!(c.render_lines(), Digits::clock(9, 41).render_lines());
}

// ─────────────────────────────────────────────────────────────────────────
// Edge cases - 엣지 케이스 테스트
// ─────────────────────────────────────────────────────────────────────────

#[test]
fn test_digits_zero_value() {
    // 0 값 테스트
    let d = Digits::new(0);
    assert_eq!(d.render_lines(), ["███ ", "█ █ ", "█ █ ", "█ █ ", "███ "]);
}

#[test]
fn test_digits_large_number() {
    // 큰 숫자 테스트: nine glyphs, four columns each
    let d = Digits::new(999999999);
    let lines = d.render_lines();
    assert_eq!(lines, block_lines("999999999"));
    assert_eq!(lines[0].chars().count(), 36);
}

#[test]
fn test_digits_very_large_negative() {
    // 매우 큰 음수 테스트: the minus is the middle row of the first glyph
    let d = Digits::new(-999999999);
    let lines = d.render_lines();
    assert_eq!(lines, block_lines("-999999999"));
    assert!(lines[2].starts_with("███ "));
    assert!(lines[0].starts_with("    "));
}

#[test]
fn test_digits_float_with_many_decimals() {
    // 많은 소수점을 가진 float 테스트
    let d = Digits::from_float(1.0, 10);
    assert_eq!(d.format_value(), "1.0000000000");
    assert_eq!(d.render_lines(), block_lines("1.0000000000"));
}

#[test]
fn test_digits_time_boundary_values() {
    // 시간 경계값 테스트: the display keeps its width from 00:00:00 to 23:59:59
    let d1 = Digits::time(0, 0, 0);
    let lines1 = d1.render_lines();
    let d2 = Digits::time(23, 59, 59);
    let lines2 = d2.render_lines();
    for (a, b) in lines1.iter().zip(&lines2) {
        assert_eq!(a.chars().count(), b.chars().count());
    }
    assert_ne!(lines1, lines2);
}

#[test]
fn test_digits_timer_overflow_day() {
    // 하루를 넘는 타이머 테스트: hours keep counting past 24
    let d = Digits::timer(90000); // 25시간
    assert_eq!(d.format_value(), "25:00:00");
}

#[test]
fn test_digits_all_zeros() {
    // 모두 0인 숫자 테스트: the zeros are kept, not collapsed
    let d = Digits::new("00000");
    assert_eq!(d.render_lines(), block_lines("00000"));
    assert_eq!(d.render_lines()[0], "███ ".repeat(5));
}

#[test]
fn test_digits_repeated_nines() {
    // 반복되는 9 테스트
    let d = Digits::new("99999");
    assert_eq!(d.render_lines()[3], "  █ ".repeat(5));
}

#[test]
fn test_digits_clone() {
    // Digits 복제 테스트: the clone draws the same cells
    let d1 = Digits::new(42)
        .style(DigitStyle::Thin)
        .fg(Color::RED)
        .bg(Color::BLUE)
        .prefix("$")
        .suffix("%");

    let d2 = d1.clone();
    let (a, b) = (render(&d1, 12, 7), render(&d2, 12, 7));
    for y in 0..7 {
        for x in 0..12 {
            assert_eq!(a.get(x, y), b.get(x, y), "({x}, {y})");
        }
    }
    assert_eq!(row(&b, 5).trim_end(), "$42%");
}

#[test]
fn test_digits_time_colon_rendering() {
    // 시간 콜론 렌더링 테스트
    let d = Digits::new("12:34").style(DigitStyle::Block);
    let lines = d.render_lines();
    for (y, line) in lines.iter().enumerate() {
        let want = if y % 2 == 1 { '█' } else { ' ' };
        assert_eq!(line.chars().nth(8), Some(want), "row {y}");
    }
}

#[test]
fn test_digits_decimal_dot_rendering() {
    // 소수점 점 렌더링 테스트
    let d = Digits::new("3.14").style(DigitStyle::Block);
    let lines = d.render_lines();
    assert_eq!(lines, block_lines("3.14"));
    let dot: String = lines.iter().map(|l| l.chars().nth(4).unwrap()).collect();
    assert_eq!(dot, "    █");
}

#[test]
fn test_digits_multiple_special_chars() {
    // 여러 특수 문자가 포함된 값 테스트
    let d = Digits::new("-12.34");
    assert_eq!(d.render_lines(), block_lines("-12.34"));
}

// ─────────────────────────────────────────────────────────────────────────
// StyledView and CSS integration tests
// ─────────────────────────────────────────────────────────────────────────

#[test]
fn test_digits_element_id() {
    // CSS ID 설정 테스트
    let d = digits(42).element_id("my-digits");
    assert_eq!(View::id(&d), Some("my-digits"));
}

#[test]
fn test_digits_css_classes() {
    // CSS 클래스 설정 테스트
    let d = digits(123).class("display").class("large");

    assert!(d.has_class("display"));
    assert!(d.has_class("large"));
    assert!(!d.has_class("small"));
}

#[test]
fn test_digits_styled_view_methods() {
    // StyledView 메서드 테스트
    let mut d = digits(999);

    d.set_id("counter");
    assert_eq!(View::id(&d), Some("counter"));

    d.add_class("primary");
    assert!(d.has_class("primary"));

    d.remove_class("primary");
    assert!(!d.has_class("primary"));

    d.toggle_class("active");
    assert!(d.has_class("active"));

    d.toggle_class("active");
    assert!(!d.has_class("active"));
}

#[test]
fn test_digits_builder_chain() {
    // 빌더 체인 테스트
    let d = digits(12345)
        .style(DigitStyle::Thin)
        .fg(Color::CYAN)
        .bg(Color::BLACK)
        .prefix("$")
        .suffix(".00")
        .separator(',')
        .min_width(3)
        .leading_zeros(false)
        .element_id("price")
        .class("currency")
        .class("large");

    let mut buffer = Buffer::new(40, 10);
    let area = Rect::new(0, 0, 40, 10);
    let mut ctx = RenderContext::new(&mut buffer, area);

    d.render(&mut ctx);

    assert_eq!(View::id(&d), Some("price"));
    assert!(d.has_class("currency"));
    assert!(d.has_class("large"));
    // Thin glyphs of the grouped number, in the builder's colors
    assert_eq!(d.format_value(), "12,345");
    assert_draws_lines(&d, &buffer, 0, 0);
    assert!(row(&buffer, 0).starts_with("  │ ──┐"));
    let cell = buffer.get(2, 0).unwrap();
    assert_eq!((cell.fg, cell.bg), (Some(Color::CYAN), Some(Color::BLACK)));
    // The label below, with the value as the glyphs show it (#1066)
    assert!(row(&buffer, 5).starts_with("$12,345.00"));
    assert_eq!(buffer.get(0, 5).unwrap().fg, Some(Color::CYAN));
}

#[test]
fn test_digits_different_digit_patterns() {
    // 서로 다른 숫자 패턴 테스트: no two digits look alike
    let all: Vec<Vec<String>> = (0..10)
        .map(|i| Digits::new(i).style(DigitStyle::Block).render_lines())
        .collect();
    for i in 0..10 {
        assert_eq!(all[i], block_lines(&i.to_string()));
        for j in i + 1..10 {
            assert_ne!(all[i], all[j], "{i} and {j}");
        }
    }
}

#[test]
fn test_digits_timer_edge_cases() {
    // 타이머 엣지 케이스 테스트
    assert_eq!(Digits::timer(59).format_value(), "00:59");
    assert_eq!(Digits::timer(60).format_value(), "01:00");
    assert_eq!(Digits::timer(3599).format_value(), "59:59");
    // 3600초 (1시간): the hours appear
    assert_eq!(Digits::timer(3600).format_value(), "01:00:00");
}

#[test]
fn test_digits_float_edge_cases() {
    // Float 엣지 케이스 테스트
    assert_eq!(Digits::from_float(0.0, 2).format_value(), "0.00");
    assert_eq!(Digits::from_float(-12.34, 2).format_value(), "-12.34");
    assert_eq!(Digits::from_float(0.001, 3).format_value(), "0.001");
    assert_eq!(
        Digits::from_float(-12.34, 2).render_lines(),
        block_lines("-12.34")
    );
}

#[test]
fn test_digits_empty_string_value() {
    // 빈 문자열 값 테스트
    let d = Digits::new("");
    let lines = d.render_lines();
    assert!(lines.iter().all(|l| l.is_empty()));
}

#[test]
fn test_digits_spaces_in_value() {
    // 값에 공백이 있는 경우 테스트: a space is a blank glyph
    let d = Digits::new("12 34");
    let lines = d.render_lines();
    assert_eq!(lines, block_lines("12 34"));
    assert!(lines
        .iter()
        .all(|l| l.chars().skip(8).take(4).all(|c| c == ' ')));
}

#[test]
fn test_digits_separator_affects_rendering() {
    // 구분자가 렌더링에 영향을 미치는지 테스트
    let d1 = Digits::new("10000");
    let lines1 = d1.render_lines();

    let d2 = Digits::new("10000").separator(',');
    let lines2 = d2.render_lines();

    // The comma is a blank glyph between "10" and "000"
    assert_eq!(lines2, block_lines("10,000"));
    assert_eq!(lines2[0].chars().count(), lines1[0].chars().count() + 4);
}

#[test]
fn test_digits_min_width_affects_rendering() {
    // 최소 너비가 렌더링에 영향을 미치는지 테스트
    let d2 = Digits::new("42").min_width(5);
    let lines2 = d2.render_lines();

    // Three zero glyphs in front of 42
    assert_eq!(lines2, block_lines("00042"));
}

#[test]
fn test_digits_all_styles_have_correct_heights() {
    // 모든 스타일이 올바른 높이를 가지는지 테스트
    let block_height = Digits::new("0").style(DigitStyle::Block).height();
    let thin_height = Digits::new("0").style(DigitStyle::Thin).height();
    let ascii_height = Digits::new("0").style(DigitStyle::Ascii).height();
    let braille_height = Digits::new("0").style(DigitStyle::Braille).height();

    assert_eq!(block_height, 5);
    assert_eq!(thin_height, 5);
    assert_eq!(ascii_height, 5);
    assert_eq!(braille_height, 4);
}

#[test]
fn test_digits_all_styles_have_correct_widths() {
    // 모든 스타일이 올바른 숫자 너비를 가지는지 테스트
    let block_width = Digits::new("0").style(DigitStyle::Block).digit_width();
    let thin_width = Digits::new("0").style(DigitStyle::Thin).digit_width();
    let ascii_width = Digits::new("0").style(DigitStyle::Ascii).digit_width();
    let braille_width = Digits::new("0").style(DigitStyle::Braille).digit_width();

    assert_eq!(block_width, 3);
    assert_eq!(thin_width, 3);
    assert_eq!(ascii_width, 3);
    assert_eq!(braille_width, 2);
}

#[test]
fn test_digits_render_all_digits() {
    // 모든 숫자(0-9) 렌더링 테스트: every style draws every digit in its width
    for style in [
        DigitStyle::Block,
        DigitStyle::Thin,
        DigitStyle::Ascii,
        DigitStyle::Braille,
    ] {
        for digit in 0..=9 {
            let d = Digits::new(digit).style(style);
            let lines = d.render_lines();
            assert_eq!(lines.len(), d.height());
            for line in &lines {
                assert_eq!(
                    line.chars().count(),
                    d.digit_width() + 1,
                    "{style:?} {digit}"
                );
                assert!(line.ends_with(' '));
            }
            assert!(
                lines.iter().any(|l| l.trim() != ""),
                "{style:?} {digit} is blank"
            );
        }
    }
}

#[test]
fn test_digits_time_all_components() {
    // 시간의 모든 구성 요소 테스트
    let d = Digits::time(1, 2, 3);
    assert_eq!(d.render_lines(), block_lines("01:02:03"));
    // 콜론이 포함되어야 함: after "01" and after "01:02"
    for col in [8, 18] {
        let colon: String = d
            .render_lines()
            .iter()
            .map(|l| l.chars().nth(col).unwrap())
            .collect();
        assert_eq!(colon, " █ █ ", "column {col}");
    }
}

#[test]
fn test_digits_thin_style_characters() {
    // Thin 스타일 문자 확인 테스트
    let d = Digits::new("0").style(DigitStyle::Thin);
    let lines = d.render_lines();
    // Thin 스타일은 박스 드로잉 문자 사용
    let has_box_char = lines.iter().any(|l| {
        l.contains('┌')
            || l.contains('┐')
            || l.contains('└')
            || l.contains('┘')
            || l.contains('│')
            || l.contains('─')
            || l.contains('┬')
            || l.contains('├')
            || l.contains('┤')
            || l.contains('┴')
    });
    assert!(has_box_char);
}

#[test]
fn test_digits_ascii_style_characters() {
    // ASCII 스타일 문자 확인 테스트
    let d = Digits::new("0").style(DigitStyle::Ascii);
    let lines = d.render_lines();
    // ASCII 스타일은 +, -, | 문자 사용
    let has_ascii_char = lines
        .iter()
        .any(|l| l.contains('+') || l.contains('-') || l.contains('|'));
    assert!(has_ascii_char);
}

#[test]
fn test_digits_block_style_characters() {
    // Block 스타일 문자 확인 테스트
    let d = Digits::new("0").style(DigitStyle::Block);
    let lines = d.render_lines();
    // Block 스타일은 █ 문자 사용
    let has_block_char = lines.iter().any(|l| l.contains('█'));
    assert!(has_block_char);
}

#[test]
fn test_digits_braille_style_characters() {
    // Braille 스타일 문자 확인 테스트
    let d = Digits::new("0").style(DigitStyle::Braille);
    let lines = d.render_lines();
    // Braille 패턴은 유니코드 브라유 문자 사용
    assert_eq!(lines.len(), 4);
    assert!(lines
        .iter()
        .flat_map(|l| l.chars())
        .all(|c| c == ' ' || ('\u{2800}'..='\u{28FF}').contains(&c)));
    assert_eq!(lines, ["⣰⣆ ", "⡇⢸ ", "⡇⢸ ", "⠈⠉ "]);
}

// ─────────────────────────────────────────────────────────────────────────
// Rendering - 렌더링 테스트
// ─────────────────────────────────────────────────────────────────────────

fn render_in(d: &Digits, buffer: &mut Buffer, area: Rect) {
    let mut ctx = RenderContext::new(buffer, area);
    d.render(&mut ctx);
}

fn render(d: &Digits, width: u16, height: u16) -> Buffer {
    let mut buffer = Buffer::new(width, height);
    render_in(d, &mut buffer, Rect::new(0, 0, width, height));
    buffer
}

fn row(buffer: &Buffer, y: u16) -> String {
    (0..buffer.width())
        .map(|x| buffer.get(x, y).unwrap().symbol)
        .collect()
}

/// The buffer rows start with the digit pattern lines.
fn assert_draws_lines(d: &Digits, buffer: &Buffer, x0: usize, y0: u16) {
    for (i, line) in d.render_lines().iter().enumerate() {
        let drawn: String = row(buffer, y0 + i as u16).chars().skip(x0).collect();
        assert!(
            drawn.starts_with(line.trim_end()),
            "row {}: {:?} does not start with {:?}",
            i,
            drawn,
            line
        );
    }
}

#[test]
fn test_digits_render_basic() {
    let d = Digits::new("42");
    let buffer = render(&d, 20, 10);
    assert_draws_lines(&d, &buffer, 0, 0);
    // Nothing below the five pattern rows
    assert_eq!(row(&buffer, 5).trim(), "");
}

#[test]
fn test_digits_render_time_format() {
    let d = Digits::time(12, 30, 45);
    let buffer = render(&d, 40, 10);
    assert_draws_lines(&d, &buffer, 0, 0);
}

#[test]
fn test_digits_render_negative_number() {
    let d = Digits::new(-999);
    let buffer = render(&d, 20, 10);
    assert_draws_lines(&d, &buffer, 0, 0);
}

#[test]
fn test_digits_fg_color() {
    let d = Digits::new(42).fg(Color::RED);
    let buffer = render(&d, 20, 10);
    let cell = buffer.get(0, 0).unwrap();
    assert_ne!(cell.symbol, ' ');
    assert_eq!(cell.fg, Some(Color::RED));
}

#[test]
fn test_digits_bg_color() {
    let d = Digits::new(42).bg(Color::BLUE);
    let buffer = render(&d, 20, 10);
    for y in 0..5 {
        assert_eq!(buffer.get(0, y).unwrap().bg, Some(Color::BLUE));
    }
}

#[test]
fn test_digits_render_with_colors() {
    let d = Digits::new("123").fg(Color::CYAN).bg(Color::BLACK);
    let buffer = render(&d, 20, 10);
    let cell = buffer.get(0, 0).unwrap();
    assert_eq!(cell.fg, Some(Color::CYAN));
    assert_eq!(cell.bg, Some(Color::BLACK));
}

#[test]
fn test_digits_prefix() {
    let d = Digits::new(100).prefix("$");
    let buffer = render(&d, 30, 10);
    // The prefix is shown in a small label below the big digits
    assert_draws_lines(&d, &buffer, 0, 0);
    assert!(row(&buffer, 5).starts_with("$100"));
}

#[test]
fn test_digits_suffix() {
    let d = Digits::new(50).suffix("%");
    let buffer = render(&d, 30, 10);
    assert!(row(&buffer, 5).starts_with("50%"));
}

#[test]
fn test_digits_render_with_prefix_suffix() {
    let d = Digits::new("100").prefix("$").suffix("USD");
    let buffer = render(&d, 30, 10);
    assert!(row(&buffer, 5).starts_with("$100USD"));
}

#[test]
fn test_digits_without_prefix_or_suffix_has_no_label() {
    let d = Digits::new("100");
    let buffer = render(&d, 30, 10);
    assert_eq!(row(&buffer, 5).trim(), "");
}

#[test]
fn test_digits_render_thin_style() {
    let d = Digits::new("9876").style(DigitStyle::Thin).fg(Color::GREEN);
    let buffer = render(&d, 30, 10);
    assert_draws_lines(&d, &buffer, 0, 0);
}

#[test]
fn test_digits_render_braille_style() {
    let d = Digits::new("1234")
        .style(DigitStyle::Braille)
        .fg(Color::YELLOW);
    let buffer = render(&d, 20, 10);
    assert_draws_lines(&d, &buffer, 0, 0);
    // Braille digits are four rows high
    assert_eq!(row(&buffer, 4).trim(), "");
}

#[test]
fn test_digits_render_ascii_style() {
    let d = Digits::new("5678")
        .style(DigitStyle::Ascii)
        .fg(Color::MAGENTA);
    let buffer = render(&d, 30, 10);
    assert_draws_lines(&d, &buffer, 0, 0);
}

#[test]
fn test_digits_render_all_styles_differ() {
    let drawn: Vec<String> = [
        DigitStyle::Block,
        DigitStyle::Thin,
        DigitStyle::Ascii,
        DigitStyle::Braille,
    ]
    .into_iter()
    .map(|style| row(&render(&digits(123).style(style), 30, 10), 0))
    .collect();
    for i in 0..drawn.len() {
        for j in i + 1..drawn.len() {
            assert_ne!(drawn[i], drawn[j]);
        }
    }
}

#[test]
fn test_digits_render_small_buffer() {
    let d = Digits::new("42");
    let buffer = render(&d, 7, 3);
    // Clipped to the area: first three rows
    for (i, line) in d.render_lines().iter().take(3).enumerate() {
        let expected: String = line.chars().take(7).collect();
        assert_eq!(row(&buffer, i as u16), expected);
    }
    // Narrower than the glyphs: the number as text, not its leading glyphs
    // (#1669)
    let buffer = render(&d, 5, 3);
    assert_eq!(row(&buffer, 0), "42   ");
}

#[test]
fn test_digits_render_with_offset() {
    let d = Digits::new("42");
    let mut buffer = Buffer::new(40, 20);
    render_in(&d, &mut buffer, Rect::new(10, 5, 30, 10));
    assert_draws_lines(&d, &buffer, 10, 5);
    // Nothing drawn left of or above the area
    for y in 0..20 {
        assert!(row(&buffer, y).chars().take(10).all(|c| c == ' '));
    }
    assert_eq!(row(&buffer, 4).trim(), "");
}

#[test]
fn test_digits_render_zero_area() {
    let d = Digits::new("42");
    let mut buffer = Buffer::new(20, 10);
    render_in(&d, &mut buffer, Rect::new(0, 0, 0, 10));
    render_in(&d, &mut buffer, Rect::new(0, 0, 20, 0));
    // Nothing is drawn
    for y in 0..10 {
        assert_eq!(row(&buffer, y).trim(), "");
    }
}

#[test]
fn test_digits_min_width_negative() {
    // Zero padding goes after the sign, like "{:05}"
    assert_eq!(Digits::new(-42).min_width(5).format_value(), "-0042");
    assert_eq!(Digits::new(-42).min_width(2).format_value(), "-42");
}
