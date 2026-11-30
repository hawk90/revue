//! Histogram `View`: background, title and plot area, then bars, statistics and axes

use super::Histogram;
use crate::layout::Rect;
use crate::style::Color;
use crate::utils::unicode::display_width_u16;
use crate::widget::data::chart::chart_common::plot::PlotLayout;
use crate::widget::data::chart::chart_common::ChartOrientation;
use crate::widget::data::chart::chart_render::render_title;
use crate::widget::traits::{RenderContext, View};

impl View for Histogram {
    crate::impl_view_meta!("Histogram");

    fn render(&self, ctx: &mut RenderContext) {
        let area = ctx.area;

        if area.width < 15 || area.height < 5 {
            return;
        }

        // The title is ordinary text; the bar colors carry the data
        let chrome = ctx.css_color(Color::WHITE);

        // Use relative area (0,0 origin) for shared functions that use ctx.set()
        let rel_area = Rect::new(0, 0, area.width, area.height);

        // The background is the whole box's, so the glyphs drawn on it
        // keep it
        if let Some(bg) = self.bg_color {
            ctx.fill_box_background(bg);
        }

        // The plot after the title, the label column left of it (as wide
        // as the widest of its labels, at most a third of the area, #1614)
        // and the X labels
        let horizontal = self.orientation == ChartOrientation::Horizontal;
        let layout = PlotLayout::new(rel_area, self.title.is_some(), false, |rows| {
            self.left_labels(horizontal, rows)
                .iter()
                .map(|label| display_width_u16(label))
                .max()
                .unwrap_or(0)
        });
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

        // Render components: the grid under the bars
        self.render_grid(ctx, chart_area, horizontal);
        if horizontal {
            self.render_bars_horizontal(ctx, chart_area);
            self.render_stats_horizontal(ctx, chart_area);
            self.render_axes_horizontal(ctx, rel_area, chart_area);
        } else {
            self.render_bars(ctx, chart_area);
            self.render_stats(ctx, chart_area);
            self.render_axes(ctx, rel_area, chart_area);
        }
    }
}
