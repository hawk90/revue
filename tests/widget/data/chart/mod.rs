//! Chart widget tests (src/widget/data/chart)

use revue::layout::Rect;
use revue::render::Buffer;
use revue::widget::traits::RenderContext;
use revue::widget::View;

mod barchart;
mod boxplot;
mod candlechart;
mod chart_common;
mod chart_render;
mod chart_stats;
mod heatmap;
mod helper;
mod histogram;
mod piechart;
mod scatterchart;
mod sparkline;
mod timeseries;
mod types;
mod waveline;

pub use crate::traits::placement::{assert_same_when_offset, assert_zero_areas_draw_nothing};

/// Render `view` into a fresh `width` x `height` buffer.
pub fn render(view: &impl View, width: u16, height: u16) -> Buffer {
    let mut buffer = Buffer::new(width, height);
    let area = Rect::new(0, 0, width, height);
    let mut ctx = RenderContext::new(&mut buffer, area);
    view.render(&mut ctx);
    buffer
}

/// Render `view` into `area` of a buffer that leaves two blank columns and
/// rows past the area's right and bottom edges.
pub fn render_at(view: &impl View, area: Rect) -> Buffer {
    let mut buffer = Buffer::new(area.x + area.width + 2, area.y + area.height + 2);
    let mut ctx = RenderContext::new(&mut buffer, area);
    view.render(&mut ctx);
    buffer
}

/// Each row of `buffer` as text.
pub fn rows(buffer: &Buffer) -> Vec<String> {
    (0..buffer.height())
        .map(|y| {
            (0..buffer.width())
                .map(|x| buffer.get(x, y).map(|c| c.symbol).unwrap_or(' '))
                .collect()
        })
        .collect()
}

/// Render `view` and return each row as text.
pub fn render_rows(view: &impl View, width: u16, height: u16) -> Vec<String> {
    rows(&render(view, width, height))
}

/// Number of cells in `buffer` showing `ch`.
pub fn count_char(buffer: &Buffer, ch: char) -> usize {
    rows(buffer)
        .iter()
        .map(|r| r.chars().filter(|&c| c == ch).count())
        .sum()
}

/// The grid color the style tests give their grids, unlike any mark's
pub const GRID_COLOR: revue::style::Color = revue::style::Color::rgb(1, 2, 3);

/// Check that a chart draws its grid in every `GridStyle` (#1720):
/// `chart(style)` with a `GRID_COLOR` grid drawn into `area` of a buffer
/// with blank cells around it is, cell by cell, the solid one with each
/// grid `─` drawn as the style's horizontal glyph and each `│` as its
/// vertical one, the `├` and `┴` tick marks and every other cell kept.
/// Returns how many cells of each line the solid grid has, so a caller
/// can check that both kinds were drawn.
pub fn assert_grid_in_every_style<V: View>(
    chart: impl Fn(revue::widget::data::chart::GridStyle) -> V,
    area: Rect,
) -> (usize, usize) {
    use revue::widget::data::chart::GridStyle;
    let solid = render_at(&chart(GridStyle::Solid), area);
    assert_grid_restyled(&solid, chart, area, (GRID_COLOR, '─', '│'))
}

/// Check that `chart(style)` drawn into `area` (as `render_at` does) is,
/// cell by cell, `base` with each `color` cell showing `across` drawn as
/// the style's horizontal grid glyph (`─`, `╌`, `·`) and each showing
/// `upright` as its vertical one (`│`, `╎`, `·`), every other cell kept
/// (#1720). Returns how many cells of each `base` has.
pub fn assert_grid_restyled<V: View>(
    base: &Buffer,
    chart: impl Fn(revue::widget::data::chart::GridStyle) -> V,
    area: Rect,
    (color, across, upright): (revue::style::Color, char, char),
) -> (usize, usize) {
    use revue::widget::data::chart::GridStyle;
    let is_grid =
        |cell: &revue::render::Cell, ch: char| cell.fg == Some(color) && cell.symbol == ch;
    let count = |ch: char| {
        (0..base.height())
            .flat_map(|y| (0..base.width()).map(move |x| (x, y)))
            .filter(|&(x, y)| is_grid(base.get(x, y).unwrap(), ch))
            .count()
    };
    for (style, to_across, to_upright) in [
        (GridStyle::Solid, '─', '│'),
        (GridStyle::Dashed, '╌', '╎'),
        (GridStyle::Dotted, '·', '·'),
    ] {
        let buffer = render_at(&chart(style), area);
        for y in 0..base.height() {
            for x in 0..base.width() {
                let mut want = *base.get(x, y).unwrap();
                if is_grid(&want, across) {
                    want.symbol = to_across;
                } else if is_grid(&want, upright) {
                    want.symbol = to_upright;
                }
                assert_eq!(*buffer.get(x, y).unwrap(), want, "{style:?} ({x}, {y})");
            }
        }
    }
    (count(across), count(upright))
}
