//! Box plot `View`: background, title and plot area, then the boxes and axes

use super::{render, BoxPlot};
use crate::layout::Rect;
use crate::style::Color;
use crate::utils::unicode::display_width_u16;
use crate::widget::data::chart::chart_common::plot::{PlotLayout, PlotParts};
use crate::widget::data::chart::chart_common::ChartOrientation;
use crate::widget::data::chart::chart_render::{
    legend_box, render_legend_in, render_title, y_axis_label_columns, LegendItem,
};
use crate::widget::traits::{RenderContext, View};

impl View for BoxPlot {
    crate::impl_view_meta!("BoxPlot");

    fn render(&self, ctx: &mut RenderContext) {
        let area = ctx.area;

        if area.width < 10 || area.height < 8 {
            return;
        }

        // The title is ordinary text; the group colors carry the data
        let chrome = ctx.css_color(Color::WHITE);

        // Use relative area (0,0 origin) for shared functions that use ctx.set()
        let rel_area = Rect::new(0, 0, area.width, area.height);

        // The background is the whole box's, so the glyphs drawn on it
        // keep it (#990)
        if let Some(bg) = self.bg_color {
            ctx.fill_box_background(bg);
        }

        let horizontal = self.orientation == ChartOrientation::Horizontal;
        let bounds = self.compute_bounds();

        // The plot on the shared frame (#990): the title row, the label
        // column left of the plot (as wide as its widest label, at most a
        // third of the area, #1614) and the label row under it
        let layout = if horizontal {
            // Group labels on the left, value labels on the row right
            // under the plot
            let parts = PlotParts {
                title: self.title.is_some(),
                x_title: false,
                y_title: false,
                gap_row: false,
                right_gap: true,
            };
            PlotLayout::with_parts(rel_area, parts, |_| {
                self.groups
                    .iter()
                    .map(|g| display_width_u16(&g.label))
                    .max()
                    .unwrap_or(0)
                    .max(1)
            })
        } else {
            PlotLayout::new(rel_area, self.title.is_some(), false, |rows| {
                y_axis_label_columns(rows, &self.value_axis, bounds)
            })
        };
        let chart_area = layout.plot;

        if let Some(row) = layout.title_row {
            render_title(
                ctx,
                Rect { y: row, ..rel_area },
                self.title.as_deref(),
                chrome,
            );
        }

        if chart_area.width < 5 || chart_area.height < 5 {
            return;
        }

        // Render using render module
        let render_state = render::BoxPlotRender::new(
            &self.groups,
            bounds,
            chart_area,
            self.box_width,
            self.whisker_style,
            self.show_outliers,
            self.notched,
        );

        // The legend box is drawn over the frame: a value label it would
        // cover in part is left out (#1629)
        let legend_items: Vec<LegendItem<'_>> = self
            .groups
            .iter()
            .enumerate()
            .map(|(i, g)| LegendItem {
                label: &g.label,
                color: render_state.group_color(i, &self.colors),
            })
            .collect();
        let cover = legend_box(rel_area, &self.legend, &legend_items);

        // The grid under the boxes (#1682)
        render_state.render_grid(ctx, &self.grid, &self.value_axis, horizontal);
        if horizontal {
            render_state.render_boxes_horizontal(ctx, &self.colors);
            // The legend's positions leave the value label row clear
            render_state.render_axes_horizontal(
                ctx,
                rel_area,
                &self.value_axis,
                &self.category_axis,
            );
        } else {
            render_state.render_boxes(ctx, &self.colors);
            render_state.render_axes(
                ctx,
                rel_area,
                (&self.value_axis, &self.category_axis),
                cover,
            );
        }

        render_legend_in(ctx, rel_area, &self.legend, &legend_items, chrome);
    }
}
