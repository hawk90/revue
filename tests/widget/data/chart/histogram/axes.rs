//! Histogram axis label tests, both orientations

use super::super::render_rows;
use super::three_bins;

#[test]
fn test_histogram_axis_labels() {
    let rows = render_rows(&three_bins(), 40, 20);
    // Y: the counts 3, 2, 1 and 0, each once, on the top row of a bar of
    // that count (3 of 3 fills the 18 rows, 2 fills 12 and 1 fills 6) and
    // 0 on the bottom row (#1624)
    let heads: Vec<String> = rows.iter().map(|r| r.chars().take(2).collect()).collect();
    for (y, head) in heads.iter().enumerate().take(19) {
        let expected = match y {
            0 => "3 ",
            6 => "2 ",
            12 => "1 ",
            17 => "0 ",
            _ => "  ",
        };
        assert_eq!(head, expected, "row {y}");
    }
    // X: bin range 0..30 on the nice ticks 0..30 by 10 (#1691) over the
    // chart's 37 columns from column 2, 0 on its first and 30 on its last
    // (38), each centered on its tick (#1622, #1623), formatted together
    // (#1659)
    assert_eq!(rows[19], "  0          10          20          30 ");
}

#[test]
fn test_histogram_horizontal_axis_labels() {
    let rows = render_rows(&three_bins().horizontal(), 40, 20);
    // Bin values down the left side, lowest first, on the nice ticks 0..30
    // by 10 (#1691), formatted together and right-aligned (#1659)
    let heads: Vec<(usize, String)> = (0..18)
        .map(|y| (y, rows[y].chars().take(2).collect::<String>()))
        .filter(|(_, h)| h.trim() != "")
        .collect();
    let want: Vec<(usize, String)> = [(0, " 0"), (5, "10"), (11, "20"), (17, "30")]
        .iter()
        .map(|&(y, l)| (y, l.to_string()))
        .collect();
    assert_eq!(heads, want, "{rows:#?}");
    // Counts 0, 1, 2 and 3 along the bottom, each once, on the last
    // column of a bar of that count: the bin labels are two columns wide,
    // so the chart is columns 3..39, which 3 fills, 2 fills 24 of and 1
    // fills 12 of (#1624)
    assert_eq!(rows[19], "   0          1           2           3 ");
}

/// The label column left of the chart is as wide as the widest of its
/// labels, at most a third of the area, with a gap column before the
/// chart (#1614); a wider custom label is opaque, a lone `…` (#1659)
#[test]
fn test_histogram_horizontal_bin_labels_past_a_third_are_a_lone_ellipsis() {
    use super::super::render;
    use revue::style::Color;
    use revue::widget::data::chart::{Axis, AxisFormat};
    // Four ticks, as the histogram's own axes have
    let axis = Axis::new()
        .ticks(4)
        .color(Color::RED)
        .format(AxisFormat::Custom("{}abcdefghij".into()));
    let buffer = render(&three_bins().horizontal().x_axis(axis), 30, 12);
    let rows = super::super::rows(&buffer);
    let head = |y: usize| -> String { rows[y].chars().take(12).collect() };
    // Bin values 0, 10, 20 and 30 (#1691) on rows 0, 3, 6 and 9, wider
    // than the 10 columns of a third of 30; the bars start at 11
    for y in [0, 3, 6, 9] {
        assert_eq!(head(y), "         … █", "row {y}");
    }
    assert_eq!(buffer.get(9, 0).unwrap().fg, Some(Color::RED));
}

/// Counts wider than the label column are never cut to their leading
/// digits: the column is formatted together in a shorter notation (#1659)
#[test]
fn test_histogram_count_labels_past_a_third_are_shortened() {
    use super::super::render;
    use revue::widget::data::chart::{BinConfig, Histogram};
    // 123456 values in one bin: "123456" is 6 columns, past a third of 15,
    // so every count is in thousands, right-aligned in the 5 columns, and
    // the bar starts at 6; each count on the top row of a bar of that
    // count in the 8 rows, 0 on the bottom one. The bin values along the
    // bottom (the nice ticks of 0..10) are thinned to fit, instead of each
    // being cut to `…` (#1633, #1691)
    let hist = Histogram::new(&vec![1.0; 123_456]).bins(BinConfig::Edges(vec![0.0, 10.0]));
    let rows = super::super::rows(&render(&hist, 15, 10));
    let head = |y: usize| -> String { rows[y].chars().take(7).collect() };
    assert_eq!(head(0), " 123k ▀");
    assert_eq!(head(1), "      █");
    assert_eq!(head(2), "  93k █");
    assert_eq!(head(3), "      █");
    assert_eq!(head(4), "  62k █");
    assert_eq!(head(5), "      █");
    assert_eq!(head(6), "  31k █");
    assert_eq!(head(7), "    0 █");
    assert_eq!(rows[9], "      0     10 ");
}

/// The first glyphs of rows `0..rows` of `hist` drawn `width`x`height`,
/// `columns` wide
fn label_heads(
    hist: &revue::widget::data::chart::Histogram,
    width: u16,
    height: u16,
    columns: usize,
) -> Vec<String> {
    render_rows(hist, width, height)
        .iter()
        .map(|r| r.chars().take(columns).collect())
        .collect()
}

/// The counts are labeled at whole counts, each once, on the top row of a
/// bar of that count, 0 on the bottom row: the ticks 7, 5.25, 3.5, 1.75
/// and 0 read 7, 5, 4, 2 and 0 (#1624)
#[test]
fn test_histogram_count_labels_are_whole_counts_each_once() {
    use revue::widget::data::chart::{BinConfig, Histogram};
    // 7 and 1 values in two bins: the chart is rows 0..8, a bar of n
    // counts n * 8 / 7 rows tall
    let hist = Histogram::new(&[1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 15.0])
        .bins(BinConfig::Edges(vec![0.0, 10.0, 20.0]));
    let heads = label_heads(&hist, 30, 10, 2);
    assert_eq!(heads[..8], ["7 ", "  ", "  ", "5 ", "4 ", "  ", "2 ", "0 "]);
    // One value: 0.75 and 0.5 read 1 again and 0.25 reads 0, so only 1
    // and 0
    let hist = Histogram::new(&[1.0]).bins(BinConfig::Edges(vec![0.0, 10.0]));
    let heads = label_heads(&hist, 20, 10, 2);
    assert_eq!(heads[..8], ["1 ", "  ", "  ", "  ", "  ", "  ", "  ", "0 "]);
}

/// A count whose bar top shares a row with the label above it is not
/// labeled, except 0, which takes the bottom row; the labels are the same
/// at an offset
#[test]
fn test_histogram_count_labels_one_per_row() {
    use super::super::assert_same_when_offset;
    // Three rows: 3 fills them all, 2 fills two and 1 one, the bottom row
    // where 0 goes
    let heads = label_heads(&three_bins(), 40, 5, 2);
    assert_eq!(heads[..3], ["3 ", "2 ", "0 "]);
    // 30 in one bin: 23 fills two rows, and 15 and 8 the bottom one,
    // which 0 takes from them whole, not drawn over them
    use revue::widget::data::chart::{BinConfig, Histogram};
    let hist = Histogram::new(&[1.0; 30]).bins(BinConfig::Edges(vec![0.0, 10.0]));
    let heads = label_heads(&hist, 40, 5, 3);
    assert_eq!(heads[..3], ["30 ", "23 ", " 0 "]);
    assert_same_when_offset(three_bins(), 40, 5);
    assert_same_when_offset(three_bins(), 40, 10);
}

/// The bin value labels are centered on their ticks, the last on the
/// chart's last column, so neighbors never overwrite each other (#1623);
/// labels too wide for the columns between their ticks are thinned, both
/// ends kept, never cut (#1659)
#[test]
fn test_histogram_x_labels_are_thinned_to_fit() {
    use revue::widget::data::chart::{Axis, AxisFormat, BinConfig, Histogram};
    // The chart is columns 2..18: the nice ticks 0..10 by 2 (#1691) are
    // 3 or 4 columns apart, room for every label
    let hist = Histogram::new(&[1.0]).bins(BinConfig::Edges(vec![0.0, 10.0]));
    let rows = render_rows(&hist, 20, 10);
    assert_eq!(rows[9], "  0  2  4  6  8  10 ");
    // "0가나" and "10가나" are 5 and 6 columns: too wide for the step 2,
    // which grows through its multiples to 10 (5 is not one, so the
    // labels stay on the step-2 grid lines, #1691): both ends
    let wide = hist.x_axis(
        Axis::new()
            .ticks(4)
            .format(AxisFormat::Custom("{}가나".into())),
    );
    let rows = render_rows(&wide, 20, 10);
    // (`rows` shows the right half of a wide glyph as '\0')
    assert_eq!(rows[9], "0가\0나\0         10가\0나\0");
}

/// An explicit count axis format is used for the count labels, and the
/// ticks are taken at the values it shows (#990)
#[test]
fn test_histogram_explicit_count_format_is_honored() {
    use revue::widget::data::chart::{Axis, AxisFormat};
    let fixed = three_bins().y_axis(Axis::new().ticks(3).format(AxisFormat::Fixed(1)));
    let rows = render_rows(&fixed, 40, 20);
    // 3.0, 2.0, 1.0 and 0.0 on the top rows of bars of those counts
    let heads: Vec<(usize, String)> = rows[..19]
        .iter()
        .enumerate()
        .map(|(y, r)| (y, r.chars().take(4).collect::<String>()))
        .filter(|(_, h)| h.trim() != "")
        .collect();
    let want: Vec<(usize, String)> = [(0, "3.0 "), (6, "2.0 "), (12, "1.0 "), (17, "0.0 ")]
        .iter()
        .map(|&(y, l)| (y, l.to_string()))
        .collect();
    assert_eq!(heads, want, "{rows:#?}");
    // Auto keeps the whole counts
    let auto = render_rows(&three_bins().y_axis(Axis::new().ticks(3)), 40, 20);
    assert!(auto[0].starts_with("3 "), "{auto:#?}");
    // A custom format is used as it is, for a density axis too
    let custom = three_bins().density(true).y_axis(
        Axis::new()
            .ticks(1)
            .format(AxisFormat::Custom("<{}>".into())),
    );
    let rows = render_rows(&custom, 40, 20);
    assert!(rows[0].starts_with("<0.05> "), "{rows:#?}");
    assert!(rows[17].starts_with("   <0> "), "{rows:#?}");
}

/// A horizontal histogram's count axis keeps both ends: on a collision an
/// inner label is left out, never the maximum (#1661)
#[test]
fn test_histogram_horizontal_counts_keep_the_maximum() {
    use revue::widget::data::chart::histogram;
    let data: Vec<f64> = (0..30000).map(|i| ((i * 37) % 101) as f64).collect();
    let rows = render_rows(&histogram(&data).horizontal(), 20, 12);
    assert_eq!(rows[11], "    0   1040   2080 ");
    let rows = render_rows(&histogram(&data).horizontal(), 24, 12);
    assert_eq!(rows[11], "    0     1040     2080 ");
}
