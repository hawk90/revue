//! Chart axes: tick labels, grid lines and axis titles

use super::render::PlotLayout;
use super::scale::Bounds;
use super::Chart;
use crate::render::Cell;
use crate::style::Color;
use crate::utils::char_width;
use crate::utils::unicode::display_width_u16;
use crate::widget::data::chart::chart_common::plot::Tick;
use crate::widget::data::chart::chart_common::AxisFormat;
use crate::widget::data::chart::chart_render::{put_label, render_x_tick_labels};
use crate::widget::traits::RenderContext;

impl Chart {
    /// Format axis label
    fn format_label(&self, value: f64, format: &AxisFormat) -> String {
        match format {
            AxisFormat::Auto => {
                if value.abs() >= 1000.0 || (value != 0.0 && value.abs() < 0.01) {
                    format!("{:.1e}", value)
                } else if value.fract() == 0.0 {
                    format!("{:.0}", value)
                } else {
                    format!("{:.2}", value)
                }
            }
            AxisFormat::Integer => format!("{:.0}", value),
            AxisFormat::Fixed(decimals) => format!("{:.1$}", value, *decimals),
            AxisFormat::Percent => format!("{:.0}%", value * 100.0),
            AxisFormat::Custom(fmt) => fmt.replace("{}", &value.to_string()),
        }
    }

    /// The Y ticks labeled on a plot of `rows` rows, with their rows up
    /// from the bottom: at most one per row, both ends kept (#1615)
    fn y_ticks(&self, (_, y_range): Bounds, rows: u16) -> Vec<Tick> {
        let format = |v: f64| self.format_label(v, &self.y_axis.format);
        y_range.ticks_with(
            self.y_axis.ticks,
            (rows.saturating_sub(1), 1),
            false,
            format,
        )
    }

    /// The width of the widest Y tick label drawn on a plot of `rows` rows,
    /// in columns
    pub(super) fn y_label_columns(&self, bounds: Bounds, rows: u16) -> u16 {
        self.y_ticks(bounds, rows)
            .iter()
            .map(|tick| display_width_u16(&tick.label))
            .max()
            .unwrap_or(0)
    }

    /// Draw Y axis labels, right-aligned in the label column; a label wider
    /// than the column is cut with `…` (#1606)
    pub(super) fn draw_y_axis(&self, ctx: &mut RenderContext, plot: &PlotLayout, bounds: Bounds) {
        let PlotLayout {
            y_label_width,
            inner_x,
            inner_y,
            inner_w,
            inner_h,
            y_label_x,
            ..
        } = *plot;
        let columns = y_label_width.saturating_sub(1);
        let span = inner_h.saturating_sub(1);
        let style = Cell {
            fg: Some(self.y_axis.color),
            ..Cell::default()
        };
        for tick in self.y_ticks(bounds, inner_h) {
            let y = inner_y + span - tick.cell;
            put_label(ctx, &tick.label, (y_label_x, y), columns, true, style);

            // Draw grid line between the ends
            if self.y_axis.grid && tick.cell > 0 && tick.cell < span {
                for x in inner_x..inner_x + inner_w {
                    let mut cell = Cell::new('┄');
                    cell.fg = Some(Color::rgb(50, 50, 50));
                    ctx.set(x, y, cell);
                }
            }
        }
    }

    /// Draw X axis labels, centered on their ticks, inside the frame
    /// (#990): a label past an end is moved in and one that would run
    /// into the label before it starts one column after it
    pub(super) fn draw_x_axis(&self, ctx: &mut RenderContext, plot: &PlotLayout, bounds: Bounds) {
        let PlotLayout {
            inner_x,
            inner_y,
            inner_w,
            inner_h,
            x_label_y,
            inside,
            ..
        } = *plot;
        let (x_range, _) = bounds;
        let span = inner_w.saturating_sub(1);
        // At most one label per two columns, both ends kept (#1615), and
        // each label is cut with `…` to its slot, the columns between two
        // labeled ticks less one, so neighbors never overwrite each other
        // (#1606)
        let format = |v: f64| self.format_label(v, &self.x_axis.format);
        let ticks = x_range.ticks_with(self.x_axis.ticks, (span, 2), false, format);
        let style = Cell {
            fg: Some(self.x_axis.color),
            ..Cell::default()
        };
        let bounds = (inside.x, inside.x.saturating_add(inside.width));
        render_x_tick_labels(
            ctx,
            (inner_x, span),
            &ticks,
            (x_label_y, bounds),
            style,
            None,
        );

        // Draw grid lines between the ends
        if self.x_axis.grid {
            for tick in ticks.iter().filter(|t| t.cell > 0 && t.cell < span) {
                for y in inner_y..inner_y + inner_h {
                    let mut cell = Cell::new('┊');
                    cell.fg = Some(Color::rgb(50, 50, 50));
                    ctx.set(inner_x + tick.cell, y, cell);
                }
            }
        }
    }

    /// Draw axis titles, inside the frame (the border, when there is one)
    pub(super) fn draw_axis_titles(&self, ctx: &mut RenderContext, plot: &PlotLayout) {
        let PlotLayout {
            inner_x,
            inner_y,
            inner_w,
            inner_h,
            y_label_x,
            x_label_y,
            inside,
            ..
        } = *plot;
        let right = inside.x.saturating_add(inside.width);
        let bottom = inside.y.saturating_add(inside.height);
        if let Some(ref title) = self.y_axis.title {
            // Draw vertically on the left (one char per row, so char count governs height)
            let char_count = u16::try_from(title.chars().count()).unwrap_or(u16::MAX);
            let y_start = inner_y + (inner_h.saturating_sub(char_count)) / 2;
            for (y, ch) in (y_start..bottom).zip(title.chars()) {
                let mut cell = Cell::new(ch);
                cell.fg = Some(self.y_axis.color);
                ctx.set(y_label_x, y, cell);
            }
        }

        if let Some(ref title) = self.x_axis.title {
            let x_start = inner_x + (inner_w.saturating_sub(display_width_u16(title))) / 2;
            let y = x_label_y + 1;
            if y < bottom {
                let mut dx: u16 = 0;
                for ch in title.chars() {
                    let x = x_start.saturating_add(dx);
                    if x >= right {
                        break;
                    }
                    let mut cell = Cell::new(ch);
                    cell.fg = Some(self.x_axis.color);
                    ctx.set(x, y, cell);
                    dx = dx.saturating_add(char_width(ch) as u16);
                }
            }
        }
    }
}
