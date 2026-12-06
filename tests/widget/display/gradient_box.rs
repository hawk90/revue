//! GradientBox widget tests

use revue::layout::Rect;
use revue::render::Buffer;
use revue::style::Color;
use revue::utils::gradient::Gradient;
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
