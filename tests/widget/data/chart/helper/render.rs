//! Chart frame tests: layout, title, border, background and the View impl

use super::super::{count_char, render, render_rows, rows};
use super::{diagonal, plain, sym};
use revue::layout::Rect;
use revue::render::{Buffer, Modifier};
use revue::style::Color;
use revue::widget::data::chart::{line_chart, scatter_chart, ScatterSeries};
use revue::widget::data::chart::{Axis, Chart, LegendPosition, LineStyle, Marker, Series};
use revue::widget::traits::RenderContext;
use revue::widget::{hstack, View};

#[test]
fn test_chart_view_meta() {
    assert_eq!(Chart::new().meta().widget_type, "Chart");
}

#[test]
fn test_chart_title() {
    let rows = render_rows(&plain().title("Test Chart"), 40, 20);
    // Centered: (40 - 10) / 2 = 15
    assert_eq!(rows[0].trim_end(), format!("{}Test Chart", " ".repeat(15)));
    let owned = render_rows(&plain().title(String::from("Test Chart")), 40, 20);
    assert_eq!(rows, owned);
}

#[test]
fn test_chart_title_shifts_plot_down() {
    // With a title the plot is rows 1..18, then a free row and the X
    // labels on row 19
    let buffer = render(&plain().title("T").series(diagonal()), 40, 20);
    assert_eq!(sym(&buffer, 6, 19), '0');
    assert_eq!(sym(&buffer, 6, 16), '╱');
    assert_eq!(sym(&buffer, 38, 1), '╱');
}

#[test]
fn test_chart_too_small_renders_nothing() {
    let chart = Chart::new().series(diagonal());
    for (w, h) in [(9, 20), (40, 4), (10, 4)] {
        let buffer = render(&chart, w, h);
        assert!(rows(&buffer).iter().all(|r| r.trim().is_empty()), "{w}x{h}");
    }
}

/// The background reaches every cell, including the labels, titles and
/// grid lines drawn over it; rendered inside a stack as other widgets are,
/// so the claimed box background fills the cells they leave unset (#990)
#[test]
fn test_chart_bg() {
    let chart = plain()
        .bg(Color::BLUE)
        .title("Title")
        .x_axis(Axis::new().title("x axis").grid(true))
        .y_axis(Axis::new().title("y axis").grid(true))
        .series(diagonal());
    for (w, h) in [(40, 20), (25, 12)] {
        let buffer = render(&revue::widget::vstack().child(chart.clone()), w, h);
        for y in 0..h {
            for x in 0..w {
                let cell = buffer.get(x, y).unwrap();
                assert_eq!(
                    cell.bg,
                    Some(Color::BLUE),
                    "({x}, {y}) {:?} at {w}x{h}",
                    cell.symbol
                );
            }
        }
    }
}

#[test]
fn test_chart_border() {
    let buffer = render(&plain().border(Color::GREEN).series(diagonal()), 40, 20);
    assert_eq!(sym(&buffer, 0, 0), '┌');
    assert_eq!(sym(&buffer, 39, 0), '┐');
    assert_eq!(sym(&buffer, 0, 19), '└');
    assert_eq!(sym(&buffer, 39, 19), '┘');
    assert_eq!(buffer.get(0, 0).unwrap().fg, Some(Color::GREEN));
    // Plot moves in by one cell: x=7..38, y=1..16, labels on row 18
    assert_eq!(sym(&buffer, 7, 18), '0');
    assert!(rows(&buffer)[17].chars().skip(1).take(38).all(|c| c == ' '));
    assert_eq!(sym(&buffer, 7, 15), '╱');
}

#[test]
fn test_chart_full_featured() {
    let chart = Chart::new()
        .title("Full Featured Chart")
        .series(
            Series::new("Temperature")
                .data_y(&[20.0, 22.0, 25.0, 23.0, 21.0])
                .color(Color::RED)
                .marker(Marker::Circle),
        )
        .series(
            Series::new("Humidity")
                .data_y(&[60.0, 65.0, 70.0, 68.0, 62.0])
                .color(Color::BLUE)
                .line_style(LineStyle::Dashed)
                .marker(Marker::Dot),
        )
        .x_axis(Axis::new().bounds(0.0, 6.0))
        .y_axis(Axis::new().bounds(0.0, 100.0))
        .legend(LegendPosition::TopRight)
        .bg(Color::BLACK)
        .border(Color::WHITE);
    let buffer = render(&chart, 80, 40);
    let text = rows(&buffer).join("\n");
    assert!(text.contains("Full Featured Chart"));
    assert!(text.contains("■ Temperature"));
    assert!(text.contains("■ Humidity"));
    assert_eq!(count_char(&buffer, '○'), 5);
    assert_eq!(count_char(&buffer, '•'), 5);
}

#[test]
fn test_chart_large_area() {
    let s = diagonal().marker(Marker::Star);
    let buffer = render(&plain().series(s), 200, 100);
    assert_eq!(count_char(&buffer, '★'), 2);
}

#[test]
fn test_chart_zero_area_draws_nothing() {
    // Zero-width and zero-height areas inside a 10x10 buffer, with a border
    // and title so every frame part is asked to draw
    for (w, h) in [(0, 0), (0, 10), (10, 0)] {
        let mut buffer = Buffer::new(10, 10);
        let mut ctx = RenderContext::new(&mut buffer, Rect::new(0, 0, w, h));
        Chart::new()
            .title("T")
            .border(Color::WHITE)
            .series(diagonal())
            .render(&mut ctx);
        assert!(rows(&buffer).iter().all(|r| r.trim().is_empty()), "{w}x{h}");
    }
}

#[test]
fn test_chart_wide_char_title_is_centered_by_display_width() {
    // "차트 제목" is 9 columns wide: (40 - 9) / 2 = 15
    let buffer = render(
        &line_chart(&[1.0, 2.0]).title("차트 제목").no_legend(),
        40,
        8,
    );
    assert_eq!(sym(&buffer, 15, 0), '차');
    assert_eq!(sym(&buffer, 17, 0), '트');
    assert_eq!(sym(&buffer, 20, 0), '제');
}

#[test]
fn test_chart_and_scatter_side_by_side_stay_in_their_halves() {
    // An hstack gives each chart 30 columns: the line stays left, the
    // scatter points right
    let row = hstack()
        .child(line_chart(&[1.0, 3.0, 2.0]).no_legend())
        .child(
            scatter_chart()
                .series(ScatterSeries::new("s").points(&[(0.0, 0.0), (1.0, 1.0)]))
                .no_legend(),
        );
    let buffer = render(&row, 60, 10);
    let mut points = 0;
    for y in 0..10 {
        for x in 0..60 {
            match sym(&buffer, x, y) {
                '╱' | '╲' => assert!(x < 30, "line at ({x}, {y})"),
                '●' => {
                    assert!(x >= 30, "point at ({x}, {y})");
                    points += 1;
                }
                _ => {}
            }
        }
    }
    assert_eq!(points, 2);
}

/// A title of 65536 columns is not measured as 0 and centered at the
/// middle: it fills the chart's first row from its left edge, bold, inside
/// an area at an offset (#1596)
#[test]
fn test_chart_title_wider_than_u16_fills_the_first_row() {
    use super::super::render_at;
    let buffer = render_at(&plain().title("x".repeat(65_536)), Rect::new(3, 2, 30, 12));
    let rows = rows(&buffer);
    // Cut with `…` to the 30 columns (#1681)
    assert_eq!(rows[2], format!("   {}…  ", "x".repeat(29)));
    for x in 3..33 {
        assert!(
            buffer.get(x, 2).unwrap().modifier.contains(Modifier::BOLD),
            "{x}"
        );
    }
    assert!(rows[..2].iter().all(|r| r.trim().is_empty()), "{rows:#?}");
}

/// A title wider than the frame is cut with `…` inside the border instead
/// of covering it (#990, #1681)
#[test]
fn test_chart_long_title_keeps_the_border() {
    let chart = line_chart(&[1.0, 2.0])
        .no_legend()
        .border(Color::WHITE)
        .title("A title much wider than the chart area itself");
    let buffer = render(&chart, 30, 8);
    let rows = rows(&buffer);
    assert_eq!(rows[1], "│A title much wider than the…│");
    assert!(buffer.get(1, 1).unwrap().modifier.contains(Modifier::BOLD));
    // A title that fits stays centered on the whole width
    let rows = render_rows(
        &line_chart(&[1.0])
            .no_legend()
            .border(Color::WHITE)
            .title("T"),
        30,
        8,
    );
    assert_eq!(rows[1], format!("│{}T{}│", " ".repeat(13), " ".repeat(14)));
}

/// Chart takes the shared frame's default parts, as ScatterChart and
/// Histogram do (#990): a free row between the plot and the X labels, a
/// free column right of the plot, and an X title row only with an X title
#[test]
fn test_chart_uses_the_frame_default_parts() {
    let buffer = render(&plain().series(diagonal()), 40, 20);
    let rows = rows(&buffer);
    // The plot is rows 0..18: the line's top end on row 0, its bottom on
    // 16, the rows of their labels 10.00 and 0.00
    assert_eq!(sym(&buffer, 6, 16), '╱');
    assert_eq!(sym(&buffer, 38, 0), '╱');
    // Row 18 is free and the X labels are on the last row
    assert_eq!(rows[18], " ".repeat(40));
    assert_eq!(sym(&buffer, 6, 19), '0');
    assert_eq!(sym(&buffer, 38, 19), '0');
    assert_eq!(sym(&buffer, 37, 19), '1');
    // Column 39 is free on every row
    for (y, row) in rows.iter().enumerate() {
        assert_eq!(row.chars().nth(39), Some(' '), "row {y}: {row:?}");
    }

    // An X title takes the last row, the X labels the one above
    let chart = plain()
        .series(diagonal())
        .x_axis(Axis::new().title("X").grid(false));
    let rows = render_rows(&chart, 40, 20);
    assert_eq!(rows[19].trim(), "X");
    assert!(rows[18].trim_start().starts_with('0'), "{:?}", rows[18]);
    assert_eq!(rows[17], " ".repeat(40));
}
