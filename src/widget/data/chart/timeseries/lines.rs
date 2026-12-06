//! The series: points, the lines between them (solid, dashed, dotted or
//! stepped) and the filled area under them

use super::types::{TimeLineStyle, TimeSeriesData};
use super::view::Plot;
use super::TimeSeries;
use crate::render::Cell;
use crate::widget::traits::RenderContext;

impl TimeSeries {
    /// Render data series in three passes: every series' fill, then every
    /// line, then every point, so no fill covers a line and no line a
    /// point (#1674)
    pub(super) fn render_series(&self, ctx: &mut RenderContext, plot: &Plot) {
        // Each series' points in the time range with a finite value, on
        // the cells of the shared scale
        let screen: Vec<(&TimeSeriesData, Vec<(u16, u16)>)> = self
            .series
            .iter()
            .map(|series| {
                let points = series
                    .points
                    .iter()
                    .filter(|p| plot.contains(p.timestamp) && p.value.is_finite())
                    .map(|p| (plot.column(p.timestamp), plot.row(p.value)))
                    .collect();
                (series, points)
            })
            .collect();

        // The fills under every line (#996, #1674)
        for (series, points) in &screen {
            if series.fill {
                for w in points.windows(2) {
                    self.fill_area(ctx, w[0], w[1], plot.bottom(), series);
                }
            }
        }

        // Then every line, and every point last, so no line covers
        // another series' point (as Chart draws its marks)
        for (series, points) in &screen {
            for w in points.windows(2) {
                let ((x1, y1), (x2, y2)) = (w[0], w[1]);
                match series.line_style {
                    TimeLineStyle::Step => {
                        self.draw_step_line(ctx, x1, y1, x2, y2, series.color);
                    }
                    _ => {
                        self.draw_line(ctx, x1, y1, x2, y2, series);
                    }
                }
            }
        }
        for (series, points) in &screen {
            for &point in points {
                self.put_glyph(ctx, point, '●', series.color);
            }
        }
    }

    /// Draw a step line between two points
    fn draw_step_line(
        &self,
        ctx: &mut RenderContext,
        x1: u16,
        y1: u16,
        x2: u16,
        y2: u16,
        color: crate::style::Color,
    ) {
        for x in x1..=x2 {
            self.put_glyph(ctx, (x, y1), '─', color);
        }
        let (start_y, end_y) = if y1 <= y2 { (y1, y2) } else { (y2, y1) };
        for y in start_y..=end_y {
            self.put_glyph(ctx, (x2, y), '│', color);
        }
    }

    /// Draw a line between two points using Bresenham's algorithm
    fn draw_line(
        &self,
        ctx: &mut RenderContext,
        x1: u16,
        y1: u16,
        x2: u16,
        y2: u16,
        series: &TimeSeriesData,
    ) {
        let dx = (x2 as i32 - x1 as i32).abs();
        let dy = (y2 as i32 - y1 as i32).abs();
        let sx = if x1 < x2 { 1i32 } else { -1i32 };
        let sy = if y1 < y2 { 1i32 } else { -1i32 };
        let mut err = dx - dy;
        let mut x = x1 as i32;
        let mut y = y1 as i32;
        let mut step = 0;

        loop {
            let ch = match series.line_style {
                TimeLineStyle::Solid => {
                    if dx > dy {
                        '─'
                    } else {
                        '│'
                    }
                }
                TimeLineStyle::Dashed => {
                    if step % 2 == 0 {
                        if dx > dy {
                            '╌'
                        } else {
                            '╎'
                        }
                    } else {
                        ' '
                    }
                }
                TimeLineStyle::Dotted => {
                    if step % 2 == 0 {
                        '·'
                    } else {
                        ' '
                    }
                }
                TimeLineStyle::Step => '─',
            };

            if ch != ' ' {
                self.put_glyph(ctx, (x as u16, y as u16), ch, series.color);
            }

            if x == x2 as i32 && y == y2 as i32 {
                break;
            }

            let e2 = 2 * err;
            if e2 > -dy {
                err -= dy;
                x += sx;
            }
            if e2 < dx {
                err += dx;
                y += sy;
            }
            step += 1;
        }
    }

    /// Fill the area under the line from `(x1, y1)` to `(x2, y2)`, down to
    /// the bottom row of the plot. Each column starts at or below the row
    /// the line is drawn on there, so the line drawn after it sits on top:
    /// a straight line's row rounded down the screen, and a step's flat
    /// part, rising at `x2` (#996).
    fn fill_area(
        &self,
        ctx: &mut RenderContext,
        (x1, y1): (u16, u16),
        (x2, y2): (u16, u16),
        bottom_y: u16,
        series: &TimeSeriesData,
    ) {
        let color = series.color;
        let fill_color = crate::style::Color::rgb(
            (color.r as u16 * 3 / 10) as u8,
            (color.g as u16 * 3 / 10) as u8,
            (color.b as u16 * 3 / 10) as u8,
        );
        for x in x1..=x2 {
            let y_at_x = match series.line_style {
                TimeLineStyle::Step if x == x2 => y1.min(y2),
                TimeLineStyle::Step => y1,
                _ if x2 != x1 => {
                    let t = (x - x1) as f64 / (x2 - x1) as f64;
                    (y1 as f64 + t * (y2 as f64 - y1 as f64)).ceil() as u16
                }
                _ => y1,
            };
            for y in y_at_x..=bottom_y {
                let mut cell = Cell::new(' ');
                cell.bg = Some(fill_color);
                ctx.set(x, y, cell);
            }
        }
    }
}
