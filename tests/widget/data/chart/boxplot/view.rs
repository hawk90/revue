//! BoxPlot frame tests: title, background, orientation, empty, small, zero and offset areas

use super::super::{assert_same_when_offset, assert_zero_areas_draw_nothing, render, rows};
use revue::style::Color;
use revue::widget::data::chart::{boxplot, BoxPlot, ChartGrid, Legend};

#[test]
fn test_boxplot_new_renders_nothing() {
    let buffer = render(&BoxPlot::new(), 40, 20);
    assert!(rows(&buffer).iter().all(|r| r.trim().is_empty()));
    let buffer = render(&boxplot(), 40, 20);
    assert!(rows(&buffer).iter().all(|r| r.trim().is_empty()));
}

#[test]
fn test_boxplot_too_small_area_renders_nothing() {
    let bp = BoxPlot::new().group("D", &[1.0, 2.0, 3.0]);
    let buffer = render(&bp, 10, 5);
    assert!(rows(&buffer).iter().all(|r| r.trim().is_empty()));
}

#[test]
fn test_boxplot_title() {
    let bp = BoxPlot::new()
        .title("Distribution")
        .group("A", &[1.0, 2.0, 3.0])
        .group("B", &[4.0, 5.0, 6.0]);
    let rows = rows(&render(&bp, 40, 20));
    // Centered on the first row: (40 - 12) / 2 = 14
    assert_eq!(
        rows[0].trim_end(),
        format!("{}Distribution", " ".repeat(14))
    );
    assert_eq!(
        rows.iter().map(|r| r.matches('┌').count()).sum::<usize>(),
        2
    );
}

/// The background is the box's, so every glyph drawn on it keeps it,
/// labels, title and boxes included, in both orientations (#990)
#[test]
fn test_boxplot_bg_reaches_every_cell() {
    let bp = BoxPlot::new()
        .title("T")
        .group("A", &[1.0, 2.0, 3.0, 9.0])
        .bg(Color::BLUE);
    for plot in [bp.clone(), bp.horizontal()] {
        let buffer = render(&revue::widget::vstack().child(plot), 40, 14);
        for y in 0..14 {
            for x in 0..40 {
                assert_eq!(
                    buffer.get(x, y).unwrap().bg,
                    Some(Color::BLUE),
                    "({x}, {y})"
                );
            }
        }
    }
}

#[test]
fn test_boxplot_horizontal_differs_from_vertical() {
    let data = [1.0, 2.0, 3.0, 4.0, 5.0];
    let v = rows(&render(
        &BoxPlot::new().group("Data", &data).vertical(),
        40,
        20,
    ));
    let h = rows(&render(
        &BoxPlot::new().group("Data", &data).horizontal(),
        40,
        20,
    ));
    assert_ne!(v, h);
}

#[test]
fn test_boxplot_zero_area_draws_nothing() {
    let bp = BoxPlot::new().title("T").group("A", &[1.0, 2.0, 3.0]);
    assert_zero_areas_draw_nothing(&bp);
    assert_zero_areas_draw_nothing(&bp.horizontal());
}

#[test]
fn test_boxplot_draws_the_same_when_offset() {
    let mut data: Vec<f64> = (0..20).map(|x| x as f64).collect();
    data.push(100.0);
    let bp = BoxPlot::new()
        .title("Distribution")
        .group("A", &data)
        .group("B", &[3.0, 4.0, 5.0, 6.0, 7.0])
        .notched(true);
    assert_same_when_offset(bp.clone(), 40, 20);
    assert_same_when_offset(bp.horizontal(), 40, 20);
}

fn two_groups() -> BoxPlot {
    boxplot()
        .group("a", &[1.0, 2.0, 3.0])
        .group("b", &[2.0, 4.0, 6.0])
}

/// No grid by default; a grid given with `.grid(..)` is drawn under the
/// boxes: on the value labels' rows (columns, horizontal), the nice ticks
/// 1..6 (#1691), and the groups' centers (#1682)
#[test]
fn test_boxplot_draws_the_grid_it_is_given() {
    let plain = rows(&render(&two_groups(), 30, 10));
    assert_eq!(
        plain,
        [
            "6                 ────────    ",
            "5                 ┌──────┐    ",
            "4                 ├──────┤    ",
            "                  │      │    ",
            "3    ┌──────┐     └──────┘    ",
            "2    ├──────┤     ────────    ",
            "1    └──────┘                 ",
            "                              ",
            "                              ",
            "        a            b        ",
        ]
    );
    let buffer = render(&two_groups().grid(ChartGrid::both()), 30, 10);
    assert_eq!(
        rows(&buffer),
        [
            "6 ├────────────────────────── ",
            "5 ├───────────────┌──────┐─── ",
            "4 ├───────────────├──────┤─── ",
            "        │         │      │    ",
            "3 ├──┌──────┐─────└──────┘─── ",
            "2 ├──├──────┤──────────────── ",
            "1 ├──└──────┘──────────────── ",
            "        ┴            ┴        ",
            "                              ",
            "        a            b        ",
        ]
    );
    let grid = ChartGrid::both().effective_color();
    for (x, y) in [(2, 0), (29 - 1, 0), (8, 3), (21, 7), (2, 6)] {
        assert_eq!(buffer.get(x, y).unwrap().fg, Some(grid), "({x}, {y})");
    }
    // Only the lines asked for
    let y_only = rows(&render(
        &two_groups().grid(ChartGrid::new().y(true)),
        30,
        10,
    ));
    assert_eq!(y_only[3], plain[3]);
    assert_eq!(y_only[0], "6 ├────────────────────────── ");
    let x_only = rows(&render(
        &two_groups().grid(ChartGrid::new().x(true)),
        30,
        10,
    ));
    assert_eq!(x_only[0], "6       │         ────────    ");
    assert_eq!(x_only[7], "        ┴            ┴        ");

    let horizontal = rows(&render(
        &two_groups().horizontal().grid(ChartGrid::both()),
        30,
        10,
    ));
    assert_eq!(
        horizontal,
        [
            "   │   │    │    │    │   │   ",
            "   │ ┌─┬──┐ │    │    │   │   ",
            "a ├│─│ │  │─│──────────────── ",
            "   │ └─┴──┘ │    │    │   │   ",
            "   │   │    │    │    │   │   ",
            "   │   │    ┌────┬────┐   │   ",
            "b ├────│────│    │    │───│── ",
            "   │   │    └────┴────┘   │   ",
            "   ┴   ┴    ┴    ┴    ┴   ┴   ",
            "   1   2    3    4    5   6   ",
        ]
    );
}

/// The legend lists each group in its color, over the plot; a value label
/// it would cover in part is left out (#1682, #1629)
#[test]
fn test_boxplot_draws_its_legend() {
    let buffer = render(&two_groups().legend(Legend::top_left()), 30, 10);
    assert_eq!(
        rows(&buffer)[..5],
        [
            "6                 ────────    ",
            "5┌───┐            ┌──────┐    ",
            "4│■ a│            ├──────┤    ",
            " │■ b│            │      │    ",
            "3└───┘──────┐     └──────┘    ",
        ]
    );
    // The swatches in the group colors: the boxes' colors
    let box_color = |x: u16, y: u16| buffer.get(x, y).unwrap().fg;
    assert_eq!(buffer.get(2, 2).unwrap().fg, box_color(8, 4));
    assert_eq!(buffer.get(2, 3).unwrap().fg, box_color(19, 1));
    assert_ne!(box_color(8, 4), box_color(19, 1));
    // A group's own color too
    let colored = boxplot()
        .add_group(
            revue::widget::data::chart::BoxGroup::new("c", &[1.0, 2.0]).color(Color::MAGENTA),
        )
        .legend(Legend::top_left());
    let buffer = render(&colored, 30, 10);
    assert_eq!(
        (
            buffer.get(2, 2).unwrap().symbol,
            buffer.get(2, 2).unwrap().fg
        ),
        ('■', Some(Color::MAGENTA))
    );
}

/// The grid is drawn in its `GridStyle` (#1720): dashed lines keep their
/// `├` and `┴` tick marks, under the boxes and the whisker caps of b (on
/// rows 0 and 5), to the last row and column of the plot; every style
/// matches the solid grid cell by cell, upright and on its side, at an
/// offset and in a narrow area
#[test]
fn test_boxplot_grid_in_every_style() {
    use super::super::{assert_grid_in_every_style, GRID_COLOR};
    use revue::layout::Rect;
    use revue::widget::data::chart::GridStyle;
    let dashed = render(
        &two_groups().grid(ChartGrid::both().style(GridStyle::Dashed)),
        30,
        10,
    );
    assert_eq!(
        rows(&dashed),
        [
            "6 ├╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌────────╌╌╌ ",
            "5 ├╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌┌──────┐╌╌╌ ",
            "4 ├╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌├──────┤╌╌╌ ",
            "        ╎         │      │    ",
            "3 ├╌╌┌──────┐╌╌╌╌╌└──────┘╌╌╌ ",
            "2 ├╌╌├──────┤╌╌╌╌╌────────╌╌╌ ",
            "1 ├╌╌└──────┘╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌ ",
            "        ┴            ┴        ",
            "                              ",
            "        a            b        ",
        ]
    );
    let grid = ChartGrid::new().effective_color();
    for (x, y) in [(2, 0), (3, 0), (28, 0), (28, 6), (8, 3), (8, 7), (21, 7)] {
        assert_eq!(dashed.get(x, y).unwrap().fg, Some(grid), "({x}, {y})");
    }
    for horizontal in [false, true] {
        let chart = |style| {
            let plot = two_groups().grid(ChartGrid::both().color(GRID_COLOR).style(style));
            if horizontal {
                plot.horizontal()
            } else {
                plot
            }
        };
        for area in [Rect::new(3, 2, 30, 10), Rect::new(0, 0, 14, 8)] {
            let (across, upright) = assert_grid_in_every_style(chart, area);
            assert!(
                across > 0 && upright > 0,
                "{horizontal} {area:?}: {across} {upright}"
            );
        }
    }
}
