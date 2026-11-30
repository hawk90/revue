//! The plot model the axis charts share (#990): bounds, scale, ticks,
//! labels and layout, through the charts drawn on it (ScatterChart and
//! Histogram)

use super::super::{assert_same_when_offset, render, render_rows};
use revue::style::Color;
use revue::widget::data::chart::{
    histogram, scatter_chart, Axis, ChartGrid, Histogram, ScatterChart, ScatterSeries,
};
use revue::widget::vstack;

/// A scatter chart with no grid and no legend
fn bare() -> ScatterChart {
    scatter_chart().no_legend().grid(ChartGrid::new())
}

/// The Y labels of `rows`: the first `columns` glyphs of the rows above the
/// X label row, trimmed, with their rows
fn y_labels(rows: &[String], columns: usize) -> Vec<(usize, String)> {
    rows.iter()
        .enumerate()
        .map(|(y, r)| (y, r.chars().take(columns).collect::<String>()))
        .map(|(y, head)| (y, head.trim().to_string()))
        .filter(|(_, head)| !head.is_empty())
        .collect()
}

#[test]
fn every_chart_reads_axis_ticks_the_same_way() {
    // ScatterChart: `ticks(0)` is one interval, on the nice step 10 over
    // -0.5..10.5 (#1691)
    let scatter = scatter_chart()
        .series(ScatterSeries::new("s").points(&[(0.0, 0.0), (10.0, 10.0)]))
        .no_legend()
        .x_axis(Axis::new().ticks(0));
    let rows = render_rows(&scatter, 40, 12);
    assert_eq!(rows[11], "    0                              10   ");

    // Histogram reads the Y axis's ticks: `ticks(2)` labels the maximum,
    // half of it and 0, on the top rows of bars of those counts
    let hist = histogram(&[1.0, 2.0, 2.0, 3.0, 9.0]).y_axis(Axis::new().ticks(2));
    let rows = render_rows(&hist, 40, 12);
    let labels = y_labels(&rows[..11], 2);
    let want: Vec<(usize, String)> = [(0, "3"), (4, "2"), (9, "0")]
        .iter()
        .map(|&(y, l)| (y, l.to_string()))
        .collect();
    assert_eq!(labels, want, "{rows:#?}");

    // The last nice X tick is labeled, on its column
    let scatter = scatter_chart()
        .series(ScatterSeries::new("s").points(&[(0.0, 0.0), (10.0, 10.0)]))
        .no_legend();
    let last = render_rows(&scatter, 40, 12).last().unwrap().clone();
    assert_eq!(last, "    0     2      4     6      8    10   ");
}

/// Without points the range is 0..1, padded, as Chart's is (#1628)
#[test]
fn an_empty_scatter_chart_labels_a_default_range() {
    let chart = ScatterChart::new().no_legend().x_axis(Axis::new().ticks(1));
    let rows = render_rows(&chart, 30, 12);
    assert!(!rows.concat().contains("NaN"), "{rows:#?}");
    assert_eq!(rows[11], "     0                    1   ");
    // The nice ticks inside -0.05..1.05 (#1691)
    let labels = y_labels(&rows[..10], 3);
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
    assert_same_when_offset(chart, 30, 12);
    // Points that are all non-finite are no points
    let nan = bare()
        .x_axis(Axis::new().ticks(1))
        .series(ScatterSeries::new("s").points(&[(f64::NAN, f64::INFINITY)]));
    assert_eq!(render_rows(&nan, 30, 12)[11], rows[11]);
}

/// One point is a zero range, widened by half a unit each way before the
/// padding: the labels differ and the point is in the middle (#990). The
/// labels are on the nice ticks of 4.45..5.55, short and shown in full
/// (#1659, #1691)
#[test]
fn a_zero_range_is_widened() {
    let chart = bare().series(ScatterSeries::new("s").points(&[(5.0, 5.0)]));
    let rows = render_rows(&chart, 30, 12);
    assert_eq!(rows[11], "      4.6 4.8  5.0 5.2 5.4    ");
    let labels: Vec<String> = y_labels(&rows[..10], 4).into_iter().map(|l| l.1).collect();
    assert_eq!(labels, ["5.4", "5.2", "5.0", "4.8", "4.6"]);
    // The plot is columns 5..28 and rows 0..9: 5 on the middle of each
    assert_eq!(rows[4].chars().position(|c| c == '●'), Some(16));
    assert_eq!(rows.iter().filter(|r| r.contains('●')).count(), 1);
}

/// A fixed bound past the data keeps its place and the free end gives way
/// to it, instead of the axis running backwards; the points past it go on
/// the edge
#[test]
fn a_fixed_bound_past_the_data_wins() {
    let chart = |axis: Axis| {
        bare()
            .y_axis(axis.ticks(2))
            .series(ScatterSeries::new("s").points(&[(0.0, 50.0), (1.0, 75.0)]))
    };
    // min 80 over 50..75: 80..81, padded
    let rows = render_rows(&chart(Axis::new().min(80.0)), 30, 12);
    let labels: Vec<(usize, String)> = y_labels(&rows[..10], 6);
    let want: Vec<(usize, String)> = [(0, "81.0"), (4, "80.5"), (9, "80.0")]
        .iter()
        .map(|&(y, l)| (y, l.to_string()))
        .collect();
    assert_eq!(labels, want, "{rows:#?}");
    assert_eq!(rows[9].matches('●').count(), 2, "{rows:#?}");
    // max 40 over 50..75: 39..40, the points on the top row
    let rows = render_rows(&chart(Axis::new().max(40.0)), 30, 12);
    let labels: Vec<String> = y_labels(&rows[..10], 6).into_iter().map(|l| l.1).collect();
    assert_eq!(labels, ["40.0", "39.5", "39.0"], "{rows:#?}");
    assert_eq!(rows[0].matches('●').count(), 2, "{rows:#?}");
    // Two fixed bounds the wrong way round are swapped
    let swapped = render_rows(&chart(Axis::new().bounds(100.0, 0.0)), 30, 12);
    assert_eq!(
        swapped,
        render_rows(&chart(Axis::new().bounds(0.0, 100.0)), 30, 12)
    );
    // A non-finite bound is no bound
    for bound in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert_eq!(
            render_rows(&chart(Axis::new().min(bound).max(bound)), 30, 12),
            render_rows(&chart(Axis::new()), 30, 12),
            "{bound}"
        );
    }
}

/// The X axis title has its own row under the X labels, instead of being
/// drawn over them (#990)
#[test]
fn the_x_title_has_its_own_row() {
    let points = || ScatterSeries::new("s").points(&[(0.0, 0.0), (10.0, 10.0)]);
    let rows = render_rows(
        &bare().x_axis(Axis::new().title("Time")).series(points()),
        40,
        12,
    );
    assert_eq!(rows[9], " ".repeat(40));
    assert_eq!(rows[10], "    0     2      4     6      8    10   ");
    assert_eq!(
        rows[11],
        format!("{}Time{}", " ".repeat(18), " ".repeat(18))
    );
    // The plot ends a row higher: the bottom point on row 7, not 8
    let plain = render_rows(&bare().series(points()), 40, 12);
    assert_eq!(rows[7].find('●'), plain[8].find('●'));
    assert!(rows[7].contains('●') && !rows[8].contains('●'));
}

/// The chart's background is its whole box's: every glyph drawn on it
/// keeps it, inside a stack too (#990)
#[test]
fn the_background_reaches_every_cell() {
    let scatter = scatter_chart()
        .series(ScatterSeries::new("s").points(&[(0.0, 0.0), (1.0, 1.0)]))
        .bg(Color::BLUE)
        .title("T");
    let hist = histogram(&[1.0, 2.0, 2.0, 3.0])
        .bg(Color::BLUE)
        .title("T")
        .show_stats(true);
    for buffer in [
        render(&vstack().child(scatter), 30, 10),
        render(&vstack().child(hist.clone()), 30, 10),
        render(&vstack().child(hist.horizontal()), 30, 10),
    ] {
        for y in 0..10 {
            for x in 0..30 {
                assert_eq!(
                    buffer.get(x, y).unwrap().bg,
                    Some(Color::BLUE),
                    "({x}, {y})"
                );
            }
        }
    }
}

/// A huge tick count draws at most one label per row on either axis of a
/// histogram, and returns
#[test]
fn a_histogram_caps_huge_tick_counts_at_the_cells() {
    let hist = histogram(&[1.0, 2.0, 2.0, 3.0, 9.0])
        .x_axis(Axis::new().ticks(usize::MAX))
        .y_axis(Axis::new().ticks(usize::MAX));
    let rows = render_rows(&hist, 30, 10);
    let labels: Vec<(usize, String)> = y_labels(&rows[..8], 2);
    let want: Vec<(usize, String)> = [(0, "3"), (3, "2"), (6, "1"), (7, "0")]
        .iter()
        .map(|&(y, l)| (y, l.to_string()))
        .collect();
    assert_eq!(labels, want, "{rows:#?}");
    let rows = render_rows(&hist.horizontal(), 30, 10);
    // The bin values (1..9) on the nice step the 8 rows have room for,
    // 2, one per two rows
    let labels: Vec<(usize, String)> = y_labels(&rows[..8], 1);
    let want: Vec<(usize, String)> = [(0, "2"), (2, "4"), (4, "6"), (6, "8")]
        .iter()
        .map(|&(y, l)| (y, l.to_string()))
        .collect();
    assert_eq!(labels, want, "{rows:#?}");
    let _ = Histogram::new(&[]);
}

/// One padding rule for every chart on the frame: 5% of the data's own
/// range, on the ends that are not fixed (#990). A range under 1 is
/// padded by 5% of itself, and a fixed end is not padded.
#[test]
fn padding_is_five_percent_of_the_range_on_free_ends() {
    let chart = |axis: Axis, points: &[(f64, f64)]| {
        bare()
            .x_axis(Axis::new().ticks(1))
            .y_axis(axis.ticks(1))
            .series(ScatterSeries::new("s").points(points))
    };
    // 0.2..0.4: padded by 0.01 each way, to 0.19..0.41; the ticks are
    // on the nice values inside it, 0.2 and 0.4 (#1691)
    let rows = render_rows(&chart(Axis::new(), &[(0.0, 0.2), (1.0, 0.4)]), 30, 12);
    let labels: Vec<(usize, String)> = y_labels(&rows[..10], 4);
    let want: Vec<(usize, String)> = [(0, "0.4"), (8, "0.2")]
        .iter()
        .map(|&(y, l)| (y, l.to_string()))
        .collect();
    assert_eq!(labels, want, "{rows:#?}");
    // The points on the rows 0.2 and 0.4 have on that scale, their
    // labels' rows: 0.4 is 0.01 of 0.22 below the top, row 0 of 0..9,
    // and 0.2 on row 8
    let marked: Vec<usize> = (0..10).filter(|&y| rows[y].contains('●')).collect();
    assert_eq!(marked, [0, 8], "{rows:#?}");
    // min fixed at 0 over 0..10: only the top is padded, by 0.5; the
    // labels are the nice ticks 0 and 10
    let rows = render_rows(
        &chart(Axis::new().min(0.0), &[(0.0, 0.0), (1.0, 10.0)]),
        30,
        12,
    );
    let labels: Vec<String> = y_labels(&rows[..10], 4).into_iter().map(|l| l.1).collect();
    assert_eq!(labels, ["10", "0"], "{rows:#?}");
    assert!(
        rows[9].contains('●'),
        "the point at the fixed end: {rows:#?}"
    );
}

/// Values at -f64::MAX and f64::MAX span more than an f64 holds: the range
/// is measured in halves, so the points spread over the plot and every
/// label is a finite number (#1672)
#[test]
fn data_past_f64_max_keeps_finite_bounds() {
    use revue::widget::data::chart::{chart, Series};
    let pts = [(0.0, -f64::MAX), (1.0, 0.0), (2.0, f64::MAX)];
    let line = chart()
        .no_legend()
        .series(Series::new("s").data(pts.to_vec()).scatter());
    let scatter = bare().series(ScatterSeries::new("s").points(&pts));
    for (name, rows, plot_rows) in [
        ("Chart", render_rows(&line, 40, 12), 0..10),
        ("ScatterChart", render_rows(&scatter, 40, 12), 0..10),
    ] {
        let text = rows.concat();
        assert!(
            !text.contains("NaN") && !text.contains("inf"),
            "{name}: {rows:#?}"
        );
        // One point on each of three rows, one per X third
        let marked: Vec<usize> = plot_rows
            .filter(|&y| rows[y].chars().any(|c| c == '●' || c == '•'))
            .collect();
        assert_eq!(marked.len(), 3, "{name}: {rows:#?}");
        assert!(marked[0] <= 1 && marked[2] >= 8, "{name}: {rows:#?}");
    }
    // One value at f64::MAX: a zero range there is still widened
    let one = bare().series(ScatterSeries::new("s").points(&[(f64::MAX, f64::MAX)]));
    let rows = render_rows(&one, 40, 12);
    assert!(!rows.concat().contains("NaN"), "{rows:#?}");
    assert_eq!(rows.iter().filter(|r| r.contains('●')).count(), 1);
}

/// The Y labels of a scatter chart 40x24 (plot rows 0..21) whose Y axis is
/// fixed to `lo..hi` with `ticks` intervals, each with its row
fn fixed_y_labels(lo: f64, hi: f64, ticks: usize) -> Vec<(usize, String)> {
    let chart = bare()
        .series(ScatterSeries::new("s").points(&[(0.0, lo), (1.0, hi)]))
        .y_axis(Axis::new().bounds(lo, hi).ticks(ticks));
    let rows = render_rows(&chart, 40, 24);
    let columns = rows[..22]
        .iter()
        .filter_map(|r| r.find("  "))
        .max()
        .unwrap_or(0);
    y_labels(&rows[..22], columns)
}

fn pinned(want: &[(usize, &str)]) -> Vec<(usize, String)> {
    want.iter().map(|&(y, l)| (y, l.to_string())).collect()
}

/// The ticks are on nice values, 1, 2 or 5 × 10^k, about `ticks`
/// intervals of them inside the range; a fixed bound is labeled only when
/// it is on a multiple, and each label is on the row of its value (#1691)
#[test]
fn ticks_are_on_nice_values() {
    for (lo, hi, ticks, want) in [
        (
            0.0,
            1.0,
            5,
            &[
                (0, "1.0"),
                (4, "0.8"),
                (8, "0.6"),
                (12, "0.4"),
                (16, "0.2"),
                (21, "0.0"),
            ][..],
        ),
        // 7 / 5 = 1.4 rounds to the step 1
        (
            0.0,
            7.0,
            5,
            &[
                (0, "7"),
                (3, "6"),
                (6, "5"),
                (9, "4"),
                (12, "3"),
                (15, "2"),
                (18, "1"),
                (21, "0"),
            ][..],
        ),
        (
            0.1,
            0.5,
            5,
            &[
                (0, "0.5"),
                (5, "0.4"),
                (10, "0.3"),
                (15, "0.2"),
                (21, "0.1"),
            ][..],
        ),
        // The ends are not multiples of 2: not labeled
        (
            69.0,
            82.0,
            5,
            &[
                (0, "82"),
                (3, "80"),
                (6, "78"),
                (9, "76"),
                (12, "74"),
                (16, "72"),
                (19, "70"),
            ][..],
        ),
        (
            -3.0,
            1e6,
            5,
            &[
                (0, "1000000"),
                (4, "800000"),
                (8, "600000"),
                (12, "400000"),
                (16, "200000"),
                (20, "0"),
            ][..],
        ),
        // One interval: the step 5 over 0..7
        (0.0, 7.0, 1, &[(6, "5"), (21, "0")][..]),
        // Ends that are not multiples of 0.5 keep their places unlabeled
        (
            69.375,
            76.25,
            5,
            &[
                (0, "76"),
                (3, "75"),
                (6, "74"),
                (9, "73"),
                (12, "72"),
                (16, "71"),
                (19, "70"),
            ][..],
        ),
    ] {
        assert_eq!(
            fixed_y_labels(lo, hi, ticks),
            pinned(want),
            "{lo}..{hi} ticks({ticks})"
        );
    }
}
