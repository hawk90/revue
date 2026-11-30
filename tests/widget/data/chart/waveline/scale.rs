//! Waveline sampling tests: interpolation, amplitude, color and gradient

use super::super::render;
use super::dot_rows;
use revue::style::Color;
use revue::widget::data::chart::{waveline, Interpolation};

#[test]
fn test_interpolation_linear_and_step() {
    let linear = render(&waveline(vec![-1.0, 1.0]), 5, 5);
    assert_eq!(
        dot_rows(&linear),
        vec![Some(4), Some(3), Some(2), Some(1), Some(0)]
    );
    let step = render(
        &waveline(vec![-1.0, 1.0]).interpolation(Interpolation::Step),
        5,
        5,
    );
    assert_eq!(
        dot_rows(&step),
        vec![Some(4), Some(4), Some(4), Some(4), Some(0)]
    );
}

#[test]
fn test_interpolation_curves_pass_through_points() {
    // 13 columns over 4 points: samples land exactly on x = 0, 4, 8, 12
    let data = vec![-1.0, 1.0, -1.0, 1.0];
    let linear = render(&waveline(data.clone()), 13, 9);
    for method in [Interpolation::CatmullRom, Interpolation::Bezier] {
        let curve = render(&waveline(data.clone()).interpolation(method), 13, 9);
        let dots = dot_rows(&curve);
        assert_eq!(dots[0], Some(8), "{method:?}");
        assert_eq!(dots[4], Some(0), "{method:?}");
        assert_eq!(dots[8], Some(8), "{method:?}");
        assert_eq!(dots[12], Some(0), "{method:?}");
        assert_ne!(dots, dot_rows(&linear), "{method:?}");
    }
}

#[test]
fn test_waveline_color_and_gradient() {
    let buffer = render(&waveline(vec![1.0]).color(Color::RED), 2, 5);
    assert_eq!(buffer.get(0, 0).unwrap().fg, Some(Color::RED));

    // The gradient runs from the start color at the bottom to the end at the top
    let start = Color::rgb(0, 0, 0);
    let end = Color::rgb(200, 100, 50);
    let wave = waveline(vec![-1.0, 1.0]).gradient(start, end);
    let buffer = render(&wave, 2, 5);
    assert_eq!(buffer.get(0, 4).unwrap().fg, Some(start));
    assert_eq!(buffer.get(1, 0).unwrap().fg, Some(end));
}

#[test]
fn test_waveline_amplitude() {
    // 0.5 sits at row 1; doubled it reaches the top; values are clamped
    let base = render(&waveline(vec![0.5]), 3, 5);
    assert_eq!(dot_rows(&base), vec![Some(1); 3]);
    let doubled = render(&waveline(vec![0.5]).amplitude(2.0), 3, 5);
    assert_eq!(dot_rows(&doubled), vec![Some(0); 3]);
    let huge = render(&waveline(vec![0.5]).amplitude(100.0), 3, 5);
    assert_eq!(dot_rows(&huge), vec![Some(0); 3]);
}

/// A column whose value is not finite draws nothing in every style: NaN,
/// inf and -inf as the first, middle and last sample of five over nine
/// columns blank the column on the sample and the columns between it and
/// its neighbors, and leave the background and baseline there; every
/// other cell is the one the wave draws with that sample at 0 (#1719).
/// Drawn at an offset inside a stack, with a background.
#[test]
fn test_non_finite_sample_draws_nothing() {
    use super::super::render_at;
    use revue::layout::Rect;
    use revue::render::Cell;
    use revue::widget::data::chart::WaveStyle;
    use revue::widget::vstack;

    let area = Rect::new(3, 2, 9, 5);
    let bg = Color::rgb(10, 20, 30);
    let wave = |data: Vec<f64>, style| {
        let wave = waveline(data)
            .style(style)
            .bg(bg)
            .show_baseline(true)
            .baseline_color(Color::YELLOW);
        render_at(&vstack().child(wave), area)
    };
    let styles = [
        WaveStyle::Line,
        WaveStyle::Filled,
        WaveStyle::Mirrored,
        WaveStyle::Bars,
        WaveStyle::Dots,
        WaveStyle::Smooth,
    ];
    for style in styles {
        for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            for at in [0usize, 2, 4] {
                let mut data = vec![0.5, -0.5, 1.0, -1.0, 0.25];
                data[at] = 0.0;
                let expected = wave(data.clone(), style);
                data[at] = bad;
                let buffer = wave(data, style);
                // The sample's column and the ones beside it
                let column = 2 * at as u16;
                let empty = column.saturating_sub(1)..=(column + 1).min(8);
                for y in 0..buffer.height() {
                    for x in 0..buffer.width() {
                        let cell = buffer.get(x, y).unwrap();
                        let inside = area.contains(x, y);
                        let want = if inside && empty.contains(&(x - area.x)) {
                            let mut want = if y - area.y == 2 {
                                Cell::new('─').fg(Color::YELLOW)
                            } else {
                                Cell::new(' ')
                            };
                            want.bg = Some(bg);
                            want
                        } else {
                            *expected.get(x, y).unwrap()
                        };
                        assert_eq!(*cell, want, "{style:?} {bad} at {at}: ({x}, {y})");
                    }
                }
            }
        }
    }
}

/// A curve never reads through a non-finite sample: its neighbor columns
/// bend as at the edge of the data, and the sample's segments are empty
/// (#1719)
#[test]
fn test_non_finite_sample_ends_the_curve() {
    for method in [
        Interpolation::CatmullRom,
        Interpolation::Bezier,
        Interpolation::Linear,
    ] {
        for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            let wave = waveline(vec![-1.0, 0.0, bad, 0.0, -1.0]).interpolation(method);
            let rows = super::super::render_rows(&wave, 9, 5);
            // Halfway from -1 to 0 is -0.5 (row 3) for each method: a
            // curve is flat at both ends of the segment
            assert_eq!(
                rows,
                vec![
                    "         ",
                    "         ",
                    "  ●   ●  ",
                    " ●     ● ",
                    "●       ●"
                ],
                "{method:?} {bad}"
            );
        }
    }

    // Step holds the sample before each column: only the sample's column
    // and the one after it are empty
    for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        let wave = waveline(vec![-1.0, 0.0, bad, 0.0, -1.0]).interpolation(Interpolation::Step);
        assert_eq!(
            super::super::render_rows(&wave, 9, 5),
            vec![
                "         ",
                "         ",
                "  ●●  ●● ",
                "         ",
                "●●      ●"
            ],
            "{bad}"
        );
    }
}

/// A NaN or infinite amplitude is ignored: the wave keeps the previous
/// amplitude, so zero samples (where `0 * inf` would be NaN) stay on the
/// baseline row instead of the top one, in every style, cell by cell, at
/// an offset (#1719)
#[test]
fn test_non_finite_amplitude_is_ignored() {
    use super::super::render_at;
    use revue::layout::Rect;
    use revue::widget::data::chart::WaveStyle;
    let area = Rect::new(2, 1, 6, 5);
    let data = vec![0.0, 0.0, 0.5, -1.0, 0.0, 0.0];
    let same = |a: &revue::render::Buffer, b: &revue::render::Buffer, what: &str| {
        for y in 0..a.height() {
            for x in 0..a.width() {
                assert_eq!(a.get(x, y), b.get(x, y), "{what} ({x}, {y})");
            }
        }
    };
    for style in [
        WaveStyle::Line,
        WaveStyle::Filled,
        WaveStyle::Mirrored,
        WaveStyle::Bars,
        WaveStyle::Dots,
        WaveStyle::Smooth,
    ] {
        let one = render_at(&waveline(data.clone()).style(style), area);
        let half = render_at(&waveline(data.clone()).style(style).amplitude(0.5), area);
        for amp in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            let wave = waveline(data.clone()).style(style).amplitude(amp);
            same(&render_at(&wave, area), &one, &format!("{style:?} {amp}"));
            let kept = waveline(data.clone())
                .style(style)
                .amplitude(0.5)
                .amplitude(amp);
            same(
                &render_at(&kept, area),
                &half,
                &format!("{style:?} 0.5 then {amp}"),
            );
        }
    }
    // The zero samples of the line on the baseline row (2), not the top
    let line = render_at(&waveline(data).amplitude(f64::INFINITY), area);
    for x in [2, 3, 6, 7] {
        let column: String = (1..6).map(|y| line.get(x, y).unwrap().symbol).collect();
        assert_eq!(column, "  ●  ", "column {x}");
    }
}
