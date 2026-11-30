//! Histogram value scale tests: counts, densities and cumulative frequencies

use super::super::{render, rows};
use super::{bar_top, three_bins};

#[test]
fn test_histogram_density() {
    // Same shape as counts, scaled to densities; labels get two decimals
    let buffer = render(&three_bins().density(true), 40, 20);
    assert_eq!(bar_top(&buffer, 6), Some(0));
    assert_eq!(bar_top(&buffer, 17), Some(12));
    assert_eq!(bar_top(&buffer, 28), Some(6));
    assert!(rows(&buffer)[0].starts_with("0.05 "));
}

#[test]
fn test_histogram_cumulative() {
    // Cumulative frequency 0.5, 0.67, 1.0 of 18 rows: heights 9, 12, 18
    let buffer = render(&three_bins().cumulative(true), 40, 20);
    assert_eq!(bar_top(&buffer, 6), Some(9));
    assert_eq!(bar_top(&buffer, 17), Some(6));
    assert_eq!(bar_top(&buffer, 28), Some(0));
    assert!(rows(&buffer)[0].starts_with("1.00 "));
}

/// A density maximum under 0.01 is labeled with two significant digits,
/// not as `0.00`, and so are the ticks under it (#1630)
#[test]
fn test_histogram_tiny_density_keeps_its_labels() {
    use revue::widget::data::chart::{BinConfig, Histogram};
    // Two values over one bin 1000 wide: density 0.001
    let hist = Histogram::new(&[0.0, 1000.0])
        .bins(BinConfig::Edges(vec![0.0, 1000.0]))
        .density(true);
    let lines = rows(&render(&hist, 30, 10));
    let heads: Vec<String> = lines[..8]
        .iter()
        .map(|r| r.chars().take(7).collect())
        .collect();
    assert_eq!(
        heads,
        ["0.0010 ", "       ", "0.0008 ", "       ", "0.0005 ", "       ", "0.0003 ", "     0 "]
    );
    // Counts and densities of 0.01 or more keep their decimals
    let buffer = render(&three_bins().density(true), 40, 20);
    assert!(rows(&buffer)[0].starts_with("0.05 "));
}
