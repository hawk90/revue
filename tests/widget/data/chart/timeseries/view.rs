//! TimeSeries layout tests: title, legend, unit label, background, height and small areas

use super::super::{render, render_at, render_rows, rows};
use super::{fixed_range, two_points};
use revue::layout::Rect;
use revue::render::Buffer;
use revue::style::Color;
use revue::widget::data::chart::timeseries::{
    TimeLineStyle, TimeMarker, TimeSeries, TimeSeriesData,
};
use revue::widget::traits::{RenderContext, View};

#[test]
fn test_time_series_new() {
    // No series: no legend and no points, but the grid and the value
    // labels of the default range 0..100, padded by 5%
    let chart = TimeSeries::new();
    let rows = render_rows(&chart, 60, 20);
    assert_eq!(rows[0].split_whitespace().next(), Some("100"), "{rows:#?}");
    assert!(rows[0].contains('┄'));
    assert!(!rows.iter().any(|r| r.contains('●')));
}

#[test]
fn test_time_series_default() {
    assert_eq!(
        render_rows(&TimeSeries::default().time_range(fixed_range()), 60, 20),
        render_rows(&TimeSeries::new().time_range(fixed_range()), 60, 20)
    );
}

#[test]
fn test_time_series_title() {
    let chart = TimeSeries::new().title("CPU Usage");
    let rows = render_rows(&chart, 40, 20);
    // Centered: (40 - 9) / 2
    assert_eq!(rows[0].find("CPU Usage"), Some(15), "{:?}", rows[0]);
}

#[test]
fn test_time_series_show_legend() {
    let rows = render_rows(&TimeSeries::new().series(two_points()), 40, 12);
    assert_eq!(rows[0].trim(), "─ Data");

    let chart = TimeSeries::new().series(two_points()).show_legend(false);
    let rows = render_rows(&chart, 40, 12);
    assert!(!rows.iter().any(|r| r.contains("Data")), "{rows:#?}");
}

/// A name near 65535 columns does not overflow the legend's column: the
/// legend stops at the area's edge and later series are left out (#1571)
#[test]
fn test_time_series_legend_name_near_u16_max() {
    let long = TimeSeriesData::new("x".repeat(65_540));
    let chart = TimeSeries::new()
        .time_range(fixed_range())
        .series(long)
        .series(TimeSeriesData::new("B").line_style(TimeLineStyle::Dashed));
    let rows = render_rows(&chart, 40, 12);
    // A name is cut with `…` at the area's edge (#1692)
    assert_eq!(rows[0], format!("  ─ {}…", "x".repeat(35)));

    // Two short entries, the second cut with `…` at the last column
    let chart = TimeSeries::new()
        .time_range(fixed_range())
        .series(TimeSeriesData::new("Alpha"))
        .series(TimeSeriesData::new("Beta").line_style(TimeLineStyle::Dashed));
    let rows = render_rows(&chart, 16, 12);
    assert_eq!(rows[0], "  ─ Alpha   ╌ B…");
}

#[test]
fn test_time_series_bg() {
    let chart = TimeSeries::new().series(two_points()).bg(Color::BLACK);
    let buffer = render(&chart, 40, 12);
    // The background covers the whole chart, under the text too
    for y in [0, 11] {
        for x in [0, 20, 39] {
            assert_eq!(
                buffer.get(x, y).unwrap().bg,
                Some(Color::BLACK),
                "({x}, {y})"
            );
        }
    }
}

#[test]
fn test_time_series_height() {
    let chart = TimeSeries::new().series(two_points()).height(8);
    let rows = render_rows(&chart, 40, 12);
    // The time labels end the 8 rows; nothing below
    assert!(rows[7].contains(':'), "{rows:#?}");
    assert!(rows[8..].iter().all(|r| r.trim().is_empty()), "{rows:#?}");
}

#[test]
fn test_time_series_render_small_area() {
    let chart = TimeSeries::new().series(TimeSeriesData::new("Data").point(1000, 50.0));
    assert!(render_rows(&chart, 5, 3)
        .iter()
        .all(|r| r.trim().is_empty()));
    // The smallest area that draws: 10 columns, 5 rows
    assert!(render_rows(&chart, 9, 5)
        .iter()
        .all(|r| r.trim().is_empty()));
    assert!(render_rows(&chart, 10, 4)
        .iter()
        .all(|r| r.trim().is_empty()));
    assert!(render_rows(&chart, 40, 12).iter().any(|r| r.contains('●')));
}

#[test]
fn y_label_is_drawn_above_the_value_axis() {
    let chart = TimeSeries::new()
        .series(TimeSeriesData::new("Mem").point(0, 1.0).point(10, 4.0))
        .show_legend(false)
        .y_label("GB");
    let mut buffer = Buffer::new(40, 12);
    let area = Rect::new(0, 0, 40, 12);
    let mut ctx = RenderContext::new(&mut buffer, area);
    chart.render(&mut ctx);

    let top: String = (0..40)
        .map(|x| buffer.get(x, 0).map(|c| c.symbol).unwrap_or(' '))
        .collect();
    assert!(top.starts_with("GB"), "y label not drawn: {top:?}");
}

/// A unit label wider than the area is cut with `…`, a wide glyph on a
/// cell boundary, in the chart's text style, at an offset (#1692)
#[test]
fn the_unit_label_is_cut_with_an_ellipsis() {
    let chart = TimeSeries::new()
        .time_range(fixed_range())
        .show_legend(false)
        .y_label("단위단위단위")
        .bg(Color::BLUE);
    let buffer = render_at(&chart, Rect::new(3, 2, 10, 8));
    let cell = |x: u16| buffer.get(x, 2).unwrap();
    let symbols: Vec<char> = (3..13).map(|x| cell(x).symbol).collect();
    assert_eq!(
        symbols,
        ['단', '\0', '위', '\0', '단', '\0', '위', '\0', '…', ' ']
    );
    for x in 3..12 {
        assert_eq!(cell(x).bg, Some(Color::BLUE), "{x}");
        assert_eq!(cell(x).fg, Some(Color::WHITE), "{x}");
    }
    assert_eq!(cell(13).symbol, ' ');
}

#[test]
fn test_time_series_zero_area_draws_nothing() {
    let chart = TimeSeries::new().title("T").series(two_points());
    super::super::assert_zero_areas_draw_nothing(&chart);
}

#[test]
fn test_time_series_draws_the_same_when_offset() {
    let chart = TimeSeries::new()
        .title("T")
        .y_label("%")
        .series(two_points().filled())
        .series(
            TimeSeriesData::new("Step")
                .point(1200, 60.0)
                .point(1800, 55.0)
                .line_style(TimeLineStyle::Step),
        )
        .marker(TimeMarker::new(1500, "Event"))
        .bg(Color::BLACK);
    super::super::assert_same_when_offset(chart, 40, 16);
}

/// A title of 65536 columns is not measured as 0 and centered at the
/// middle: it fills the first row from the left edge, inside an area at an
/// offset (#1596)
#[test]
fn test_time_series_title_wider_than_u16_fills_the_first_row() {
    let chart = TimeSeries::new()
        .time_range(fixed_range())
        .title("x".repeat(65_536))
        .bg(Color::BLUE);
    let buffer = render_at(&chart, Rect::new(3, 2, 30, 12));
    let rows = rows(&buffer);
    // Cut with `…` to the 30 columns (#1681)
    assert_eq!(rows[2], format!("   {}…  ", "x".repeat(29)));
    for x in 3..33 {
        assert_eq!(buffer.get(x, 2).unwrap().bg, Some(Color::BLUE), "{x}");
    }
    assert!(rows[..2].iter().all(|r| r.trim().is_empty()), "{rows:#?}");
}

/// Every cell keeps the widget background: the grid, the lines, the points
/// and the markers too, at an offset as well (#1673)
#[test]
fn the_background_reaches_every_cell() {
    let chart = TimeSeries::new()
        .title("T")
        .y_label("%")
        .series(TimeSeriesData::new("a").points(vec![(0, 0.0), (100, 10.0), (200, 5.0)]))
        .series(
            TimeSeriesData::new("b")
                .points(vec![(0, 5.0), (200, 2.0)])
                .line_style(TimeLineStyle::Step),
        )
        .marker(TimeMarker::new(150, "M"))
        .bg(Color::BLACK);
    for area in [Rect::new(0, 0, 40, 12), Rect::new(3, 2, 40, 12)] {
        let buffer = render_at(&chart, area);
        for y in area.y..area.y + area.height {
            for x in area.x..area.x + area.width {
                assert_eq!(
                    buffer.get(x, y).unwrap().bg,
                    Some(Color::BLACK),
                    "({x}, {y}) {:?}",
                    rows(&buffer)[usize::from(y)]
                );
            }
        }
    }
}

/// The legend steps by display width: a wide name takes two columns a
/// glyph and the next entry starts after it (#1527)
#[test]
fn test_time_series_legend_wide_names() {
    let chart = |name: &str| {
        TimeSeries::new()
            .time_range(fixed_range())
            .series(TimeSeriesData::new(name))
            .series(TimeSeriesData::new("B").line_style(TimeLineStyle::Dashed))
    };
    let buffer = render(&chart("갃갌"), 20, 12);
    let at = |x: u16| buffer.get(x, 0).unwrap();
    assert_eq!(at(4).symbol, '갃');
    assert!(at(5).is_continuation());
    assert_eq!(at(6).symbol, '갌');
    assert!(at(7).is_continuation());
    // The same layout as a narrow name of the same width
    let narrow = rows(&render(&chart("QXZJ"), 20, 12))[0].clone();
    assert_eq!(narrow, "  ─ QXZJ   ╌ B      ");
    let wide: String = (0..20)
        .filter(|&x| !at(x).is_continuation())
        .map(|x| at(x).symbol)
        .collect();
    assert_eq!(wide, "  ─ 갃갌   ╌ B      ");
    assert_eq!(at(11).symbol, '╌');
    assert_eq!(at(13).symbol, 'B');
    // A wide glyph that would reach past the last column is cut with `…`
    // on a cell boundary (#1692)
    let buffer = render(&chart("abcdefghijklmno갃"), 20, 12);
    assert_eq!(rows(&buffer)[0], "  ─ abcdefghijklmno…");
}

/// `grid_style` draws the value grid lines in the `ChartGrid` glyphs,
/// cell by cell, where the unset chart draws `┄`; the bottom baseline
/// stays solid and every other cell is kept; `show_grid` still decides;
/// at an offset and in a narrow area (#1720)
#[test]
fn test_time_series_grid_style_draws_each_style() {
    use super::super::{assert_grid_restyled, GRID_COLOR};
    use revue::widget::data::chart::GridStyle;
    let chart = || {
        TimeSeries::new()
            .series(two_points())
            .time_range(fixed_range())
            .grid_color(GRID_COLOR)
    };
    for area in [Rect::new(3, 2, 60, 20), Rect::new(0, 0, 20, 8)] {
        let base = render_at(&chart(), area);
        let (across, _) = assert_grid_restyled(
            &base,
            |style| chart().grid_style(style),
            area,
            (GRID_COLOR, '┄', '│'),
        );
        assert!(across > 0, "{area:?}");
    }
    let off = chart().show_grid(false);
    assert_eq!(
        render_rows(&off.clone().grid_style(GridStyle::Dotted), 60, 20),
        render_rows(&off, 60, 20)
    );
}

/// Unset, the TimeSeries grid is the dashed `┄` it always drew, over a
/// solid baseline (#1720)
#[test]
fn test_time_series_grid_style_unset_is_unchanged() {
    let chart = TimeSeries::new()
        .series(two_points())
        .time_range(fixed_range());
    assert_eq!(
        render_rows(&chart, 20, 8),
        [
            "  ─ Data            ",
            "70 ┄┄┄┄┄┄┄┄●┄┄┄┄┄┄┄ ",
            "          ─         ",
            "60 ┄┄┄┄┄──┄┄┄┄┄┄┄┄┄ ",
            "50 ┄┄┄┄●┄┄┄┄┄┄┄┄┄┄┄ ",
            "   ──────────────── ",
            "                    ",
            " 00:00         01:00",
        ]
    );
}
