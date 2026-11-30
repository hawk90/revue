//! HeatMap layout tests: title, labels, legend, line packing, zero and offset areas

use super::super::{
    assert_same_when_offset, assert_zero_areas_draw_nothing, render, render_rows, rows,
};
use super::fg;
use revue::style::Color;
use revue::widget::data::chart::{heatmap, ColorScale, HeatMap};

#[test]
fn test_title() {
    let rows = render_rows(&HeatMap::new(vec![vec![0.5]]).title("Test Title"), 20, 2);
    assert_eq!(rows[0].trim_end(), "Test Title");
    assert_eq!(rows[1].trim_end(), "██");
}

#[test]
fn test_labels() {
    let hm = HeatMap::new(vec![vec![0.5, 0.8], vec![0.2, 0.9]])
        .row_labels(vec!["R1".into(), "R2".into()])
        .col_labels(vec!["C1".into(), "C2".into()]);
    let rows = render_rows(&hm, 30, 3);
    assert!(rows[0].contains("C1") && rows[0].contains("C2"), "{rows:?}");
    assert!(rows[1].starts_with("    R1 "), "{rows:?}");
    assert!(rows[2].starts_with("    R2 "), "{rows:?}");
    assert_eq!(rows[1].matches('█').count(), 4);
}

#[test]
fn test_labels_align_with_cells() {
    let hm = HeatMap::new(vec![vec![0.5, 0.8], vec![0.2, 0.9]])
        .row_labels(vec!["R1".into(), "R2".into()])
        .col_labels(vec!["C1".into(), "C2".into()]);
    let rows = render_rows(&hm, 30, 3);
    assert_eq!(rows[0].trim_end(), "       C1C2");
    assert_eq!(rows[1].trim_end(), "    R1 ████");
    assert_eq!(rows[2].trim_end(), "    R2 ████");
}

#[test]
fn test_col_label_truncation() {
    let hm = HeatMap::new(vec![vec![0.5]])
        .cell_width(3)
        .col_labels(vec!["VeryLongLabel".into()]);
    let rows = render_rows(&hm, 30, 2);
    // Cut with `…` to the cell width (#1692)
    assert_eq!(rows[0], format!("Ve…{}", " ".repeat(27)));
    // A label that fits is whole, a wide glyph cut on a cell boundary
    for (label, want) in [("Abc", "Abc"), ("가나", "가…"), ("A가나", "A…")] {
        let hm = HeatMap::new(vec![vec![0.5]])
            .cell_width(3)
            .col_labels(vec![label.into()]);
        let row = render_rows(&hm, 30, 2)[0].replace('\0', "");
        assert_eq!(row.trim_end(), want, "{label}");
    }
}

#[test]
fn test_row_label_truncation() {
    let hm = HeatMap::new(vec![vec![0.5]]).row_labels(vec!["VeryLongRowLabel".into()]);
    let rows = render_rows(&hm, 30, 1);
    // Cut with `…` to the 6 label columns, then the gap (#1692)
    assert!(rows[0].starts_with("VeryL… █"), "{rows:?}");
    // Six columns fit whole, right-aligned; a wide glyph is cut on a cell
    for (label, want) in [
        ("Sixcol", "Sixcol █"),
        ("R1", "    R1 █"),
        ("가나다라", " 가나… █"),
    ] {
        let hm = HeatMap::new(vec![vec![0.5]]).row_labels(vec![label.into()]);
        let row = render_rows(&hm, 30, 1)[0].replace('\0', "");
        assert!(row.starts_with(want), "{label}: {row:?}");
    }
}

#[test]
fn test_show_legend() {
    let hidden = render_rows(&HeatMap::new(vec![vec![0.0, 1.0]]), 40, 2).join("\n");
    assert!(!hidden.contains("Low"));

    let hm = HeatMap::new(vec![vec![0.0, 1.0]]).show_legend(true);
    // The legend pieces sit side by side at their own widths, so it fits
    // in exactly 4 + 10 + 5 + 9 columns
    let buffer = render(&hm, 28, 2);
    let legend = &rows(&buffer)[1];
    assert_eq!(legend, "Low ██████████ High  (0 - 1)");
    // Ten color swatches from the low to the high end of the scale
    assert_eq!(fg(&buffer, 4, 1), Some(ColorScale::BlueRed.color_at(0.0)));
    assert_eq!(fg(&buffer, 13, 1), Some(ColorScale::BlueRed.color_at(1.0)));
}

/// The legend's range is fitted to the columns the line leaves after the
/// scale, half each, by the number-fit ladder, instead of every digit of a
/// computed bound; with values shown it uses the cells' decimals (#1700)
#[test]
fn test_legend_range_fits_the_line() {
    let thirds = || HeatMap::new(vec![vec![1.0 / 3.0, 2.0 / 3.0]]).show_legend(true);
    let legend = |hm: &HeatMap, w: u16| render_rows(hm, w, 2)[1].trim_end().to_string();
    // 40 columns: 7 for each end
    assert_eq!(
        legend(&thirds(), 40),
        "Low ██████████ High  (0.33333 - 0.66667)"
    );
    // 34 columns: 4 each
    assert_eq!(legend(&thirds(), 34), "Low ██████████ High  (0.33 - 0.67)");
    // 28 columns: 1 each, too narrow for a digit and a point
    assert_eq!(legend(&thirds(), 28), "Low ██████████ High  (… - …)");
    // No room for a column each: no range
    assert_eq!(legend(&thirds(), 27), "Low ██████████ High");
    // With values shown, the cells' decimals
    let shown = thirds().show_values(true).value_decimals(2);
    let rows = render_rows(&shown, 60, 2);
    assert_eq!(rows[1].trim_end(), "Low ██████████ High  (0.33 - 0.67)");
    assert!(
        rows[0].contains("0.33") && rows[0].contains("0.67"),
        "{rows:?}"
    );
    // A width too narrow for those decimals is a lone `…`, never rounded
    assert_eq!(legend(&shown, 32), "Low ██████████ High  (… - …)");
}

/// The legend goes through the same colors as the cells, so custom colors
/// show in it instead of white blocks; a flat map's legend still runs from
/// the low color to the high one (#993)
#[test]
fn test_legend_uses_the_custom_colors() {
    let low = Color::rgb(0, 0, 200);
    let high = Color::rgb(200, 0, 0);
    for hm in [
        heatmap(vec![vec![0.0, 1.0]]),
        heatmap(vec![vec![10.0, 20.0]]),
        heatmap(vec![vec![5.0, 5.0]]),
    ] {
        let hm = hm.custom_colors(low, high).show_legend(true);
        let buffer = render(&hm, 40, 2);
        for i in 0..10u16 {
            let t = f64::from(i) / 9.0;
            let cell = buffer.get(4 + i, 1).unwrap();
            assert_eq!(cell.symbol, '█', "swatch {i}");
            assert_eq!(
                cell.fg,
                Some(Color::rgb((200.0 * t) as u8, 0, (200.0 - 200.0 * t) as u8)),
                "swatch {i}"
            );
        }
        assert_eq!(fg(&buffer, 4, 1), Some(low));
        assert_eq!(fg(&buffer, 13, 1), Some(high));
    }
    // The cells use the same blend
    let hm = heatmap(vec![vec![0.0, 1.0]]).custom_colors(low, high);
    let buffer = render(&hm, 4, 1);
    assert_eq!(fg(&buffer, 0, 0), Some(low));
    assert_eq!(fg(&buffer, 2, 0), Some(high));
}

#[test]
fn test_lines_pack_from_the_top() {
    // A tall area does not spread the title, header and rows apart
    let hm = HeatMap::new(vec![vec![0.5], vec![0.6]])
        .title("T")
        .col_labels(vec!["C".into()]);
    let rows = render_rows(&hm, 10, 10);
    assert_eq!(rows[0].trim_end(), "T");
    assert_eq!(rows[1].trim_end(), "C");
    assert_eq!(rows[2].trim_end(), "██");
    assert_eq!(rows[3].trim_end(), "██");
    assert!(rows[4..].iter().all(|r| r.trim().is_empty()), "{rows:?}");
}

#[test]
fn test_rows_without_a_label_stay_aligned() {
    // Fewer row labels than rows: unlabeled rows keep the label column
    let hm = HeatMap::new(vec![vec![0.5], vec![0.6]])
        .row_labels(vec!["R1".into()])
        .col_labels(vec!["C".into()]);
    let rows = render_rows(&hm, 20, 3);
    assert_eq!(rows[0].trim_end(), "       C");
    assert_eq!(rows[1].trim_end(), "    R1 ██");
    assert_eq!(rows[2].trim_end(), "       ██");
}

#[test]
fn test_heatmap_zero_area_draws_nothing() {
    let hm = heatmap(vec![vec![0.0, 1.0], vec![0.5, 0.2]])
        .title("T")
        .col_labels(vec!["a".into(), "b".into()])
        .show_legend(true);
    assert_zero_areas_draw_nothing(&hm);
}

#[test]
fn test_heatmap_draws_the_same_when_offset() {
    let hm = heatmap(vec![vec![0.0, 1.0], vec![0.5, 0.2]])
        .title("T")
        .row_labels(vec!["r1".into(), "r2".into()])
        .col_labels(vec!["a".into(), "b".into()])
        .highlight(1, 0)
        .show_legend(true);
    assert_same_when_offset(hm.clone(), 40, 8);
    assert_same_when_offset(hm.show_values(true), 40, 8);
}

/// A map taller than the area fills it and stops there; its measure is the
/// area's height (#1676: only those lines are built)
#[test]
fn a_map_taller_than_the_area_fills_it() {
    use revue::widget::View;
    let hm = HeatMap::from_flat(&[0.0, 1.0, 1.0, 0.0], 2, 2)
        .cell_height(30_000)
        .show_legend(true);
    let rows = render_rows(&hm, 10, 5);
    for row in &rows {
        assert_eq!(row, "████      ", "{rows:?}");
    }
    assert_eq!(hm.measure(10, 5).map(|(_, h)| h), Some(5));
    let many = HeatMap::from_flat(&[], 65_535, 1);
    assert_eq!(many.measure(10, 5).map(|(_, h)| h), Some(5));
}

/// The legend's range ends are formatted together, as the values they
/// are, not to one decimal each (#1690), in full when the line has room
/// (60 columns: 17 each, #1700)
#[test]
fn test_legend_range_is_formatted_together() {
    let range = |values: Vec<f64>| {
        let hm = HeatMap::new(vec![values]).show_legend(true);
        let rows = render_rows(&hm, 60, 2);
        rows[1][rows[1].find('(').unwrap()..].trim_end().to_string()
    };
    assert_eq!(range(vec![0.04, 0.06]), "(0.04 - 0.06)");
    assert_eq!(range(vec![0.5, 1_234_567.0]), "(0.5 - 1234567.0)");
    assert_eq!(range(vec![-0.0, 3.0]), "(0 - 3)");
    assert_eq!(range(vec![-2.5, -1.0]), "(-2.5 - -1.0)");
}

/// The measured width covers only the lines that fit the height: a legend
/// the height cuts off does not widen it (#1685)
#[test]
fn a_cut_off_legend_is_not_measured() {
    use revue::widget::View;
    let hm = HeatMap::from_flat(&[0.0, 1.0, 1.0, 0.0], 2, 2)
        .cell_height(30_000)
        .show_legend(true);
    assert_eq!(hm.measure(40, 5), Some((4, 5)));
    // With room for it, the legend's 28 columns count
    let short = HeatMap::from_flat(&[0.0, 1.0, 1.0, 0.0], 2, 2).show_legend(true);
    assert_eq!(short.measure(40, 3), Some((28, 3)));
    assert_eq!(short.measure(40, 2), Some((4, 2)));
    assert_eq!(short.measure(40, 0).map(|(w, _)| w), Some(0));
}
