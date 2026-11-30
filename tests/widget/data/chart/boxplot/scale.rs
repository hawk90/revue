//! BoxPlot value scale tests: axis bound overrides

use super::super::{render, rows};
use super::even_stats;
use revue::widget::data::chart::{Axis, BoxPlot};

#[test]
fn test_boxplot_value_axis_bounds_override() {
    let bp = BoxPlot::new()
        .group_stats("Data", even_stats())
        .value_axis(Axis::new().bounds(0.0, 1000.0));
    let rows = rows(&render(&bp, 40, 20));
    // Fixed ends are not padded (#990): 0..1000, five intervals from the
    // top row to the plot's last row (17)
    assert!(rows[0].starts_with("1000 "), "{rows:#?}");
    assert!(rows[17].starts_with("   0 "), "{rows:#?}");
    // The box (25..75) sits low on that scale, the median on row 16
    assert!(rows[16].contains('├'), "{rows:#?}");
}

/// Groups without a finite value give the default range 0..1, padded, so
/// no label reads `NaN` (#990)
#[test]
fn test_boxplot_without_finite_values_labels_a_default_range() {
    let empty = BoxPlot::new().group("x", &[f64::NAN]);
    let rows = rows(&render(&empty, 40, 12));
    assert!(!rows.concat().contains("NaN"), "{rows:#?}");
    let labels: Vec<(usize, String)> = rows[..10]
        .iter()
        .enumerate()
        .filter_map(|(y, r)| r.split_whitespace().next().map(|w| (y, w.to_string())))
        .collect();
    // The nice ticks inside the padded -0.05..1.05 (#1691)
    let want: Vec<(usize, String)> = [
        (0, "1.0"),
        (2, "0.8"),
        (3, "0.6"),
        (5, "0.4"),
        (6, "0.2"),
        (8, "0.0"),
    ]
    .iter()
    .map(|&(y, l)| (y, l.to_string()))
    .collect();
    assert_eq!(labels, want, "{rows:#?}");
}

/// A value past a fixed bound goes on that end of the plot instead of
/// underflowing the row (#990)
#[test]
fn test_boxplot_values_past_fixed_bounds_go_on_the_edge() {
    let bp = BoxPlot::new()
        .group_stats("Data", even_stats())
        .value_axis(Axis::new().bounds(40.0, 60.0).ticks(4));
    let rows = rows(&render(&bp, 40, 20));
    // Q3 (75) and the upper whisker on the top row, Q1 (25) and the lower
    // one on the plot's last row (17), the median in the middle
    assert!(rows[0].contains('┌'), "{rows:#?}");
    assert!(rows[17].contains('└'), "{rows:#?}");
    assert!(rows[8].contains('├'), "{rows:#?}");
    let horizontal = rows_of(bp.horizontal());
    assert!(horizontal[9].contains('│'), "{horizontal:#?}");
}

fn rows_of(bp: BoxPlot) -> Vec<String> {
    rows(&render(&bp, 40, 20))
}

/// The value axis's `ticks` is read: about two intervals label the nice
/// values 0, 50 and 100 (#1691), on the rows of the boxes (#990)
#[test]
fn test_boxplot_reads_value_axis_ticks() {
    let bp = BoxPlot::new()
        .group_stats("Data", even_stats())
        .value_axis(Axis::new().ticks(2));
    let rows = rows(&render(&bp, 40, 20));
    let labeled: Vec<(usize, String)> = rows[..19]
        .iter()
        .enumerate()
        .filter_map(|(y, r)| {
            let head: String = r.chars().take(5).collect();
            (!head.trim().is_empty()).then(|| (y, head.trim().to_string()))
        })
        .collect();
    let want: Vec<(usize, String)> = [(0, "100"), (8, "50"), (16, "0")]
        .iter()
        .map(|&(y, l)| (y, l.to_string()))
        .collect();
    assert_eq!(labeled, want, "{rows:#?}");
    // The median (50) on the row of its label
    assert!(rows[8].contains('├'), "{rows:#?}");
}
