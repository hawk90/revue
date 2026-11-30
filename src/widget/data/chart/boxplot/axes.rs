//! Box plot axis labels: values and group names, for both orientations

use super::render::BoxPlotRender;
use crate::layout::Rect;
use crate::render::Cell;
use crate::style::Color;
use crate::utils::unicode::{display_width_u16, truncate_with_ellipsis};
use crate::utils::{char_width, display_width};
use crate::widget::data::chart::chart_common::Axis;
use crate::widget::data::chart::chart_render::{render_chart_y_labels, render_value_x_labels};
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

        // Category axis labels (bottom), centered under each group's band
        // of the chart columns and cut with `…` to it. When groups are left out, `…` takes the
        // column after the last band and labels stop before it.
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

        for (i, group) in self.groups.iter().enumerate().take(shown) {
            let band_x = chart.x + (i as u16 * group_width);
            // A name, cut with `…` to its band (#1692), and to the room
            // left before the area's edge or the marker
            let slot = group_width.min(right_edge.saturating_sub(band_x));
            let label = truncate_with_ellipsis(&group.label, usize::from(slot));
            let x = band_x + group_width / 2;
            let half = u16::try_from(display_width(&label) / 2).unwrap_or(u16::MAX);
            let label_start = x.saturating_sub(half).max(band_x);
            let label_start =
                label_start.min((band_x + slot).saturating_sub(display_width_u16(&label)));

            let mut dx: u16 = 0;
            for ch in label.chars() {
                let label_x = label_start.saturating_add(dx);
                let w = char_width(ch) as u16;
                if label_x >= right_edge {
                    break;
                }
                if label_x >= chart.x && label_x.saturating_add(w) <= right_edge {
                    put(label_x, ch);
                }
                dx = dx.saturating_add(w);
            }
        }
        if marker.is_some() {
            put(right_edge, '…');
        }
    }
}
