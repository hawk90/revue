//! ScatterChart `View`: the shared chart frame around the points

use super::ScatterChart;
use crate::layout::Rect;
use crate::style::Color;
use crate::widget::data::chart::chart_common::plot::PlotLayout;
use crate::widget::data::chart::chart_render::{
    legend_box, render_axis_title, render_chart_x_labels, render_chart_y_labels, render_grid_lines,
    render_legend_in, render_title, x_axis_points, y_axis_label_columns, y_axis_ticks, LegendItem,
};
use crate::widget::traits::{RenderContext, View};

impl View for ScatterChart {
    crate::impl_view_meta!("ScatterChart");

    fn render(&self, ctx: &mut RenderContext) {
        let area = ctx.area;

        if area.width < 15 || area.height < 8 {
            return;
        }

        // The title and legend labels are ordinary text; the series
        // palette carries the data
        let chrome = ctx.css_color(Color::WHITE);

        // Use relative area (0,0 origin) for shared functions that use ctx.set()
        let rel_area = Rect::new(0, 0, area.width, area.height);

        // The background is the whole box's, so the glyphs drawn on it
        // keep it
        if let Some(bg) = self.bg_color {
            ctx.fill_box_background(bg);
        }

        let (x_range, y_range) = self.compute_bounds();

        // The plot after the title, the Y label column (as wide as the
        // widest Y label, at most a third of the area, #1614), the X
        // labels and the X title, each on its own cells
        let layout = PlotLayout::new(
            rel_area,
            self.title.is_some(),
            self.x_axis.title.is_some(),
            |rows| y_axis_label_columns(rows, &self.y_axis, y_range),
        );
        let chart_area = layout.plot;

        if let Some(row) = layout.title_row {
            render_title(
                ctx,
                Rect { y: row, ..rel_area },
                self.title.as_deref(),
                chrome,
            );
        }

        if chart_area.width < 5 || chart_area.height < 3 {
            return;
        }

        // Render components using shared functions
        // The grid on the nice ticks the labels are on (#1691)
        let columns: Vec<u16> =
            x_axis_points(x_range, self.x_axis.ticks, (0, chart_area.width - 1), 1)
                .into_iter()
                .map(|(cell, _)| cell)
                .collect();
        let rows: Vec<u16> = y_axis_ticks(chart_area.height, self.y_axis.ticks, y_range)
            .into_iter()
            .map(|(cell, _)| cell)
            .collect();
        render_grid_lines(ctx, chart_area, &self.grid, &columns, &rows);
        self.render_points(ctx, chart_area, (x_range, y_range));

        // The legend box is drawn over the frame: a label it would cover
        // in part is left out (#1629)
        let legend_items: Vec<LegendItem<'_>> = self
            .series
            .iter()
            .enumerate()
            .map(|(i, s)| LegendItem {
                label: &s.name,
                color: self.series_color(i),
            })
            .collect();
        let cover = legend_box(rel_area, &self.legend, &legend_items);

        // Render axes: the labels on the rows and columns of the grid and
        // the points (#1622)
        render_chart_y_labels(
            ctx,
            chart_area,
            layout.y_labels,
            (&self.y_axis, y_range),
            cover,
        );
        render_chart_x_labels(
            ctx,
            chart_area,
            (layout.x_label_row, (0, area.width)),
            (&self.x_axis, x_range),
            cover,
        );
        if let Some(row) = layout.x_title_row {
            render_axis_title(
                ctx,
                Rect {
                    y: row,
                    height: 1,
                    ..rel_area
                },
                self.x_axis.title.as_deref(),
                self.x_axis.color,
                true,
            );
        }

        // Render legend using shared function
        render_legend_in(ctx, rel_area, &self.legend, &legend_items, chrome);
    }
}
