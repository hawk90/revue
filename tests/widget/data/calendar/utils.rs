//! Calendar utility function tests: days_in_month, is_leap_year, first_day_of_month

use revue::widget::data::calendar::{days_in_month, first_day_of_month, is_leap_year};

#[test]
fn test_days_in_month_invalid() {
    assert_eq!(days_in_month(2024, 13), 0);
}

#[test]
fn test_days_in_month_century_leap_year() {
    // 2000 is divisible by 400, so it's a leap year
    assert_eq!(days_in_month(2000, 2), 29);
}

#[test]
fn test_days_in_month_century_non_leap() {
    // 1900 is divisible by 100 but not 400
    assert_eq!(days_in_month(1900, 2), 28);
}

#[test]
fn test_is_leap_year_common() {
    assert!(!is_leap_year(2023));
}

#[test]
fn test_is_leap_year_divisible_by_4() {
    assert!(is_leap_year(2024));
}

#[test]
fn test_is_leap_year_century() {
    assert!(!is_leap_year(1900));
}

#[test]
fn test_is_leap_year_century_divisible_by_400() {
    assert!(is_leap_year(2000));
}

#[test]
fn test_is_leap_year_zero_and_negative() {
    // Proleptic Gregorian rules: year 0 is divisible by 400
    assert!(is_leap_year(0));
    assert!(is_leap_year(-4));
    assert!(!is_leap_year(-100));
    assert!(is_leap_year(-400));
}

#[test]
fn test_first_day_of_month_january_2024() {
    // Monday
    let day = first_day_of_month(2024, 1);
    assert_eq!(day, 1);
}

#[test]
fn test_first_day_of_month_february_2024() {
    // Thursday
    let day = first_day_of_month(2024, 2);
    assert_eq!(day, 4);
}

#[test]
fn test_first_day_of_month_march_2024() {
    // Friday
    let day = first_day_of_month(2024, 3);
    assert_eq!(day, 5);
}

#[test]
fn test_first_day_of_month_january_2023() {
    // Sunday
    let day = first_day_of_month(2023, 1);
    assert_eq!(day, 0);
}

#[test]
fn test_first_day_of_month_february_2023() {
    // Wednesday
    let day = first_day_of_month(2023, 2);
    assert_eq!(day, 3);
}

#[test]
fn test_first_day_of_month_range() {
    for year in 1900..=2100 {
        for month in 1..=12 {
            let day = first_day_of_month(year, month);
            assert!(day < 7);
        }
    }
}

#[test]
fn test_first_day_of_month_march_leap_year() {
    // Wednesday, after a leap day
    let day = first_day_of_month(2000, 3);
    assert_eq!(day, 3);
}

#[test]
fn test_days_in_month_all_months() {
    assert_eq!(days_in_month(2025, 1), 31);
    assert_eq!(days_in_month(2025, 2), 28); // February (non-leap)
    assert_eq!(days_in_month(2024, 2), 29); // February (leap)
    assert_eq!(days_in_month(2025, 3), 31);
    assert_eq!(days_in_month(2025, 4), 30);
    assert_eq!(days_in_month(2025, 5), 31);
    assert_eq!(days_in_month(2025, 6), 30);
    assert_eq!(days_in_month(2025, 7), 31);
    assert_eq!(days_in_month(2025, 8), 31);
    assert_eq!(days_in_month(2025, 9), 30);
    assert_eq!(days_in_month(2025, 10), 31);
    assert_eq!(days_in_month(2025, 11), 30);
    assert_eq!(days_in_month(2025, 12), 31);
}
