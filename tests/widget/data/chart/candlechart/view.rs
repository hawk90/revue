//! CandleChart layout tests: header, crosshair line, placeholder, View and StyledView

use super::super::render_rows;
use super::{glyph_columns, plot_rows, sample_data, sample_data_with_volume};
use revue::layout::Rect;
use revue::render::Buffer;
use revue::style::Color;
use revue::widget::traits::RenderContext;
use revue::widget::{Candle, CandleChart, CandleStyle, StyledView, View};

#[test]
fn test_chart_title_builder() {
    let chart = CandleChart::new(sample_data()).title("AAPL");
    let rows = render_rows(&chart, 80, 20);
    // Last close 116, up 4 from 112
    assert_eq!(rows[0].trim_end(), "AAPL  116.00  +4.00 (+3.57%)");

    let chart = CandleChart::new(sample_data()).title(String::from("GOOGL"));
    assert!(render_rows(&chart, 80, 20)[0].starts_with("GOOGL  116.00"));
}

#[test]
fn test_candlechart_header_shows_title_price_and_change() {
    let chart = CandleChart::new(vec![
        Candle::new(100.0, 105.0, 98.0, 100.0),
        Candle::new(100.0, 112.0, 99.0, 110.0),
    ])
    .title("AAPL");
    let rows = render_rows(&chart, 60, 20);
    assert!(rows[0].starts_with("AAPL"), "{:?}", rows[0]);
    assert!(rows[0].contains("110.00"), "{:?}", rows[0]);
    assert!(rows[0].contains("+10.00 (+10.00%)"), "{:?}", rows[0]);
}

#[test]
fn test_chart_crosshair_builder() {
    let chart = CandleChart::new(sample_data()).crosshair(2);
    let rows = render_rows(&chart, 80, 20);
    // Below the 15 chart rows
    assert_eq!(rows[15].trim_end(), "O:107.00 H:112.00 L:106.00 C:110.00");

    let chart = CandleChart::new(sample_data_with_volume()).crosshair(2);
    let rows = render_rows(&chart, 80, 20);
    assert_eq!(
        rows[15].trim_end(),
        "O:107.00 H:112.00 L:106.00 C:110.00 V:800"
    );
}

#[test]
fn test_invalid_crosshair_index() {
    let chart = CandleChart::new(sample_data()).crosshair(100);
    let rows = render_rows(&chart, 80, 20);
    assert!(!rows.iter().any(|r| r.contains("O:")), "{rows:#?}");
}

#[test]
fn test_candlechart_empty_shows_placeholder() {
    let rows = render_rows(&CandleChart::new(vec![]).title("AAPL"), 40, 5);
    assert!(rows[0].starts_with("AAPL"));
    // The placeholder goes below the header (the stack decides the exact row)
    assert!(
        rows[1..].iter().any(|r| r.starts_with("No data")),
        "{rows:#?}"
    );
    assert!(!rows.iter().any(|r| r.contains('│')));
}

#[test]
fn test_chart_view_meta() {
    let chart = CandleChart::new(sample_data());
    let meta = chart.meta();

    assert!(meta.id.is_none());
    assert!(meta.classes.is_empty());
}

#[test]
fn test_chart_view_id() {
    let chart = CandleChart::new(sample_data()).element_id("my-chart");
    assert_eq!(View::id(&chart), Some("my-chart"));
}

#[test]
fn test_chart_view_classes() {
    let chart = CandleChart::new(sample_data())
        .class("financial")
        .class("candlestick");

    assert!(chart.has_class("financial"));
    assert!(chart.has_class("candlestick"));
    assert!(!chart.has_class("line"));

    let meta = chart.meta();
    assert!(meta.classes.contains("financial"));
    assert!(meta.classes.contains("candlestick"));
}

#[test]
fn test_chart_styled_view_methods() {
    let mut chart = CandleChart::new(sample_data());

    chart.set_id("test-chart");
    assert_eq!(View::id(&chart), Some("test-chart"));

    chart.add_class("price-chart");
    assert!(chart.has_class("price-chart"));

    chart.remove_class("price-chart");
    assert!(!chart.has_class("price-chart"));

    chart.toggle_class("active");
    assert!(chart.has_class("active"));

    chart.toggle_class("active");
    assert!(!chart.has_class("active"));
}

#[test]
fn test_chart_with_inline_styles() {
    let chart = CandleChart::new(sample_data()).class("styled");

    let meta = chart.meta();
    // Verify that the chart was created successfully
    assert!(meta.classes.contains("styled"));
}

#[test]
fn test_large_dimensions() {
    let large_data: Vec<Candle> = (0..100)
        .map(|i| {
            let base = 100.0 + i as f64;
            Candle::new(base, base + 5.0, base - 5.0, base + 2.0)
        })
        .collect();

    let chart = CandleChart::new(large_data).size(80, 40);

    let rows = plot_rows(chart, 100, 50);
    assert_eq!(glyph_columns(&rows), 80);
    assert!(rows[40..].iter().all(|r| r.trim().is_empty()), "{rows:#?}");
}

#[test]
fn test_chart_builder_chain() {
    let chart = CandleChart::new(sample_data())
        .style(CandleStyle::Ohlc)
        .size(50, 20)
        .bullish_color(Color::CYAN)
        .bearish_color(Color::YELLOW)
        .show_volume(true)
        .show_axis(false)
        .show_grid(false)
        .title("BTC/USD")
        .crosshair(3)
        .precision(3)
        .price_range(95.0, 125.0)
        .scroll(1);

    let rows = render_rows(&chart, 80, 40);
    assert!(
        rows[0].starts_with("BTC/USD  116.000  +4.000 (+3.57%)"),
        "{:?}",
        rows[0]
    );
    let plot = &rows[1..21];
    assert_eq!(glyph_columns(plot), 4);
    assert!(plot.iter().any(|r| r.contains('├') && r.contains('┤')));
    assert!(!plot.iter().any(|r| r.contains('█')));
    // No volume in the data, so no volume bars: the crosshair line follows
    assert_eq!(
        rows[21].trim_end(),
        "O:112.000 H:118.000 L:110.000 C:116.000"
    );
}

/// `show_grid(true)` draws a line on each price label's row under the
/// candles, from the plot's first column to the area's edge, and nothing
/// on the other rows (#1695)
#[test]
fn test_chart_show_grid_draws_lines_on_the_label_rows() {
    for (w, h) in [(80u16, 15u16), (30, 15), (40, 6)] {
        let plain = CandleChart::new(sample_data()).height(h);
        let grid = plain.clone().show_grid(true);
        let (plain, grid) = (render_rows(&plain, w, h), render_rows(&grid, w, h));
        assert_ne!(plain, grid, "{w}x{h}");
        // The label rows, and the plot's first column after the label
        // column and its gap
        let label_rows: Vec<usize> = (0..usize::from(h))
            .filter(|&y| {
                plain[y]
                    .trim_start()
                    .starts_with(|c: char| c.is_ascii_digit())
            })
            .collect();
        assert!(!label_rows.is_empty(), "{plain:#?}");
        let label = &plain[label_rows[0]];
        let start = label.len() - label.trim_start().len();
        let plot_x = start + label[start..].find(' ').unwrap() + 1;
        for y in 0..usize::from(h) {
            let (p, g): (Vec<char>, Vec<char>) =
                (plain[y].chars().collect(), grid[y].chars().collect());
            assert_eq!(p[..plot_x], g[..plot_x], "labels unchanged, row {y}");
            for x in plot_x..usize::from(w) {
                if p[x] != ' ' {
                    // A candle is drawn over the line
                    assert_eq!(g[x], p[x], "({x}, {y})");
                } else if label_rows.contains(&y) {
                    let want = if x == plot_x { '├' } else { '─' };
                    assert_eq!(g[x], want, "({x}, {y}) {w}x{h}: {grid:#?}");
                } else {
                    assert_eq!(g[x], ' ', "({x}, {y}) {w}x{h}: {grid:#?}");
                }
            }
        }
    }
}

/// A previous close of 0 has no percent change: the header leaves the
/// percent out instead of `inf%` or `NaN%`, and keeps the change (#1696)
#[test]
fn test_header_leaves_out_the_percent_of_a_zero_close() {
    let header = |prev: f64, close: f64| {
        let chart = CandleChart::new(vec![
            Candle::new(prev, prev, prev, prev),
            Candle::new(1.0, 2.0, -2.0, close),
        ])
        .title("T");
        render_rows(&chart, 40, 10)[0].trim_end().to_string()
    };
    assert_eq!(header(0.0, 1.0), "T  1.00  +1.00");
    assert_eq!(header(0.0, -1.0), "T  -1.00  -1.00");
    assert_eq!(header(0.0, 0.0), "T  0.00  +0.00");
    // A non-finite previous close has no percent either
    assert_eq!(header(f64::INFINITY, 1.0), "T  1.00  -inf");
    // A close that is not 0 keeps it
    assert_eq!(header(2.0, 1.0), "T  1.00  -1.00 (-50.00%)");
}

#[test]
fn test_candlechart_zero_area_draws_nothing() {
    let chart = CandleChart::new(sample_data_with_volume())
        .title("AAPL")
        .show_volume(true)
        .crosshair(1);
    super::super::assert_zero_areas_draw_nothing(&chart);
}

#[test]
fn test_candlechart_draws_the_same_when_offset() {
    let full = || {
        CandleChart::new(sample_data_with_volume())
            .title("AAPL")
            .show_volume(true)
            .crosshair(1)
            .height(8)
    };
    super::super::assert_same_when_offset(full(), 30, 16);
    super::super::assert_same_when_offset(full().style(CandleStyle::Ohlc).show_axis(false), 30, 16);
    super::super::assert_same_when_offset(full().style(CandleStyle::HeikinAshi), 30, 16);
}

/// A crosshair field or a header price that does not fit whole is left
/// out, never cut into another number (#1659)
#[test]
fn fields_that_do_not_fit_whole_are_left_out() {
    let chart = CandleChart::new(sample_data()).crosshair(2).title("AAPL");
    let rows = render_rows(&chart, 20, 20);
    // `AAPL  116.00` is 12 columns; `  +4.00 (+3.57%)` would end past 20
    assert_eq!(rows[0].trim_end(), "AAPL  116.00");
    // `O:107.00 H:112.00` is 17 columns; ` L:106.00` would end past 20
    assert_eq!(rows[16].trim_end(), "O:107.00 H:112.00");
    // The title is text: it is cut at the edge
    let rows = render_rows(
        &CandleChart::new(sample_data()).title("A long title"),
        8,
        20,
    );
    assert_eq!(rows[0], "A long t");
}

/// The candles past the right edge are clipped there
#[test]
fn candles_past_the_last_column_are_clipped() {
    let data: Vec<Candle> = (0..20)
        .map(|i| Candle::new(100.0, 105.0, 98.0, 103.0 + f64::from(i % 2)))
        .collect();
    let area = Rect::new(3, 2, 10, 15);
    let buffer = super::super::render_at(&CandleChart::new(data), area);
    let rows = super::super::rows(&buffer);
    // A third of 10 columns: a 3-column label column (`…`) and a gap, then
    // candles on columns 4..10 of the area
    for (y, row) in rows.iter().enumerate() {
        let glyphs: Vec<usize> = row
            .chars()
            .enumerate()
            .filter(|(_, c)| super::CANDLE_GLYPHS.contains(c))
            .map(|(x, _)| x)
            .collect();
        assert!(
            glyphs.iter().all(|x| (7..13).contains(x)),
            "row {y}: {rows:#?}"
        );
    }
    assert_eq!(glyph_columns(&rows), 6, "{rows:#?}");
    // The prices 104, 102, 100 and 98 do not fit 3 columns (#1709)
    for (y, want) in [
        (2, "    "),
        (4, "  … "),
        (8, "  … "),
        (11, "  … "),
        (15, "  … "),
    ] {
        let column: String = rows[y].chars().skip(3).take(4).collect();
        assert_eq!(column, want, "row {y}: {rows:#?}");
    }
}

/// A candle with a NaN or infinite price is not drawn and does not move
/// the price range
#[test]
fn candles_with_non_finite_prices_are_skipped() {
    let mut data = sample_data();
    data.insert(1, Candle::new(f64::NAN, 120.0, 90.0, 100.0));
    data.insert(3, Candle::new(100.0, f64::INFINITY, 90.0, 100.0));
    let rows = render_rows(&CandleChart::new(data), 80, 20);
    let plain = render_rows(&CandleChart::new(sample_data()), 80, 20);
    // The same labels as without them
    assert_eq!(rows[5].split_whitespace().next(), Some("110.00"));
    assert_eq!(rows[12].split_whitespace().next(), Some("100.00"));
    // Columns 1 and 3 of the candles are empty
    let column = |rows: &[String], x: usize| -> String {
        rows[..15]
            .iter()
            .map(|r| r.chars().nth(x).unwrap_or(' '))
            .collect()
    };
    assert!(column(&rows, 8).trim().is_empty(), "{rows:#?}");
    assert!(column(&rows, 10).trim().is_empty(), "{rows:#?}");
    assert_eq!(column(&rows, 7), column(&plain, 7));
    assert_eq!(column(&rows, 9), column(&plain, 8));
}

/// The header follows the stylesheet's `color`; the change keeps its
/// bullish or bearish color
#[test]
fn the_header_takes_the_stylesheet_color() {
    use revue::style::{Style, VisualStyle};
    let style = Style {
        visual: VisualStyle {
            color: Color::MAGENTA,
            ..VisualStyle::default()
        },
        ..Default::default()
    };
    let chart = CandleChart::new(sample_data()).title("AAPL");
    let mut buffer = Buffer::new(40, 20);
    let mut ctx = RenderContext::with_style(&mut buffer, Rect::new(0, 0, 40, 20), &style);
    chart.render(&mut ctx);
    // "AAPL  116.00  +4.00 (+3.57%)"
    for x in 0..12 {
        let cell = buffer.get(x, 0).unwrap();
        assert_eq!(cell.fg, Some(Color::MAGENTA), "column {x}");
    }
    assert!(buffer
        .get(0, 0)
        .unwrap()
        .modifier
        .contains(revue::render::Modifier::BOLD));
    assert_eq!(buffer.get(14, 0).unwrap().fg, Some(Color::GREEN));

    // Without a stylesheet the header is in the terminal's color
    let buffer = super::super::render(&chart, 40, 20);
    assert_eq!(buffer.get(0, 0).unwrap().fg, None);
}

/// The widget's size: the label column and the candles, the header, the
/// volume rows and the crosshair line
#[test]
fn measure_counts_every_part() {
    let chart = CandleChart::new(sample_data_with_volume())
        .height(8)
        .show_volume(true)
        .crosshair(0);
    // `119.00` + gap + 5 candles = 12; `O:100.00 H:105.00 L:98.00 C:103.00 V:1000` = 41
    assert_eq!(chart.measure(80, 40), Some((41, 8 + 5 + 1)));
    let chart = CandleChart::new(sample_data()).height(8).title("AAPL");
    // `AAPL  116.00  +4.00 (+3.57%)` = 28
    assert_eq!(chart.measure(80, 40), Some((28, 9)));
    assert_eq!(CandleChart::new(vec![]).measure(80, 40), Some((7, 1)));
    assert_eq!(chart.measure(10, 4), Some((10, 4)));
}

/// `grid_style` draws the price grid in the `ChartGrid` glyphs, cell by
/// cell, keeping the `├` tick marks and every other cell; unset is the
/// solid grid; `show_grid` still decides; at an offset and in a narrow
/// area (#1720)
#[test]
fn test_candle_grid_style_draws_each_style() {
    use super::super::{assert_grid_restyled, render_at};
    use revue::widget::data::chart::GridStyle;
    use revue::widget::SEPARATOR_COLOR;
    let chart = || CandleChart::new(sample_data()).show_grid(true);
    for area in [Rect::new(3, 2, 40, 15), Rect::new(0, 0, 12, 8)] {
        let base = render_at(&chart(), area);
        let (across, _) = assert_grid_restyled(
            &base,
            |style| chart().grid_style(style),
            area,
            (SEPARATOR_COLOR, '─', '│'),
        );
        assert!(across > 0, "{area:?}");
        let solid = render_at(&chart().grid_style(GridStyle::Solid), area);
        assert_eq!(rows_of(&solid), rows_of(&base), "{area:?}");
    }
    let off = CandleChart::new(sample_data()).grid_style(GridStyle::Dashed);
    assert_eq!(
        render_rows(&off, 40, 15),
        render_rows(&CandleChart::new(sample_data()), 40, 15)
    );
}

fn rows_of(buffer: &Buffer) -> Vec<String> {
    super::super::rows(buffer)
}
