//! CandleChart price axis tests: labels, precision, hiding the axis

use super::super::render_rows;
use super::{first_word, glyph_columns, plot_rows, sample_data, CANDLE_GLYPHS};
use revue::style::Color;
use revue::widget::theme::{DISABLED_FG, LIGHT_GRAY};
use revue::widget::{Candle, CandleChart};

#[test]
fn test_chart_new_default() {
    let data = sample_data();
    let chart = CandleChart::new(data);

    // 15 chart rows over the price range padded by 5% (98..118 → 97..119);
    // the axis labels the nice prices of about four intervals, 100 to 115
    // by 5 (#1691, #1709), each on its row
    let rows = render_rows(&chart, 80, 20);
    let labeled: Vec<(usize, &str)> = (0..15)
        .filter(|&y| rows[y].starts_with(|c: char| c.is_ascii_digit()))
        .map(|y| (y, first_word(&rows[y])))
        .collect();
    assert_eq!(
        labeled,
        [(2, "115.00"), (5, "110.00"), (8, "105.00"), (12, "100.00")],
        "{rows:#?}"
    );
    assert!(rows[15..].iter().all(|r| r.trim().is_empty()), "{rows:#?}");

    // One column per candle
    assert_eq!(glyph_columns(&plot_rows(chart, 80, 20)), 5);
}

#[test]
fn test_chart_show_axis_builder() {
    let chart = CandleChart::new(sample_data()).show_axis(false);
    let rows = render_rows(&chart, 80, 20);
    assert!(
        rows.iter()
            .all(|r| !r.contains(|c: char| c.is_ascii_digit())),
        "{rows:#?}"
    );
    // The first candle starts at the left edge
    assert!(
        rows.iter().any(|r| r.starts_with(CANDLE_GLYPHS)),
        "{rows:#?}"
    );
}

#[test]
fn test_chart_precision_builder() {
    let chart = CandleChart::new(sample_data()).precision(4);
    let rows = render_rows(&chart, 80, 20);
    assert_eq!(first_word(&rows[5]), "110.0000");
}

#[test]
fn test_high_precision_prices() {
    let data = vec![
        Candle::new(100.12345678, 110.98765432, 95.11111111, 105.22222222),
        Candle::new(105.22222222, 115.33333333, 100.44444444, 110.55555555),
    ];
    let chart = CandleChart::new(data).precision(8).title("T");
    let rows = render_rows(&chart, 80, 20);
    assert!(
        rows[0].starts_with("T  110.55555555  +5.33333333"),
        "{:?}",
        rows[0]
    );
    // The nice price 110 on row 4, with the chart's 8 decimals
    assert_eq!(first_word(&rows[4]), "110.00000000", "{rows:#?}");
}

/// The two candles of #990, padded range 97.5..108.5
fn two_candles() -> Vec<Candle> {
    vec![
        Candle::with_volume(100.0, 105.0, 98.0, 103.0, 1000.0),
        Candle::with_volume(103.0, 108.0, 102.0, 107.0, 1500.0),
    ]
}

/// Label rows shifted the candles (#990): a labeled row was 9 columns of
/// axis, the others 10. Now every row has one label column, as wide as the
/// widest label, and a gap column.
#[test]
fn candle_columns_line_up_on_every_row() {
    let chart = CandleChart::new(two_candles()).height(9);
    let buffer = super::super::render(&chart, 30, 9);
    let rows: Vec<String> = super::super::rows(&buffer)
        .iter()
        .map(|r| r.trim_end().to_string())
        .collect();
    assert_eq!(
        rows,
        [
            "108.00  │",
            "106.00  █",
            "       │█",
            "104.00 │█",
            "102.00 ██",
            "       █",
            "100.00 █",
            " 98.00 │",
            "",
        ]
    );
    // Labels in the axis color, candles in theirs, the gap column blank
    for y in 0..9 {
        assert_eq!(buffer.get(6, y).unwrap().symbol, ' ', "row {y}");
    }
    assert_eq!(buffer.get(0, 6).unwrap().fg, Some(DISABLED_FG));
    assert_eq!(buffer.get(7, 4).unwrap().fg, Some(Color::GREEN));
    assert_eq!(buffer.get(8, 0).unwrap().fg, Some(LIGHT_GRAY));
}

/// A wider label (a price of 100000 or more, more decimals) widens the
/// column on every row alike
#[test]
fn a_wide_price_widens_the_label_column_on_every_row() {
    let data = vec![
        Candle::new(100000.0, 100500.0, 99800.0, 100300.0),
        Candle::new(100300.0, 100800.0, 100200.0, 100700.0),
    ];
    for (chart, column) in [
        (CandleChart::new(data.clone()).height(5), 10),
        (CandleChart::new(data).height(5).precision(4), 12),
    ] {
        let rows = render_rows(&chart, 60, 5);
        let label_end = rows[1].find(' ').unwrap();
        assert_eq!(label_end + 1, column, "{rows:#?}");
        for row in &rows {
            let glyphs: Vec<usize> = row
                .chars()
                .enumerate()
                .filter(|(_, c)| CANDLE_GLYPHS.contains(c))
                .map(|(i, _)| i)
                .collect();
            assert!(
                glyphs.iter().all(|&x| x == column || x == column + 1),
                "{rows:#?}"
            );
        }
    }
}

/// The label column is at most a third of the area: labels that do not fit
/// it are never cut into other numbers (#1659)
#[test]
fn labels_in_a_narrow_area_are_whole_numbers() {
    let chart = CandleChart::new(two_candles()).height(5);
    let rows = render_rows(&chart, 15, 5);
    // A third of 15 columns holds 5 columns of label: `105.00` and
    // `100.00` (the nice prices, #1691) keep their two decimals, so they
    // do not fit and show as `…`
    let labels: Vec<String> = (0..5)
        .map(|row| rows[row].chars().take(6).collect())
        .collect();
    assert_eq!(
        labels,
        ["      ", "    … ", "      ", "    … ", "      "],
        "{rows:#?}"
    );
    // The candles start right of the column and its gap
    let starts = |x: usize| {
        rows.iter()
            .filter(|r| r.chars().nth(x).is_some_and(|c| CANDLE_GLYPHS.contains(&c)))
            .count()
    };
    assert!(rows
        .iter()
        .all(|r| !r.chars().take(6).any(|c| CANDLE_GLYPHS.contains(&c))));
    assert!(starts(6) > 0 && starts(7) > 0, "{rows:#?}");
}

/// A one-row chart divided by `height - 1` and labeled its row `NaN`;
/// its one label is the highest nice price
#[test]
fn a_one_row_chart_labels_its_highest_price() {
    let rows = render_rows(&CandleChart::new(two_candles()).height(1), 30, 2);
    assert_eq!(rows[0].trim_end(), "108.00 ██");
    assert!(rows[1].trim().is_empty());
}

/// The price axis has about four intervals on nice prices, one label per
/// row at most (#1709): on 8, 15 and 30 rows the sample's 97..119 is
/// labeled every 5. Every row of the label column is pinned: the labels
/// right-aligned in 6 columns and a gap, the other rows blank
#[test]
fn the_price_axis_has_about_four_intervals() {
    for (height, want) in [
        (
            8u16,
            &[(1, "115.00"), (2, "110.00"), (4, "105.00"), (6, "100.00")][..],
        ),
        (
            15,
            &[(2, "115.00"), (5, "110.00"), (8, "105.00"), (12, "100.00")][..],
        ),
        (
            30,
            &[
                (5, "115.00"),
                (11, "110.00"),
                (18, "105.00"),
                (25, "100.00"),
            ][..],
        ),
    ] {
        let chart = CandleChart::new(sample_data()).height(height);
        let rows = render_rows(&chart, 30, height + 2);
        for (y, row) in rows.iter().enumerate().take(usize::from(height)) {
            let column: String = row.chars().take(7).collect();
            let label = want.iter().find(|&&(r, _)| r == y).map(|&(_, l)| l);
            let expected = format!("{:>6} ", label.unwrap_or(""));
            assert_eq!(column, expected, "{height} rows, row {y}: {rows:#?}");
        }
    }
}
