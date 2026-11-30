//! Streamline on the screen: placement, guards, legend, labels and
//! highlighting, plus model proptests of the stacking and the plot

use crate::traits::placement::{assert_same_when_offset, assert_zero_areas_draw_nothing};
use proptest::prelude::*;
use revue::layout::Rect;
use revue::render::Buffer;
use revue::style::Color;
use revue::widget::traits::RenderContext;
use revue::widget::{StreamBaseline, StreamLayer, StreamOrder, Streamline, View};

fn render(chart: &Streamline, w: u16, h: u16) -> Buffer {
    let mut buffer = Buffer::new(w, h);
    let mut ctx = RenderContext::new(&mut buffer, Rect::new(0, 0, w, h));
    chart.render(&mut ctx);
    buffer
}

fn rows(buffer: &Buffer, w: u16, h: u16) -> Vec<String> {
    (0..h)
        .map(|y| (0..w).map(|x| buffer.get(x, y).unwrap().symbol).collect())
        .collect()
}

fn three() -> Streamline {
    Streamline::new()
        .layer(StreamLayer::new("Sales").data(vec![10.0, 20.0, 15.0, 25.0]))
        .layer(StreamLayer::new("Ads").data(vec![5.0, 8.0, 12.0, 10.0]))
        .layer(StreamLayer::new("Help").data(vec![3.0, 4.0, 6.0, 2.0]))
}

fn charts() -> Vec<Streamline> {
    vec![
        three(),
        three().title("Mix").bg(Color::BLUE),
        three()
            .x_labels(vec!["Q1".into(), "Q2".into(), "Q3".into(), "Q4".into()])
            .highlight(1),
        three().baseline(StreamBaseline::Zero).show_legend(false),
    ]
}

#[test]
fn zero_areas_draw_nothing() {
    for chart in charts() {
        assert_zero_areas_draw_nothing(&chart);
    }
}

#[test]
fn same_when_offset() {
    for chart in charts() {
        assert_same_when_offset(chart, 30, 10);
    }
}

#[test]
fn too_small_areas_draw_nothing() {
    for (w, h) in [(4, 10), (30, 2)] {
        let rows = rows(&render(&three(), w, h), w, h);
        assert!(
            rows.iter().all(|r| r.trim().is_empty()),
            "{w}x{h}: {rows:?}"
        );
    }
    // height(2) overrides a tall area
    let short = three().height(2);
    assert!(rows(&render(&short, 30, 10), 30, 10)
        .iter()
        .all(|r| r.trim().is_empty()));
}

#[test]
fn empty_layers_draw_the_legend_only() {
    let chart = Streamline::new()
        .layer(StreamLayer::new("E1"))
        .layer(StreamLayer::new("E2"));
    let rows = rows(&render(&chart, 30, 8), 30, 8);
    assert!(rows[0].starts_with(" █ E1  █ E2"), "{rows:?}");
    assert!(rows[1..].iter().all(|r| r.trim().is_empty()), "{rows:?}");
}

#[test]
fn title_is_centered_above_the_legend() {
    let rows = rows(&render(&three().title("Mix"), 31, 10), 31, 10);
    assert_eq!(rows[0].trim(), "Mix");
    assert_eq!(rows[0].find("Mix"), Some(14));
    assert!(rows[1].starts_with(" █ Sales"), "{rows:?}");
}

#[test]
fn legend_stops_ten_columns_before_the_edge() {
    // " █ Sales  █ Ads  █ Help": the third entry would start at column 17,
    // past 25 - 10, so it is left out
    let rows = rows(&render(&three(), 25, 8), 25, 8);
    assert!(rows[0].starts_with(" █ Sales  █ Ads"), "{rows:?}");
    assert!(!rows[0].contains("Help"), "{rows:?}");
}

/// A name near 65535 columns does not overflow the legend's column: the
/// name runs to the edge and the next entry is left out (#1571)
#[test]
fn legend_name_near_u16_max_stops_at_the_edge() {
    let chart = Streamline::new()
        .show_labels(false)
        .layer(StreamLayer::new("x".repeat(65_534)).data(vec![1.0, 2.0]))
        .layer(StreamLayer::new("B").data(vec![1.0, 2.0]));
    let rows = rows(&render(&chart, 30, 8), 30, 8);
    assert_eq!(rows[0], format!(" █ {}", "x".repeat(27)));
}

#[test]
fn every_point_has_a_band_in_the_plot() {
    // 4 points across 31 columns: columns 0, 10, 20 and 30
    let chart = three().show_legend(false).show_labels(false);
    let buffer = render(&chart, 31, 10);
    for x in [0, 10, 20, 30] {
        assert!(
            (0..10).any(|y| buffer.get(x, y).unwrap().symbol == '█'),
            "col {x}"
        );
    }
    // The lowest layer reaches the bottom row and the highest the top row
    assert_eq!(buffer.get(30, 9).unwrap().symbol, '█');
    assert!((0..31).any(|x| buffer.get(x, 0).unwrap().symbol == '█'));
}

/// Every column between two points draws the band at values interpolated
/// between them, so the stream is one shape, not a row of bars (#1098)
#[test]
fn bands_cover_the_columns_between_points() {
    let flat = Streamline::new()
        .show_legend(false)
        .show_labels(false)
        .layer(StreamLayer::new("A").data(vec![5.0, 5.0, 5.0, 5.0]));
    let buffer = render(&flat, 40, 10);
    let drawn = (0..40)
        .filter(|&x| (0..10).any(|y| buffer.get(x, y).unwrap().symbol == '█'))
        .count();
    assert_eq!(drawn, 40);

    // Zero baseline over 0..6 in 7 rows: the top edge climbs from 2 to 6
    let rising = Streamline::new()
        .show_legend(false)
        .show_labels(false)
        .baseline(StreamBaseline::Zero)
        .layer(StreamLayer::new("A").data(vec![2.0, 6.0]).color(Color::RED))
        .bg(Color::BLUE);
    let buffer = render(&rising, 5, 7);
    assert_eq!(
        rows(&buffer, 5, 7),
        vec![
            "    █",
            "   ██",
            "  ███",
            " ████",
            "█████",
            "█████",
            "█████"
        ]
    );
    for x in 0..5 {
        let cell = buffer.get(x, 6).unwrap();
        assert_eq!(
            (cell.fg, cell.bg),
            (Some(Color::RED), Some(Color::BLUE)),
            "col {x}"
        );
    }
}

#[test]
fn bands_use_the_layer_colors_and_highlight_dims_the_others() {
    let chart = Streamline::new()
        .show_legend(false)
        .show_labels(false)
        .baseline(StreamBaseline::Zero)
        .layer(
            StreamLayer::new("A")
                .data(vec![1.0, 1.0])
                .color(Color::rgb(90, 60, 30)),
        )
        .layer(
            StreamLayer::new("B")
                .data(vec![1.0, 1.0])
                .color(Color::rgb(30, 60, 90)),
        );
    // Zero baseline over 0..2 in 9 rows: A covers the bottom rows, B the top
    let buffer = render(&chart, 10, 9);
    assert_eq!(buffer.get(0, 8).unwrap().fg, Some(Color::rgb(90, 60, 30)));
    assert_eq!(buffer.get(0, 0).unwrap().fg, Some(Color::rgb(30, 60, 90)));

    let buffer = render(&chart.clone().highlight(1), 10, 9);
    assert_eq!(buffer.get(0, 8).unwrap().fg, Some(Color::rgb(30, 20, 10)));
    assert_eq!(buffer.get(0, 0).unwrap().fg, Some(Color::rgb(30, 60, 90)));
}

#[test]
fn stream_label_sits_on_the_widest_point() {
    let chart = Streamline::new()
        .show_legend(false)
        .baseline(StreamBaseline::Zero)
        .layer(
            StreamLayer::new("Peak")
                .data(vec![1.0, 1.0, 9.0, 1.0, 1.0])
                .color(Color::GREEN),
        );
    let buffer = render(&chart, 41, 11);
    let rows = rows(&buffer, 41, 11);
    // Point 2 is at column 20; its band 0..9 is centered on 4.5, row 5
    let at_peak: String = rows[5].chars().skip(18).take(4).collect();
    assert_eq!(at_peak, "Peak", "{rows:?}");
    let cell = buffer.get(18, 5).unwrap();
    assert_eq!((cell.fg, cell.bg), (Some(Color::WHITE), Some(Color::GREEN)));

    // Equal widths: the first widest point wins
    let flat = Streamline::new()
        .show_legend(false)
        .baseline(StreamBaseline::Zero)
        .layer(StreamLayer::new("Flat").data(vec![4.0, 4.0, 4.0]));
    let flat_buffer = render(&flat, 41, 11);
    let starts: Vec<String> = (0..11)
        .map(|y| {
            (0..4)
                .map(|x| flat_buffer.get(x, y).unwrap().symbol)
                .collect()
        })
        .collect();
    assert!(starts.iter().any(|r| r == "Flat"), "{starts:?}");

    let hidden = chart.show_labels(false);
    assert!(!rows_text(&render(&hidden, 41, 11), 41, 11).contains("Peak"));
}

/// A label wider than 65535 columns is centered on its point by its real
/// width, not the width cut to u16: 131072 columns would wrap to 0 and
/// start the label at the point (#1571)
#[test]
fn stream_label_wider_than_u16_is_centered_by_its_width() {
    let chart = Streamline::new()
        .show_legend(false)
        .baseline(StreamBaseline::Zero)
        .layer(StreamLayer::new("x".repeat(131_072)).data(vec![1.0, 1.0, 9.0, 1.0, 1.0]));
    let buffer = render(&chart, 41, 11);
    let rows = rows(&buffer, 41, 11);
    // Centered on column 20, it starts left of the area and fills row 5
    assert_eq!(rows[5], "x".repeat(41), "{rows:?}");
}

fn rows_text(buffer: &Buffer, w: u16, h: u16) -> String {
    rows(buffer, w, h).concat()
}

#[test]
fn x_labels_take_the_last_row() {
    let labels: Vec<String> = ["Q1", "Q2", "Q3", "Q4"]
        .iter()
        .map(|s| s.to_string())
        .collect();
    let chart = three().x_labels(labels).bg(Color::BLUE);
    let buffer = render(&chart, 33, 10);
    let rows = rows(&buffer, 33, 10);
    // Each label centered on its point's column: points on columns 0,
    // 10, 21 and 32, the ends moved inside the area (#990)
    assert_eq!(rows[9], "Q1       Q2         Q3         Q4");
    assert!(!rows[8].contains('Q'), "{rows:?}");
    assert_eq!(buffer.get(0, 9).unwrap().bg, Some(Color::BLUE));
    assert_eq!(buffer.get(0, 9).unwrap().fg, Some(Color::WHITE));
    // Without labels the plot takes the last row
    let plain = render(&three().show_legend(false), 33, 10);
    assert!((0..33).any(|x| plain.get(x, 9).unwrap().symbol == '█'));
}

/// The background is the whole box's, rows past `height` included, and
/// every glyph drawn on it keeps it: bands, legend swatches and names,
/// title and x labels (#990)
#[test]
fn background_fills_the_box() {
    use revue::widget::vstack;
    let chart = three()
        .bg(Color::BLUE)
        .title("T")
        .height(6)
        .show_labels(false)
        .x_labels(vec!["Q1".into(), "Q2".into()]);
    let mut buffer = Buffer::new(20, 10);
    vstack().child(chart).render(&mut RenderContext::new(
        &mut buffer,
        Rect::new(0, 0, 20, 10),
    ));
    for y in 0..10 {
        for x in 0..20 {
            assert_eq!(
                buffer.get(x, y).unwrap().bg,
                Some(Color::BLUE),
                "({x}, {y})"
            );
        }
    }
    let legend_swatch = buffer.get(1, 1).unwrap();
    assert_eq!(legend_swatch.symbol, '█');
    assert_eq!(buffer.get(0, 0).unwrap().symbol, ' ');
}

/// Only negative data: each band ends below its start, and the range
/// covers both ends, so no row is computed past the plot (#990: an
/// overflow panic with the Symmetric and Wiggle baselines)
#[test]
fn negative_values_stay_in_the_plot() {
    for baseline in [
        StreamBaseline::Symmetric,
        StreamBaseline::Wiggle,
        StreamBaseline::Zero,
        StreamBaseline::Expand,
    ] {
        let chart = Streamline::new()
            .baseline(baseline)
            .show_legend(false)
            .show_labels(false)
            .layer(StreamLayer::new("Loss").data(vec![-10.0, -5.0]));
        let buffer = render(&chart, 30, 10);
        // A band in the first and the last column, inside the plot
        for x in [0, 29] {
            assert!(
                (0..10).any(|y| buffer.get(x, y).unwrap().symbol == '█'),
                "{baseline:?} x={x}: {:#?}",
                rows(&buffer, 30, 10)
            );
        }
    }
    // Zero baseline: -10 reaches the bottom row from 0 on the top row,
    // and -5 half way
    let chart = Streamline::new()
        .baseline(StreamBaseline::Zero)
        .show_legend(false)
        .show_labels(false)
        .layer(StreamLayer::new("Loss").data(vec![-10.0, -5.0]));
    let buffer = render(&chart, 30, 10);
    let column = |x: u16| -> String { (0..10).map(|y| buffer.get(x, y).unwrap().symbol).collect() };
    assert_eq!(column(0), "██████████");
    assert_eq!(column(29), "█████     ");
}

/// An infinite value is left out of the range: the other points keep
/// their scale instead of all landing on the bottom row (#990)
#[test]
fn an_infinite_value_keeps_the_other_points_in_scale() {
    let chart = Streamline::new()
        .baseline(StreamBaseline::Zero)
        .show_legend(false)
        .show_labels(false)
        .layer(StreamLayer::new("A").data(vec![1.0, f64::INFINITY, 2.0]));
    let buffer = render(&chart, 30, 10);
    let column = |x: u16| -> String { (0..10).map(|y| buffer.get(x, y).unwrap().symbol).collect() };
    // 0..2 over 10 rows: 1 reaches half way, 2 the top
    assert_eq!(column(0), "    ██████");
    assert_eq!(column(29), "██████████");
}

#[test]
fn an_empty_palette_falls_back_to_the_defaults() {
    let chart = three().palette(vec![]);
    assert_eq!(
        chart.get_layer_color(0),
        Streamline::new().get_layer_color(0)
    );
    assert_eq!(
        chart.get_layer_color(12),
        Streamline::new().get_layer_color(12)
    );
    let own = three().palette(vec![Color::RED]);
    assert_eq!(render(&own, 30, 8).get(1, 0).unwrap().fg, Some(Color::RED));
}

/// Layer values from the generator: positive, so each band has a height
fn layers_strategy() -> impl Strategy<Value = Vec<Vec<f64>>> {
    proptest::collection::vec(proptest::collection::vec(0.5f64..50.0, 0..7), 1..6)
}

fn baseline_strategy() -> impl Strategy<Value = StreamBaseline> {
    prop_oneof![
        Just(StreamBaseline::Zero),
        Just(StreamBaseline::Symmetric),
        Just(StreamBaseline::Wiggle),
        Just(StreamBaseline::Expand),
    ]
}

fn order_strategy() -> impl Strategy<Value = StreamOrder> {
    prop_oneof![
        Just(StreamOrder::None),
        Just(StreamOrder::Ascending),
        Just(StreamOrder::Descending),
        Just(StreamOrder::InsideOut),
    ]
}

/// Plain model of the stacking order: layers by their sum
fn model_order(values: &[Vec<f64>], order: StreamOrder) -> Vec<usize> {
    let sum = |i: usize| values[i].iter().sum::<f64>();
    let mut idx: Vec<usize> = (0..values.len()).collect();
    match order {
        StreamOrder::None => idx,
        StreamOrder::Ascending => {
            idx.sort_by(|&a, &b| sum(a).total_cmp(&sum(b)));
            idx
        }
        StreamOrder::Descending | StreamOrder::InsideOut => {
            idx.sort_by(|&a, &b| sum(b).total_cmp(&sum(a)));
            if order == StreamOrder::Descending {
                return idx;
            }
            // Largest in the middle, the rest alternating below and above
            let mut out = std::collections::VecDeque::new();
            for (i, v) in idx.into_iter().enumerate() {
                if i % 2 == 0 {
                    out.push_back(v);
                } else {
                    out.push_front(v);
                }
            }
            out.into()
        }
    }
}

fn chart_of(values: &[Vec<f64>], baseline: StreamBaseline, order: StreamOrder) -> Streamline {
    let mut chart = Streamline::new().baseline(baseline).order(order);
    for (i, v) in values.iter().enumerate() {
        chart = chart.layer(StreamLayer::new(format!("L{i}")).data(v.clone()));
    }
    chart
}

proptest! {
    /// compute_stacks against a model: at each point the layers are stacked
    /// in the model's order, each band as tall as its value (scaled for
    /// Expand), each starting where the one below ends, from the baseline.
    #[test]
    #[allow(clippy::needless_range_loop)] // x indexes the layers' values and stacks alike
    fn stacks_match_the_model(
        values in layers_strategy(),
        baseline in baseline_strategy(),
        order in order_strategy(),
    ) {
        let stacks = chart_of(&values, baseline, order).compute_stacks();
        let points = values.iter().map(Vec::len).max().unwrap();
        if points == 0 {
            prop_assert!(stacks.is_empty());
            return Ok(());
        }
        prop_assert_eq!(stacks.len(), values.len());
        let ordered = model_order(&values, order);
        let n = values.len() as f64;
        for x in 0..points {
            let v: Vec<f64> = ordered.iter().map(|&i| values[i].get(x).copied().unwrap_or(0.0)).collect();
            let total: f64 = v.iter().sum();
            let (start, scale) = match baseline {
                StreamBaseline::Zero => (0.0, 1.0),
                StreamBaseline::Symmetric => (-total / 2.0, 1.0),
                StreamBaseline::Wiggle => {
                    let weighted: f64 = v.iter().enumerate().map(|(i, &vi)| (n - i as f64) * vi).sum();
                    (-weighted / n / 2.0, 1.0)
                }
                StreamBaseline::Expand => (0.0, 1.0 / total),
            };
            let mut y = start;
            for (k, &layer) in ordered.iter().enumerate() {
                let (y0, y1) = stacks[layer][x];
                prop_assert!((y0 - y).abs() < 1e-9, "x={} layer {}: {} vs {}", x, layer, y0, y);
                prop_assert!((y1 - y0 - v[k] * scale).abs() < 1e-9);
                y = y1;
            }
            if baseline == StreamBaseline::Expand {
                prop_assert!((y - 1.0).abs() < 1e-9);
            }
        }
    }

    /// Any data of one sign draws inside its plot rows, with a band at
    /// every data point's column and every column between them (only
    /// negative values panicked before #990).
    #[test]
    fn plot_draws_a_band_at_every_point(
        values in layers_strategy(),
        baseline in baseline_strategy(),
        order in order_strategy(),
        w in 5u16..60,
        h in 3u16..16,
        legend in any::<bool>(),
        negative in any::<bool>(),
    ) {
        let sign = if negative { -1.0 } else { 1.0 };
        let values: Vec<Vec<f64>> = values
            .iter()
            .map(|layer| layer.iter().map(|v| v * sign).collect())
            .collect();
        let chart = chart_of(&values, baseline, order).show_legend(legend).show_labels(false);
        let buffer = render(&chart, w, h);
        let points = values.iter().map(Vec::len).max().unwrap();
        let top = u16::from(legend);
        let plot_height = h - top;
        if points == 0 || plot_height < 2 {
            for y in top..h {
                prop_assert!((0..w).all(|x| buffer.get(x, y).unwrap().symbol == ' '));
            }
            return Ok(());
        }
        for i in 0..points {
            let x = (i as f64 / (points - 1).max(1) as f64 * (w - 1) as f64) as u16;
            prop_assert!(
                (top..h).any(|y| buffer.get(x, y).unwrap().symbol == '█'),
                "no band at point {} (col {})", i, x
            );
        }
        // With two points or more the bands span every column between the
        // first and the last (#1098)
        if points > 1 {
            for x in 0..w {
                prop_assert!(
                    (top..h).any(|y| buffer.get(x, y).unwrap().symbol == '█'),
                    "no band at col {}", x
                );
            }
        }
    }
}

/// Layers whose values sum to NaN do not panic the ordering sort (#986)
#[test]
fn test_streamline_orders_layers_with_nan() {
    for order in [
        StreamOrder::Ascending,
        StreamOrder::Descending,
        StreamOrder::InsideOut,
    ] {
        let layers: Vec<StreamLayer> = (0..40)
            .map(|i| {
                let v = if i % 3 == 0 {
                    f64::NAN
                } else {
                    (i % 11) as f64
                };
                StreamLayer::new(format!("l{i}")).data(vec![v])
            })
            .collect();
        let streamline = Streamline::new().layers(layers).order(order);
        let mut buffer = Buffer::new(40, 10);
        streamline.render(&mut RenderContext::new(
            &mut buffer,
            Rect::new(0, 0, 40, 10),
        ));
    }
}

/// A title of 65536 columns fills the first row from the left edge, and
/// an x label of 65536 columns is cut by its real width; inside an area at
/// an offset (#1596)
#[test]
fn title_and_x_label_wider_than_u16() {
    let chart = Streamline::new()
        .layer(StreamLayer::new("A").data(vec![1.0, 2.0]))
        .title("x".repeat(65_536))
        .x_labels(vec!["a".into(), "l".repeat(65_536), "c".into()]);
    let mut buffer = Buffer::new(35, 12);
    let mut ctx = RenderContext::new(&mut buffer, Rect::new(3, 2, 30, 8));
    chart.render(&mut ctx);
    let rows = rows(&buffer, 35, 12);
    assert_eq!(rows[2], format!("   {}  ", "x".repeat(30)));
    // Label `i` under point `i`: "a" on column 0, the long one under the
    // last point, moved in after "a" and cut with `…` to the columns
    // between the points; "c" has no point and is left out (#990)
    assert_eq!(rows[9], format!("   a {}…  ", "l".repeat(27)));
    assert!(rows[..2].iter().all(|r| r.trim().is_empty()), "{rows:#?}");
    assert!(rows[10..].iter().all(|r| r.trim().is_empty()), "{rows:#?}");
}

/// Label `i` is under point `i`: twelve monthly labels on twelve points in
/// 40 columns are thinned to every other one, the last kept, each on its
/// point's column, and a label past the last point is left out (#990)
#[test]
fn x_labels_sit_at_their_points() {
    let months: Vec<String> = [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ]
    .iter()
    .map(|s| s.to_string())
    .collect();
    let chart = |labels: Vec<String>| {
        Streamline::new()
            .show_legend(false)
            .show_labels(false)
            .layer(StreamLayer::new("A").data(vec![5.0; 12]))
            .x_labels(labels)
    };
    let row = |c: &Streamline, w: u16| rows(&render(c, w, 10), w, 10)[9].clone();
    // Points on columns 39 * i / 11: Jan on 0, Mar on 7, May on 14, Jul
    // on 21, Sep on 28, Dec on 39 (Nov, on 35, is closer than 5 to it)
    assert_eq!(
        row(&chart(months.clone()), 40),
        "Jan   Mar    May    Jul    Sep       Dec"
    );
    // One label per point when there is room: points 8 columns apart,
    // each label centered on its point, the last moved in from the edge
    let mut want = vec![' '; 89];
    for (i, month) in months.iter().enumerate() {
        let start = (8 * i).saturating_sub(1).min(86);
        for (dx, ch) in month.chars().enumerate() {
            want[start + dx] = ch;
        }
    }
    assert_eq!(
        row(&chart(months.clone()), 89),
        want.iter().collect::<String>()
    );
    // A thirteenth label has no point
    let mut more = months.clone();
    more.push("Next".into());
    assert_eq!(row(&chart(more), 40), row(&chart(months), 40));
    // Wide glyphs step by their columns: "일월" is 4 columns
    let wide = Streamline::new()
        .show_legend(false)
        .show_labels(false)
        .layer(StreamLayer::new("A").data(vec![5.0; 2]))
        .x_labels(vec!["일월".into(), "이월".into()]);
    let buffer = render(&wide, 20, 10);
    assert_eq!(buffer.get(0, 9).unwrap().symbol, '일');
    assert_eq!(buffer.get(2, 9).unwrap().symbol, '월');
    // The second point is on the last column: "이월" is moved in to end
    // on it
    assert_eq!(buffer.get(16, 9).unwrap().symbol, '이');
    assert_eq!(buffer.get(18, 9).unwrap().symbol, '월');
}
