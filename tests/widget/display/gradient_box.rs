//! GradientBox widget tests

use revue::layout::Rect;
use revue::render::Buffer;
use revue::style::Color;
use revue::utils::gradient::{Gradient, GradientDirection};
use revue::widget::traits::{RenderContext, View};
use revue::widget::GradientBox;

/// Render `view` into a `buf_w` x `buf_h` buffer at `area`.
fn render(view: &GradientBox, buf_w: u16, buf_h: u16, area: Rect) -> Buffer {
    let mut buffer = Buffer::new(buf_w, buf_h);
    view.render(&mut RenderContext::new(&mut buffer, area));
    buffer
}

/// (symbol, fg, bg) of the cell at (x, y)
fn cell(buffer: &Buffer, x: u16, y: u16) -> (char, Option<Color>, Option<Color>) {
    let c = buffer.get(x, y).unwrap();
    (c.symbol, c.fg, c.bg)
}

/// Black or white, whichever reads on `bg` (the GradientBox contrast rule)
fn contrast(bg: Color) -> Color {
    let luminance = (bg.r as f32 * 0.299 + bg.g as f32 * 0.587 + bg.b as f32 * 0.114) / 255.0;
    if luminance > 0.5 {
        Color::BLACK
    } else {
        Color::WHITE
    }
}

#[test]
fn default_fill_shows_the_gradient_in_every_cell() {
    // The default fill is the full block: it is drawn in the gradient color
    // over the gradient background, so the gradient shows (#1736).
    let colors = Gradient::linear(Color::BLUE, Color::RED).colors(4);
    let g = GradientBox::horizontal(Color::BLUE, Color::RED, 4, 2);
    // At an offset, with a spare column and row around the box
    let buffer = render(&g, 7, 4, Rect::new(2, 1, 4, 2));
    for y in 0..4u16 {
        for x in 0..7u16 {
            let inside = (2..6).contains(&x) && (1..3).contains(&y);
            let expected = if inside {
                let color = colors[usize::from(x - 2)];
                ('█', Some(color), Some(color))
            } else {
                (' ', None, None)
            };
            assert_eq!(cell(&buffer, x, y), expected, "cell ({x}, {y})");
        }
    }
    // The ends really differ: a solid block would be one color
    assert_ne!(colors[0], colors[3]);
}

#[test]
fn default_fill_shows_a_vertical_gradient() {
    let colors = Gradient::linear(Color::BLACK, Color::WHITE).colors(3);
    let g = GradientBox::vertical(Color::BLACK, Color::WHITE, 2, 3);
    let buffer = render(&g, 2, 3, Rect::new(0, 0, 2, 3));
    for y in 0..3u16 {
        for x in 0..2u16 {
            let color = colors[usize::from(y)];
            assert_eq!(
                cell(&buffer, x, y),
                ('█', Some(color), Some(color)),
                "cell ({x}, {y})"
            );
        }
    }
}

#[test]
fn default_fill_shows_a_diagonal_gradient() {
    let gradient = Gradient::linear(Color::GREEN, Color::BLUE);
    let g = GradientBox::diagonal(Color::GREEN, Color::BLUE, 3, 2);
    let buffer = render(&g, 3, 2, Rect::new(0, 0, 3, 2));
    for y in 0..2u16 {
        for x in 0..3u16 {
            let color = gradient.at((f32::from(x) / 3.0 + f32::from(y) / 2.0) / 2.0);
            assert_eq!(
                cell(&buffer, x, y),
                ('█', Some(color), Some(color)),
                "cell ({x}, {y})"
            );
        }
    }
}

#[test]
fn default_fill_shows_an_animated_gradient() {
    let gradient = Gradient::linear(Color::BLUE, Color::RED);
    let g = GradientBox::horizontal(Color::BLUE, Color::RED, 4, 1)
        .animate(true)
        .offset(0.5);
    let buffer = render(&g, 4, 1, Rect::new(0, 0, 4, 1));
    for x in 0..4u16 {
        let color = gradient.at((f32::from(x) / 4.0 + 0.5) % 1.0);
        assert_eq!(
            cell(&buffer, x, 0),
            ('█', Some(color), Some(color)),
            "cell {x}"
        );
    }
}

#[test]
fn a_shade_fill_keeps_the_gradient_behind_a_contrast_glyph() {
    let colors = Gradient::linear(Color::BLACK, Color::WHITE).colors(4);
    let g = GradientBox::horizontal(Color::BLACK, Color::WHITE, 4, 1).fill_char('░');
    let buffer = render(&g, 4, 1, Rect::new(0, 0, 4, 1));
    for x in 0..4u16 {
        let bg = colors[usize::from(x)];
        assert_eq!(
            cell(&buffer, x, 0),
            ('░', Some(contrast(bg)), Some(bg)),
            "cell {x}"
        );
    }
    // Both contrast colors show up across a black-to-white gradient
    assert_eq!(cell(&buffer, 0, 0).1, Some(Color::WHITE));
    assert_eq!(cell(&buffer, 3, 0).1, Some(Color::BLACK));
}

#[test]
fn a_diagonal_shade_fill_keeps_the_gradient() {
    let gradient = Gradient::linear(Color::BLACK, Color::WHITE);
    let g = GradientBox::diagonal(Color::BLACK, Color::WHITE, 2, 2).fill_char('▒');
    let buffer = render(&g, 2, 2, Rect::new(0, 0, 2, 2));
    for y in 0..2u16 {
        for x in 0..2u16 {
            let bg = gradient.at((f32::from(x) / 2.0 + f32::from(y) / 2.0) / 2.0);
            assert_eq!(
                cell(&buffer, x, y),
                ('▒', Some(contrast(bg)), Some(bg)),
                "cell ({x}, {y})"
            );
        }
    }
}

#[test]
fn a_space_fill_is_the_bare_gradient() {
    let colors = Gradient::linear(Color::BLUE, Color::RED).colors(3);
    let g = GradientBox::horizontal(Color::BLUE, Color::RED, 3, 1).fill_char(' ');
    let buffer = render(&g, 3, 1, Rect::new(0, 0, 3, 1));
    for x in 0..3u16 {
        assert_eq!(
            cell(&buffer, x, 0),
            (' ', None, Some(colors[usize::from(x)])),
            "cell {x}"
        );
    }
}

#[test]
fn a_box_wider_than_its_area_is_cut_at_the_last_column() {
    // 6 wide in a 3-wide area: the gradient spans the 3 drawn columns
    let colors = Gradient::linear(Color::BLUE, Color::RED).colors(3);
    let g = GradientBox::horizontal(Color::BLUE, Color::RED, 6, 1);
    let buffer = render(&g, 5, 1, Rect::new(1, 0, 3, 1));
    assert_eq!(cell(&buffer, 0, 0), (' ', None, None));
    for x in 0..3u16 {
        let color = colors[usize::from(x)];
        assert_eq!(
            cell(&buffer, x + 1, 0),
            ('█', Some(color), Some(color)),
            "cell {x}"
        );
    }
    assert_eq!(cell(&buffer, 4, 0), (' ', None, None));
}

/// The background of every cell in a `w` x `h` buffer, row by row
fn bgs(buffer: &Buffer, w: u16, h: u16) -> Vec<Vec<Option<Color>>> {
    (0..h)
        .map(|y| (0..w).map(|x| buffer.get(x, y).unwrap().bg).collect())
        .collect()
}

/// A `w` x `h` blue-to-red box drawn in `direction` with a space fill
fn directed(direction: GradientDirection, w: u16, h: u16) -> GradientBox {
    GradientBox::new(w, h)
        .gradient(Gradient::linear(Color::BLUE, Color::RED))
        .direction(direction)
        .fill_char(' ')
}

#[test]
fn to_left_draws_the_mirror_of_to_right() {
    // #1751: ToLeft drew the same as ToRight
    let colors = Gradient::linear(Color::BLUE, Color::RED).colors(4);
    let g = GradientBox::new(4, 2)
        .gradient(Gradient::linear(Color::BLUE, Color::RED))
        .direction(GradientDirection::ToLeft);
    // At an offset, with a spare column and row around the box
    let buffer = render(&g, 6, 3, Rect::new(1, 1, 4, 2));
    for y in 0..3u16 {
        for x in 0..6u16 {
            let inside = (1..5).contains(&x) && (1..3).contains(&y);
            let expected = if inside {
                let color = colors[usize::from(4 - x)];
                ('█', Some(color), Some(color))
            } else {
                (' ', None, None)
            };
            assert_eq!(cell(&buffer, x, y), expected, "cell ({x}, {y})");
        }
    }
    // The first column is the end color, the last the start color
    assert_eq!(cell(&buffer, 1, 1).2, Some(Color::RED));
    assert_eq!(cell(&buffer, 4, 1).2, Some(Color::BLUE));
}

#[test]
fn to_top_draws_the_mirror_of_to_bottom() {
    let colors = Gradient::linear(Color::BLUE, Color::RED).colors(3);
    let buffer = render(
        &directed(GradientDirection::ToTop, 2, 3),
        2,
        3,
        Rect::new(0, 0, 2, 3),
    );
    for y in 0..3u16 {
        for x in 0..2u16 {
            assert_eq!(
                cell(&buffer, x, y),
                (' ', None, Some(colors[usize::from(2 - y)])),
                "cell ({x}, {y})"
            );
        }
    }
}

#[test]
fn reversed_directions_in_one_column_or_row_are_the_middle_color() {
    // One column: both ends meet in the middle, whichever way it runs
    let middle = Some(Gradient::linear(Color::BLUE, Color::RED).at(0.5));
    for direction in [GradientDirection::ToLeft, GradientDirection::ToRight] {
        let buffer = render(&directed(direction, 1, 2), 1, 2, Rect::new(0, 0, 1, 2));
        assert_eq!(
            bgs(&buffer, 1, 2),
            vec![vec![middle], vec![middle]],
            "{direction:?}"
        );
    }
    for direction in [GradientDirection::ToTop, GradientDirection::ToBottom] {
        let buffer = render(&directed(direction, 2, 1), 2, 1, Rect::new(0, 0, 2, 1));
        assert_eq!(
            bgs(&buffer, 2, 1),
            vec![vec![middle, middle]],
            "{direction:?}"
        );
    }
}

#[test]
fn to_top_right_draws_the_mirror_of_to_bottom_right() {
    // #1751: ToTopRight drew the same as ToBottomRight
    let (w, h) = (3u16, 2u16);
    let down = render(
        &directed(GradientDirection::ToBottomRight, w, h),
        w,
        h,
        Rect::new(0, 0, w, h),
    );
    let up = render(
        &directed(GradientDirection::ToTopRight, w, h),
        w,
        h,
        Rect::new(0, 0, w, h),
    );
    let gradient = Gradient::linear(Color::BLUE, Color::RED);
    for y in 0..h {
        for x in 0..w {
            // The bottom-left cell starts the gradient
            let t = (f32::from(x) / 3.0 + f32::from(h - 1 - y) / 2.0) / 2.0;
            assert_eq!(
                cell(&up, x, y),
                (' ', None, Some(gradient.at(t))),
                "cell ({x}, {y})"
            );
            assert_eq!(
                cell(&up, x, y),
                cell(&down, x, h - 1 - y),
                "mirror of ({x}, {y})"
            );
        }
    }
    assert_ne!(cell(&up, 0, 0), cell(&down, 0, 0));
}

#[test]
fn an_angle_projects_each_cell_onto_its_line() {
    // #1751: Angle(_) drew the ToBottomRight diagonal whatever the angle
    let gradient = Gradient::linear(Color::BLUE, Color::RED);
    let (w, h) = (4u16, 3u16);
    for deg in [0.0f32, 90.0, 180.0, 30.0] {
        let buffer = render(
            &directed(GradientDirection::Angle(deg), w, h),
            w,
            h,
            Rect::new(0, 0, w, h),
        );
        let (cos, sin) = (deg.to_radians().cos(), deg.to_radians().sin());
        for y in 0..h {
            for x in 0..w {
                let nx = f32::from(x) / 3.0;
                let ny = f32::from(y) / 2.0;
                let t = ((nx - 0.5) * cos + (ny - 0.5) * sin + 0.5).clamp(0.0, 1.0);
                assert_eq!(
                    cell(&buffer, x, y),
                    (' ', None, Some(gradient.at(t))),
                    "{deg} deg, cell ({x}, {y})"
                );
            }
        }
    }
}

#[test]
fn angle_zero_and_ninety_match_to_right_and_to_bottom() {
    let (w, h) = (4u16, 3u16);
    let area = Rect::new(0, 0, w, h);
    let pairs = [
        (0.0, GradientDirection::ToRight),
        (90.0, GradientDirection::ToBottom),
    ];
    for (deg, direction) in pairs {
        let angled = render(&directed(GradientDirection::Angle(deg), w, h), w, h, area);
        let named = render(&directed(direction, w, h), w, h, area);
        // Same color per cell, up to float rounding in the projection
        for y in 0..h {
            for x in 0..w {
                let a = cell(&angled, x, y).2.unwrap();
                let b = cell(&named, x, y).2.unwrap();
                let close = |p: u8, q: u8| p.abs_diff(q) <= 1;
                assert!(
                    close(a.r, b.r) && close(a.g, b.g) && close(a.b, b.b),
                    "{deg} deg vs {direction:?}, cell ({x}, {y}): {a:?} vs {b:?}"
                );
            }
        }
    }
}

#[test]
fn an_animated_to_left_moves_the_mirror_of_to_right() {
    let gradient = Gradient::linear(Color::BLUE, Color::RED);
    let g = directed(GradientDirection::ToLeft, 4, 1)
        .animate(true)
        .offset(0.25);
    let buffer = render(&g, 4, 1, Rect::new(0, 0, 4, 1));
    for x in 0..4u16 {
        let t = (f32::from(3 - x) / 4.0 + 0.25) % 1.0;
        assert_eq!(
            cell(&buffer, x, 0),
            (' ', None, Some(gradient.at(t))),
            "cell {x}"
        );
    }
}

#[test]
fn an_animated_to_top_and_to_top_right_move_their_mirrors() {
    let gradient = Gradient::linear(Color::BLUE, Color::RED);
    let up = render(
        &directed(GradientDirection::ToTop, 1, 4)
            .animate(true)
            .offset(0.5),
        1,
        4,
        Rect::new(0, 0, 1, 4),
    );
    for y in 0..4u16 {
        let t = (f32::from(3 - y) / 4.0 + 0.5) % 1.0;
        assert_eq!(
            cell(&up, 0, y),
            (' ', None, Some(gradient.at(t))),
            "ToTop row {y}"
        );
    }
    let diagonal = render(
        &directed(GradientDirection::ToTopRight, 2, 2)
            .animate(true)
            .offset(0.5),
        2,
        2,
        Rect::new(0, 0, 2, 2),
    );
    for y in 0..2u16 {
        for x in 0..2u16 {
            let t = ((f32::from(x) / 2.0 + f32::from(1 - y) / 2.0) / 2.0 + 0.5) % 1.0;
            assert_eq!(
                cell(&diagonal, x, y),
                (' ', None, Some(gradient.at(t))),
                "ToTopRight cell ({x}, {y})"
            );
        }
    }
}

#[test]
fn a_shade_fill_contrast_follows_the_drawn_direction() {
    // ToLeft on black-to-white: the white end is on the left, so the
    // glyph there is black, and it is judged on the drawn background
    let colors = Gradient::linear(Color::BLACK, Color::WHITE).colors(4);
    let g = GradientBox::new(4, 1)
        .gradient(Gradient::linear(Color::BLACK, Color::WHITE))
        .direction(GradientDirection::ToLeft)
        .fill_char('░');
    let buffer = render(&g, 4, 1, Rect::new(0, 0, 4, 1));
    for x in 0..4u16 {
        let bg = colors[usize::from(3 - x)];
        assert_eq!(
            cell(&buffer, x, 0),
            ('░', Some(contrast(bg)), Some(bg)),
            "cell {x}"
        );
    }
    assert_eq!(cell(&buffer, 0, 0).1, Some(Color::BLACK));
    assert_eq!(cell(&buffer, 3, 0).1, Some(Color::WHITE));
}

#[test]
fn a_shade_fill_contrast_uses_the_drawn_color_not_a_nearby_one() {
    // #1751 minor: the background spread the gradient over first..last
    // column while the contrast was judged at x / width. On a 3-wide
    // dark-gray-to-white box the middle cell is drawn at t = 0.5 (light
    // enough for a black glyph) but was judged at t = 1/3 (white glyph).
    let dark = Color::rgb(26, 26, 26);
    let gradient = Gradient::linear(dark, Color::WHITE);
    assert_eq!(contrast(gradient.at(1.0 / 3.0)), Color::WHITE);
    assert_eq!(contrast(gradient.at(0.5)), Color::BLACK);
    let g = GradientBox::horizontal(dark, Color::WHITE, 3, 1).fill_char('▒');
    let buffer = render(&g, 3, 1, Rect::new(0, 0, 3, 1));
    for x in 0..3u16 {
        let bg = gradient.at(f32::from(x) / 2.0);
        assert_eq!(
            cell(&buffer, x, 0),
            ('▒', Some(contrast(bg)), Some(bg)),
            "cell {x}"
        );
    }
    assert_eq!(cell(&buffer, 1, 0).1, Some(Color::BLACK));
}
