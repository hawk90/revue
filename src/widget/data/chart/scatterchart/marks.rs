//! ScatterChart marks: points, markers and bubbles

use super::ScatterChart;
use crate::layout::Rect;
use crate::render::Cell;
use crate::widget::data::chart::chart_common::plot::AxisRange;
use crate::widget::traits::RenderContext;

impl ScatterChart {
    /// Render data points
    pub(super) fn render_points(
        &self,
        ctx: &mut RenderContext,
        chart_area: Rect,
        bounds: (AxisRange, AxisRange),
    ) {
        for (series_idx, series) in self.series.iter().enumerate() {
            let color = self.series_color(series_idx);
            let marker_char = series.marker.char();

            for (point_idx, &(x, y)) in series.data.iter().enumerate() {
                if !x.is_finite() || !y.is_finite() {
                    continue;
                }

                let (screen_x, screen_y) = self.map_to_screen((x, y), bounds, chart_area);

                // For bubble chart, draw larger markers based on size
                if let Some(ref sizes) = series.sizes {
                    if let Some(&size) = sizes.get(point_idx) {
                        // A square of cells proportional to size, only
                        // its cells inside the chart: a huge size costs no
                        // more than the chart's cells (#1480)
                        let radius = ((size / 100.0).sqrt() * 2.0).max(1.0);
                        let radius = radius.min(f64::from(u16::MAX)) as u32;
                        let clip = |center: u16, start: u16, len: u16| {
                            let first = u32::from(center).saturating_sub(radius / 2);
                            let (start, end) =
                                (u32::from(start), u32::from(start) + u32::from(len));
                            first.max(start)..(first + radius).min(end)
                        };
                        let rows = clip(screen_y, chart_area.y, chart_area.height);
                        for by in rows {
                            for bx in clip(screen_x, chart_area.x, chart_area.width) {
                                let mut cell = Cell::new('●');
                                cell.fg = Some(color);
                                ctx.set(bx as u16, by as u16, cell);
                            }
                        }
                        continue;
                    }
                }

                // Regular marker
                if screen_x >= chart_area.x
                    && screen_x < chart_area.x + chart_area.width
                    && screen_y >= chart_area.y
                    && screen_y < chart_area.y + chart_area.height
                {
                    let mut cell = Cell::new(marker_char);
                    cell.fg = Some(color);
                    ctx.set(screen_x, screen_y, cell);
                }
            }
        }
    }
}
