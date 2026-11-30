//! Histogram statistics overlay: the mean and median lines

use super::Histogram;
use crate::layout::Rect;
use crate::render::Cell;
use crate::style::Color;
use crate::widget::data::chart::chart_stats::{mean, median};
use crate::widget::traits::RenderContext;

impl Histogram {
    /// Render statistics lines
    pub(super) fn render_stats(&self, ctx: &mut RenderContext, chart_area: Rect) {
        if !self.show_stats {
            return;
        }

        let Some(range) = self.bin_range() else {
            return;
        };
        // The column of a value, on the cells of the bars and bin labels
        // (#1627)
        let span = chart_area.width.saturating_sub(1);
        let column = |value: f64| range.cell_within(value, span).map(|c| chart_area.x + c);

        // Draw mean line using shared stats function
        if let Some(x) = mean(&self.data).and_then(column) {
            for y in chart_area.y..chart_area.y + chart_area.height {
                let mut cell = Cell::new('│');
                cell.fg = Some(Color::rgb(224, 108, 117)); // Red
                ctx.set(x, y, cell);
            }
            // Label
            if x + 1 < chart_area.x + chart_area.width {
                let mut cell = Cell::new('μ');
                cell.fg = Some(Color::rgb(224, 108, 117));
                ctx.set(x + 1, chart_area.y, cell);
            }
        }

        // Draw median line using shared stats function
        if let Some(x) = median(&self.data).and_then(column) {
            for y in chart_area.y..chart_area.y + chart_area.height {
                let mut cell = Cell::new('┊');
                cell.fg = Some(Color::rgb(152, 195, 121)); // Green
                ctx.set(x, y, cell);
            }
            // Label
            if x + 1 < chart_area.x + chart_area.width {
                let mut cell = Cell::new('M');
                cell.fg = Some(Color::rgb(152, 195, 121));
                ctx.set(x + 1, chart_area.y, cell);
            }
        }
    }

    /// Render statistics lines for a horizontal histogram: a row across
    /// the plot at the mean and median, labeled at the right end
    pub(super) fn render_stats_horizontal(&self, ctx: &mut RenderContext, chart_area: Rect) {
        if !self.show_stats {
            return;
        }

        let Some(range) = self.bin_range() else {
            return;
        };
        let span = chart_area.height.saturating_sub(1);

        let lines = [
            (mean(&self.data), '─', 'μ', Color::rgb(224, 108, 117)), // Red
            (median(&self.data), '┄', 'M', Color::rgb(152, 195, 121)), // Green
        ];
        for (value, line, label, color) in lines {
            // The row of the value, on the cells of the bars and bin
            // labels (#1627)
            let Some(offset) = value.and_then(|v| range.cell_within(v, span)) else {
                continue;
            };
            let y = chart_area.y + offset;
            for x in chart_area.x..chart_area.x + chart_area.width {
                let mut cell = Cell::new(line);
                cell.fg = Some(color);
                ctx.set(x, y, cell);
            }
            // Label just below the right end of the line
            if y + 1 < chart_area.y + chart_area.height {
                let mut cell = Cell::new(label);
                cell.fg = Some(color);
                ctx.set(chart_area.x + chart_area.width - 1, y + 1, cell);
            }
        }
    }
}
