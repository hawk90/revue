//! Box plot axis labels: values and group names, for both orientations

use super::render::BoxPlotRender;
use crate::layout::Rect;
use crate::render::Cell;
use crate::style::Color;
use crate::utils::char_width;
use crate::utils::unicode::truncate_with_ellipsis;
use crate::widget::data::chart::chart_common::Axis;
use crate::widget::data::chart::chart_render::{
    render_chart_y_labels, render_value_x_labels, spread_names,
};
use crate::widget::traits::RenderContext;

impl<'a> BoxPlotRender<'a> {
    /// Render axis labels for a horizontal plot: group labels to the left of
    /// the chart area, value labels along the bottom
    pub fn render_axes_horizontal(
        &self,
        ctx: &mut RenderContext,
        area: Rect,
        value_axis: &crate::widget::data::chart::chart_common::Axis,
        category_axis: &crate::widget::data::chart::chart_common::Axis,
    ) {
        if self.groups.is_empty() {
            return;
        }

        let chart = self.chart_area;
        let mut put_str = |text: &str, x: u16, y: u16, min_x: u16, max_x: u16, fg: Color| {
            let mut dx: u16 = 0;
            for ch in text.chars() {
                let cx = x.saturating_add(dx);
                if cx >= max_x {
                    break;
                }
                if cx >= min_x && y < area.y + area.height {
                    let mut cell = Cell::new(ch);
                    cell.fg = Some(fg);
                    ctx.set(cx, y, cell);
                }
                dx = dx.saturating_add(char_width(ch) as u16);
            }
        };

        // Group labels, left-aligned in the label column on each group's
        // center row; `…` on the first row past them when groups are left out
        let label_width = chart.x.saturating_sub(area.x + 1) as usize;
        let (shown, group_height, marker) = self.group_bands(chart.height);
        for (i, group) in self.groups.iter().enumerate().take(shown) {
            let y = chart.y + (i as u16 * group_height) + group_height / 2;
            // A name: cut with `…` (#1659)
            let label = truncate_with_ellipsis(&group.label, label_width);
            put_str(
                &label,
                area.x,
                y,
                area.x,
                chart.x.saturating_sub(1),
                category_axis.color,
            );
        }
        if let Some(offset) = marker {
            put_str(
                "…",
                area.x,
                chart.y + offset,
                area.x,
                chart.x.saturating_sub(1),
                category_axis.color,
            );
        }

        // The value axis's ticks under the chart, from min (left) to max
        // (right), on the columns of the boxes (#990), inside the chart
        // columns, by the number-fit rule: thinned with both ends kept
        // (#1661), never cut (#1659)
        let y = chart.y + chart.height;
        let style = Cell {
            fg: Some(value_axis.color),
            ..Cell::default()
        };
        render_value_x_labels(
            ctx,
            (chart.x, chart.width.saturating_sub(1)),
            (self.bounds, value_axis.ticks, &value_axis.format),
            (y, (chart.x, chart.x + chart.width)),
            (style, None),
        );
    }

    /// Render axis labels for a vertical plot; a value label that would
    /// share a cell with `cover` (the legend box) is left out
    pub fn render_axes(
        &self,
        ctx: &mut RenderContext,
        area: Rect,
        (value_axis, category_axis): (&Axis, &Axis),
        cover: Option<Rect>,
    ) {
        if self.groups.is_empty() {
            return;
        }

        // Value axis labels (left side), on the rows of the boxes (#990),
        // left-aligned in the label column before the chart's gap column;
        // a wider label is cut with `…`
        let columns = self.chart_area.x.saturating_sub(area.x + 1);
        render_chart_y_labels(
            ctx,
            self.chart_area,
            (area.x, columns),
            (value_axis, self.bounds),
            cover,
        );

        // Category axis labels (bottom): each name centered under its
        // group's band of the chart columns, spread over the free cells of
        // the row and cut with `…` only when it still does not fit (#1699).
        // When groups are left out, `…` takes the column after the last
        // band and names stop before it.
        let chart = self.chart_area;
        let (shown, group_width, marker) = self.group_bands(chart.width);
        let y = area.y + area.height - 1;
        let right_edge = match marker {
            Some(offset) => chart.x + offset,
            None => area.x + area.width,
        };
        let mut put = |x: u16, ch: char| {
            let mut cell = Cell::new(ch);
            cell.fg = Some(category_axis.color);
            ctx.set(x, y, cell);
        };

        let band_x = |i: usize| {
            chart
                .x
                .saturating_add((i as u16).saturating_mul(group_width))
        };
        let names: Vec<&str> = self
            .groups
            .iter()
            .take(shown)
            .map(|g| g.label.as_str())
            .collect();
        let owns: Vec<(u16, u16)> = (0..shown)
            .map(|i| {
                let end = band_x(i).saturating_add(group_width).min(right_edge);
                (band_x(i).min(end), end)
            })
            .collect();
        let center =
            |i: usize, w: u16| i32::from(band_x(i)) + i32::from(group_width / 2) - i32::from(w / 2);
        for (x, label) in spread_names(&names, &owns, center, (chart.x, right_edge))
            .into_iter()
            .flatten()
        {
            let mut dx: u16 = 0;
            for ch in label.chars() {
                put(x.saturating_add(dx), ch);
                dx = dx.saturating_add(char_width(ch) as u16);
            }
        }
        if marker.is_some() {
            put(right_edge, '…');
        }
    }
}
