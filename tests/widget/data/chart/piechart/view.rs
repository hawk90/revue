//! PieChart frame tests: legend, title, background, tiny, zero and offset areas

use super::super::{
    assert_same_when_offset, assert_zero_areas_draw_nothing, render, render_rows, rows,
};
use super::halves;
use revue::style::Color;
use revue::widget::data::chart::{pie_chart, Legend, PieChart, PieLabelStyle};

#[test]
fn test_pie_legend() {
    let chart = || {
        PieChart::new()
            .slice("Alpha", 50.0)
            .slice("Beta", 30.0)
            .slice("Gamma", 20.0)
    };
    // Default: top right
    let rows = render_rows(&chart(), 40, 20);
    assert!(rows[2].ends_with("│■ Alpha│ "), "{:?}", rows[2]);
    assert!(rows[3].ends_with("│■ Beta │ "), "{:?}", rows[3]);
    assert!(rows[4].ends_with("│■ Gamma│ "), "{:?}", rows[4]);

    let bottom = render_rows(&chart().legend(Legend::bottom_center()), 40, 20);
    assert!(bottom[14..].join("\n").contains("■ Alpha"));

    let none = render_rows(&chart().no_legend(), 40, 20).join("\n");
    assert!(!none.contains('■'));
}

#[test]
fn test_pie_title() {
    let rows = render_rows(&PieChart::new().title("Test Chart").slice("A", 1.0), 30, 15);
    // Centered: (30 - 10) / 2 = 10
    assert_eq!(rows[0].trim_end(), format!("{}Test Chart", " ".repeat(10)));
}

#[test]
fn test_pie_bg() {
    let buffer = render(&halves().bg(Color::rgb(1, 2, 3)), 40, 20);
    assert_eq!(buffer.get(0, 0).unwrap().bg, Some(Color::rgb(1, 2, 3)));
}

#[test]
fn test_pie_tiny_area_renders_nothing() {
    let buffer = render(&PieChart::new().slice("A", 100.0), 2, 2);
    assert!(rows(&buffer).iter().all(|r| r.trim().is_empty()));
}

#[test]
fn test_pie_zero_area_draws_nothing() {
    let pie = halves().title("T").labels(PieLabelStyle::Label);
    assert_zero_areas_draw_nothing(&pie);
}

#[test]
fn test_pie_draws_the_same_when_offset() {
    let pie = pie_chart()
        .title("Share")
        .slice("a", 3.0)
        .slice("b", 2.0)
        .slice("c", 1.0)
        .explode(1)
        .labels(PieLabelStyle::Percent);
    assert_same_when_offset(pie.clone(), 40, 20);
    assert_same_when_offset(pie.donut(0.5), 40, 20);
}

/// The background is the whole box's, so the slices, labels, title and
/// legend drawn on it keep it (#990)
#[test]
fn test_pie_background_reaches_every_cell() {
    use revue::layout::Rect;
    use revue::render::Buffer;
    use revue::widget::traits::RenderContext;
    use revue::widget::{vstack, View};
    let pie = pie_chart()
        .title("Share")
        .slice("a", 3.0)
        .slice("b", 1.0)
        .labels(PieLabelStyle::LabelPercent)
        .bg(Color::BLUE);
    let mut buffer = Buffer::new(40, 20);
    vstack().child(pie).render(&mut RenderContext::new(
        &mut buffer,
        Rect::new(0, 0, 40, 20),
    ));
    for y in 0..20 {
        for x in 0..40 {
            assert_eq!(
                buffer.get(x, y).unwrap().bg,
                Some(Color::BLUE),
                "({x}, {y})"
            );
        }
    }
}

/// The pie goes beside the legend, on the side it leaves free, sized with
/// its labels inside that part of the area: the legend never covers it
/// (#1704). In each area, at each position
#[test]
fn test_pie_is_drawn_beside_the_legend() {
    use revue::widget::data::chart::LegendPosition;
    let chart = || {
        PieChart::new()
            .slice("Alpha", 50.0)
            .slice("Beta", 30.0)
            .slice("Gamma", 20.0)
    };
    let cases: Vec<((u16, u16), LegendPosition, [&str; 10])> = vec![
        (
            (24, 10),
            LegendPosition::TopLeft,
            [
                "                        ",
                " ┌───────┐              ",
                " │■ Alpha│              ",
                " │■ Beta │    ███████   ",
                " │■ Gamma│   █████████  ",
                " └───────┘  ███████████ ",
                "             █████████  ",
                "              ███████   ",
                "                        ",
                "                        ",
            ],
        ),
        (
            (24, 10),
            LegendPosition::TopCenter,
            [
                "                        ",
                "       ┌───────┐        ",
                "       │■ Alpha│        ",
                "       │■ Beta │        ",
                "       │■ Gamma│    █   ",
                "       └───────┘  █████ ",
                "                    █   ",
                "                        ",
                "                        ",
                "                        ",
            ],
        ),
        (
            (24, 10),
            LegendPosition::TopRight,
            [
                "                        ",
                "              ┌───────┐ ",
                "              │■ Alpha│ ",
                "    ███████   │■ Beta │ ",
                "   █████████  │■ Gamma│ ",
                "  ███████████ └───────┘ ",
                "   █████████            ",
                "    ███████             ",
                "                        ",
                "                        ",
            ],
        ),
        (
            (24, 10),
            LegendPosition::BottomLeft,
            [
                "                        ",
                "                        ",
                "                        ",
                "              ███████   ",
                " ┌───────┐   █████████  ",
                " │■ Alpha│  ███████████ ",
                " │■ Beta │   █████████  ",
                " │■ Gamma│    ███████   ",
                " └───────┘              ",
                "                        ",
            ],
        ),
        (
            (24, 10),
            LegendPosition::BottomCenter,
            [
                "                        ",
                "                        ",
                "                        ",
                "                        ",
                "       ┌───────┐    █   ",
                "       │■ Alpha│  █████ ",
                "       │■ Beta │    █   ",
                "       │■ Gamma│        ",
                "       └───────┘        ",
                "                        ",
            ],
        ),
        (
            (24, 10),
            LegendPosition::BottomRight,
            [
                "                        ",
                "                        ",
                "                        ",
                "    ███████             ",
                "   █████████  ┌───────┐ ",
                "  ███████████ │■ Alpha│ ",
                "   █████████  │■ Beta │ ",
                "    ███████   │■ Gamma│ ",
                "              └───────┘ ",
                "                        ",
            ],
        ),
        (
            (24, 10),
            LegendPosition::Left,
            [
                "                        ",
                "                        ",
                " ┌───────┐              ",
                " │■ Alpha│    ███████   ",
                " │■ Beta │   █████████  ",
                " │■ Gamma│  ███████████ ",
                " └───────┘   █████████  ",
                "              ███████   ",
                "                        ",
                "                        ",
            ],
        ),
        (
            (24, 10),
            LegendPosition::Right,
            [
                "                        ",
                "                        ",
                "              ┌───────┐ ",
                "    ███████   │■ Alpha│ ",
                "   █████████  │■ Beta │ ",
                "  ███████████ │■ Gamma│ ",
                "   █████████  └───────┘ ",
                "    ███████             ",
                "                        ",
                "                        ",
            ],
        ),
        (
            (30, 10),
            LegendPosition::TopLeft,
            [
                "                              ",
                " ┌───────┐          █         ",
                " │■ Alpha│     ███████████    ",
                " │■ Beta │    █████████████   ",
                " │■ Gamma│   ███████████████  ",
                " └───────┘  █████████████████ ",
                "             ███████████████  ",
                "              █████████████   ",
                "               ███████████    ",
                "                    █         ",
            ],
        ),
        (
            (30, 10),
            LegendPosition::TopCenter,
            [
                "                              ",
                "          ┌───────┐           ",
                "          │■ Alpha│           ",
                "          │■ Beta │           ",
                "   █████  │■ Gamma│           ",
                "  ███████ └───────┘           ",
                "   █████                      ",
                "                              ",
                "                              ",
                "                              ",
            ],
        ),
        (
            (30, 10),
            LegendPosition::TopRight,
            [
                "                              ",
                "          █         ┌───────┐ ",
                "     ███████████    │■ Alpha│ ",
                "    █████████████   │■ Beta │ ",
                "   ███████████████  │■ Gamma│ ",
                "  █████████████████ └───────┘ ",
                "   ███████████████            ",
                "    █████████████             ",
                "     ███████████              ",
                "          █                   ",
            ],
        ),
        (
            (30, 10),
            LegendPosition::BottomLeft,
            [
                "                              ",
                "                    █         ",
                "               ███████████    ",
                "              █████████████   ",
                " ┌───────┐   ███████████████  ",
                " │■ Alpha│  █████████████████ ",
                " │■ Beta │   ███████████████  ",
                " │■ Gamma│    █████████████   ",
                " └───────┘     ███████████    ",
                "                    █         ",
            ],
        ),
        (
            (30, 10),
            LegendPosition::BottomCenter,
            [
                "                              ",
                "                              ",
                "                              ",
                "                              ",
                "   █████  ┌───────┐           ",
                "  ███████ │■ Alpha│           ",
                "   █████  │■ Beta │           ",
                "          │■ Gamma│           ",
                "          └───────┘           ",
                "                              ",
            ],
        ),
        (
            (30, 10),
            LegendPosition::BottomRight,
            [
                "                              ",
                "          █                   ",
                "     ███████████              ",
                "    █████████████             ",
                "   ███████████████  ┌───────┐ ",
                "  █████████████████ │■ Alpha│ ",
                "   ███████████████  │■ Beta │ ",
                "    █████████████   │■ Gamma│ ",
                "     ███████████    └───────┘ ",
                "          █                   ",
            ],
        ),
        (
            (30, 10),
            LegendPosition::Left,
            [
                "                              ",
                "                    █         ",
                " ┌───────┐     ███████████    ",
                " │■ Alpha│    █████████████   ",
                " │■ Beta │   ███████████████  ",
                " │■ Gamma│  █████████████████ ",
                " └───────┘   ███████████████  ",
                "              █████████████   ",
                "               ███████████    ",
                "                    █         ",
            ],
        ),
        (
            (30, 10),
            LegendPosition::Right,
            [
                "                              ",
                "          █                   ",
                "     ███████████    ┌───────┐ ",
                "    █████████████   │■ Alpha│ ",
                "   ███████████████  │■ Beta │ ",
                "  █████████████████ │■ Gamma│ ",
                "   ███████████████  └───────┘ ",
                "    █████████████             ",
                "     ███████████              ",
                "          █                   ",
            ],
        ),
    ];
    for ((w, h), position, want) in cases {
        let pie = chart().legend(Legend::new().position(position));
        let rows = render_rows(&pie, w, h);
        assert_eq!(rows, want, "{w}x{h} {position:?}");
        assert_same_when_offset(pie, w, h);
    }
}

/// The pie's labels are sized inside the part beside the legend, and stay
/// off the legend (#1704)
#[test]
fn test_pie_labels_stay_beside_the_legend() {
    let pie = PieChart::new()
        .slice("Alpha", 50.0)
        .slice("Beta", 30.0)
        .slice("Gamma", 20.0)
        .labels(PieLabelStyle::Percent);
    assert_eq!(
        render_rows(&pie, 24, 10),
        [
            "                        ",
            "              ┌───────┐ ",
            "              │■ Alpha│ ",
            " 20%          │■ Beta │ ",
            "     █████    │■ Gamma│ ",
            "    ███████   └───────┘ ",
            "30%  █████50%           ",
            "                        ",
            "                        ",
            "                        ",
        ]
    );
    // Labels sized inside the area keep the pie off the legend: a pie
    // sized for labels past the area's edge would reach under it
    let named = PieChart::new()
        .slice("Alpha", 50.0)
        .slice("Beta", 30.0)
        .slice("Gamma", 20.0)
        .labels(PieLabelStyle::LabelPercent);
    assert_eq!(
        render_rows(&named, 36, 12),
        [
            "                                    ",
            "                          ┌───────┐ ",
            "                          │■ Alpha│ ",
            "   Gamma (20%)            │■ Beta │ ",
            "               ███████    │■ Gamma│ ",
            "              █████████   └───────┘ ",
            "             ███████████Alpha (50%) ",
            "  Beta (30%)  █████████             ",
            "               ███████              ",
            "                                    ",
            "                                    ",
            "                                    ",
        ]
    );
    // With a title the pie is below it
    let titled = PieChart::new()
        .title("Share")
        .slice("Alpha", 50.0)
        .slice("Beta", 30.0)
        .slice("Gamma", 20.0);
    assert_eq!(
        render_rows(&titled, 24, 10),
        [
            "         Share          ",
            "              ┌───────┐ ",
            "              │■ Alpha│ ",
            "    ███████   │■ Beta │ ",
            "   █████████  │■ Gamma│ ",
            "  ███████████ └───────┘ ",
            "   █████████            ",
            "    ███████             ",
            "                        ",
            "                        ",
        ]
    );
}

/// An exploded slice is kept beside the legend too: the pie shrinks until
/// the slice's moved disk fits (#1704, #1706)
#[test]
fn test_pie_exploded_slice_stays_beside_the_legend() {
    let pie = PieChart::new()
        .slice("Alpha", 50.0)
        .slice("Beta", 30.0)
        .slice("Gamma", 20.0)
        .explode(0)
        .explode_distance(0.5);
    assert_eq!(
        render_rows(&pie, 30, 10),
        [
            "                              ",
            "                    ┌───────┐ ",
            "             █      │■ Alpha│ ",
            "      ████   █████  │■ Beta │ ",
            "     █████   ██████ │■ Gamma│ ",
            "    ██████   ███████└───────┘ ",
            "     ██████   █████           ",
            "      █████   ████            ",
            "          █                   ",
            "                              ",
        ]
    );
}

/// A pie of radius 1 beside the legend is still drawn there; with no room
/// for one beside it, the legend is drawn over the pie as before (#1704)
#[test]
fn test_pie_with_no_room_beside_the_legend_is_under_it() {
    use revue::widget::data::chart::LegendPosition;
    let chart = || {
        PieChart::new()
            .slice("Alpha", 50.0)
            .slice("Beta", 30.0)
            .slice("Gamma", 20.0)
    };
    // Four columns left of the legend: a pie of radius 1
    assert_eq!(
        render_rows(&chart(), 14, 5),
        [
            "              ",
            "    ┌───────┐ ",
            " ███│■ Alpha│ ",
            "    │■ Beta │ ",
            "    │■ Gamma│ ",
        ]
    );
    // A legend as tall as the area with one column left of it and two
    // right of it: no room, so the whole area's pie is drawn under it,
    // its right edge showing past the legend
    let under = chart()
        .slice("Delta", 10.0)
        .slice("Epsilon", 10.0)
        .legend(Legend::new().position(LegendPosition::Left));
    assert_eq!(
        render_rows(&under, 14, 7),
        [
            " ┌─────────┐  ",
            " │■ Alpha  │  ",
            " │■ Beta   │  ",
            " │■ Gamma  │█ ",
            " │■ Delta  │  ",
            " │■ Epsilon│  ",
            " └─────────┘  ",
        ]
    );
}
