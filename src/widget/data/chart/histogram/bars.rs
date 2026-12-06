//! Histogram bars, vertical and horizontal

use super::Histogram;
use crate::layout::Rect;
use crate::render::Cell;
use crate::style::Color;
use crate::widget::traits::RenderContext;

impl Histogram {
    /// Render histogram bars
    pub(super) fn render_bars(&self, ctx: &mut RenderContext, chart_area: Rect) {
        let Some(range) = self.bin_range() else {
            return;
        };
        let span = chart_area.width.saturating_sub(1);

        let mut cumulative_sum = 0.0;

        for bin in &self.bins {
            cumulative_sum += bin.frequency;
            let value = self.bin_value(bin, cumulative_sum);

            // The bar's columns, on the cells of the bin labels (#1627)
            let Some((bar_x_start, bar_width)) = self.bin_cells(bin, range, span) else {
                continue;
            };

            let bar_height = self.bar_cells(value, chart_area.height);

            // Draw bar
            for dx in 0..bar_width {
                for dy in 0..bar_height {
                    let x = chart_area.x + bar_x_start + dx;
                    let y = chart_area.y + chart_area.height - 1 - dy;

                    if x < chart_area.x + chart_area.width && y >= chart_area.y {
                        let ch = if dy == bar_height - 1 {
                            '▀'
                        } else if self.bar_border.is_some() && (dx == 0 || dx == bar_width - 1) {
                            '│'
                        } else {
                            '█'
                        };

                        let mut cell = Cell::new(ch);
                        if self.bar_border.is_some() && (dx == 0 || dx == bar_width - 1) {
                            cell.fg = self.bar_border;
                        } else {
                            cell.fg = Some(
                                self.fill_color
                                    .unwrap_or_else(|| ctx.css_color(Color::rgb(97, 175, 239))),
                            );
                        }
                        ctx.set(x, y, cell);
                    }
                }
            }
        }
    }

    /// Render histogram bars horizontally: bins top to bottom, bars growing
    /// to the right
    pub(super) fn render_bars_horizontal(&self, ctx: &mut RenderContext, chart_area: Rect) {
        let Some(range) = self.bin_range() else {
            return;
        };
        let span = chart_area.height.saturating_sub(1);

        let mut cumulative_sum = 0.0;

        for bin in &self.bins {
            cumulative_sum += bin.frequency;
            let value = self.bin_value(bin, cumulative_sum);

            // The bar's rows, on the cells of the bin labels (#1627)
            let Some((bar_y_start, bar_thickness)) = self.bin_cells(bin, range, span) else {
                continue;
            };

            let bar_length = self.bar_cells(value, chart_area.width);

            // Draw bar
            for dy in 0..bar_thickness {
                for dx in 0..bar_length {
                    let x = chart_area.x + dx;
                    let y = chart_area.y + bar_y_start + dy;

                    if y < chart_area.y + chart_area.height {
                        let is_border =
                            self.bar_border.is_some() && (dy == 0 || dy == bar_thickness - 1);
                        let ch = if dx == bar_length - 1 {
                            '▌'
                        } else if is_border {
                            '─'
                        } else {
                            '█'
                        };

                        let mut cell = Cell::new(ch);
                        if is_border {
                            cell.fg = self.bar_border;
                        } else {
                            cell.fg = Some(
                                self.fill_color
                                    .unwrap_or_else(|| ctx.css_color(Color::rgb(97, 175, 239))),
                            );
                        }
                        ctx.set(x, y, cell);
                    }
                }
            }
        }
    }
}
