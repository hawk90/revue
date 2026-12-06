//! Horizontal bars: label, bar and value on each bar's first row; `…` under
//! the last label when bars are left out

use super::BarChart;
use crate::render::Cell;
use crate::style::Color;
use crate::utils::char_width;
use crate::utils::number_fit::format_set;
use crate::utils::unicode::display_width_u16;
use crate::widget::data::chart::chart_render::fit_items;
use crate::widget::traits::RenderContext;

impl BarChart {
    /// Render horizontal bars
    pub(super) fn render_horizontal(&self, ctx: &mut RenderContext) {
        let area = ctx.area;
        if area.width == 0 || area.height == 0 || self.bars.is_empty() {
            return;
        }

        let max_value = self.calculate_max();

        // Calculate label width
        let label_width = self.label_width.unwrap_or_else(|| {
            self.bars
                .iter()
                .map(|b| crate::utils::unicode::display_width_u16(&b.label))
                .max()
                .unwrap_or(0)
                .min(area.width / 3)
        });

        // The value column: a space and the widest value shown in full, at
        // most a third of the area; the values are one column of numbers,
        // formatted together and never cut (#1659)
        let (value_width, value_labels) = if self.show_values {
            let values: Vec<f64> = self.bars.iter().map(|b| b.value).collect();
            let widest = format_set(&values, usize::MAX, None)
                .iter()
                .map(|label| display_width_u16(label))
                .max()
                .unwrap_or(0);
            let columns = widest.min((area.width / 3).saturating_sub(1));
            let labels = format_set(&values, usize::from(columns), None);
            (columns.saturating_add(1), labels)
        } else {
            (0, Vec::new())
        };
        let bar_area_width = area
            .width
            .saturating_sub(label_width.saturating_add(2).saturating_add(value_width));

        // A bar is drawn when its first row fits; bars that do not fit are
        // left out, and `…` in the label column takes the first row of the
        // first one's slot
        let slot = self.bar_width.saturating_add(self.gap);
        let (shown, marker) = fit_items(self.bars.len(), slot, 1, area.height);

        let mut y = 0u16;
        for (n, bar) in self.bars.iter().take(shown).enumerate() {
            // Calculate bar length (use absolute value for rendering)
            let bar_length = if max_value > 0.0 {
                ((bar.value.abs() / max_value) * bar_area_width as f64) as u16
            } else {
                0
            };

            // A bar's own color wins; otherwise the stylesheet, then the chart's.
            let color = bar
                .color
                .or(self.fg)
                .unwrap_or_else(|| ctx.css_color(Color::CYAN));

            // Render for each row of bar_width
            for row in 0..self.bar_width {
                if y.saturating_add(row) >= area.height {
                    break;
                }

                // Draw label (only on first row)
                if row == 0 {
                    let label_dw = crate::utils::display_width(&bar.label);
                    // The label column, as much of it as is in the area
                    let slot = usize::from(label_width.min(area.width));
                    let label: String = if label_dw > slot {
                        // A name, cut with `…` (#1692)
                        crate::utils::unicode::truncate_with_ellipsis(&bar.label, slot)
                    } else {
                        crate::utils::unicode::right_align_to_width(
                            &bar.label,
                            label_width as usize,
                        )
                    };

                    let mut dx: u16 = 0;
                    for ch in label.chars() {
                        if dx < area.width {
                            ctx.set(dx, y, Cell::new(ch));
                        }
                        dx += char_width(ch) as u16;
                    }
                }

                // Draw bar
                let bar_start = label_width.saturating_add(1);
                for i in 0..bar_length.min(area.width.saturating_sub(bar_start)) {
                    if bar_start + i < area.width {
                        let mut cell = Cell::new('█');
                        cell.fg = Some(color);
                        ctx.set(bar_start + i, y + row, cell);
                    }
                }

                // Draw value (only on first row)
                if let (0, Some(label)) = (row, value_labels.get(n)) {
                    let value_str = format!(" {label}");
                    let value_x = bar_start.saturating_add(bar_length);
                    let mut dx: u16 = 0;
                    for ch in value_str.chars() {
                        if value_x.saturating_add(dx) < area.width {
                            ctx.set(value_x + dx, y, Cell::new(ch));
                        }
                        dx += char_width(ch) as u16;
                    }
                }
            }

            y = y.saturating_add(slot);
        }

        // Right-aligned like the labels
        if let Some(marker_y) = marker {
            let marker_x = label_width.saturating_sub(1).min(area.width - 1);
            ctx.set(marker_x, marker_y, Cell::new('…'));
        }
    }
}
