//! Time markers: a line or a point at a timestamp, with its label under the plot

use super::types::MarkerStyle;
use super::view::Plot;
use super::TimeSeries;
use crate::render::Cell;
use crate::utils::{char_width, display_width};
use crate::widget::traits::RenderContext;

impl TimeSeries {
    /// Every marker inside the time range
    pub(super) fn draw_markers(&self, ctx: &mut RenderContext, plot: &Plot) {
        let area = ctx.area;
        let rect = plot.rect;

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
                    let half = u16::try_from(display_width(&marker.label) / 2).unwrap_or(u16::MAX);
                    let label_x = x.saturating_sub(half);
                    let mut dx: u16 = 0;
                    for ch in marker.label.chars() {
                        let lx = label_x.saturating_add(dx);
                        if lx >= area.width {
                            break;
                        }
                        let mut cell = Cell::new(ch);
                        cell.fg = Some(marker.color);
                        cell.bg = self.bg_color;
                        ctx.set(lx, rect.y + rect.height + 1, cell);
                        dx = dx.saturating_add(char_width(ch) as u16);
                    }
                }
            }
        }
    }
}
