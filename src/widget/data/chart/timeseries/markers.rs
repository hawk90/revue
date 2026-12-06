//! Time markers: a line or a point at a timestamp, with its label under the plot

use super::types::MarkerStyle;
use super::view::Plot;
use super::TimeSeries;
use crate::render::Cell;
use crate::widget::data::chart::chart_render::put_x_labels;
use crate::widget::traits::RenderContext;

impl TimeSeries {
    /// Every marker inside the time range, and the labels of those with
    /// one on `label_row`, the frame's row under the time labels: each
    /// centered on its marker's column, kept inside the area and cut with
    /// `…` where it would run into the label before it
    pub(super) fn draw_markers(
        &self,
        ctx: &mut RenderContext,
        plot: &Plot,
        label_row: Option<u16>,
    ) {
        let area = ctx.area;
        let rect = plot.rect;
        let mut labels: Vec<(u16, String, Cell)> = Vec::new();

        for marker in &self.markers {
            // A single instant has no width to place a marker on
            if plot.contains(marker.timestamp) && plot.time_range() > 0 {
                let x = plot.column(marker.timestamp);

                match marker.style {
                    MarkerStyle::Line => {
                        for y in rect.y..rect.y + rect.height {
                            self.put_glyph(ctx, (x, y), '│', marker.color);
                        }
                    }
                    MarkerStyle::Point | MarkerStyle::Region => {
                        self.put_glyph(ctx, (x, rect.y), '▼', marker.color);
                    }
                }

                if !marker.label.is_empty() {
                    let style = Cell {
                        fg: Some(marker.color),
                        bg: self.bg_color,
                        ..Cell::default()
                    };
                    labels.push((x, marker.label.clone(), style));
                }
            }
        }

        if let Some(row) = label_row {
            labels.sort_by_key(|&(x, _, _)| x);
            put_x_labels(ctx, labels, (row, (0, area.width)), area.width, None);
        }
    }
}
