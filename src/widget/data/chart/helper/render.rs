//! Chart frame: the plot layout, border and title, and the `View` impl that
//! draws the frame, axes, series and legend in order

use super::scale::Bounds;
use super::Chart;
use crate::layout::Rect;
use crate::render::Cell;
use crate::style::Color;
use crate::utils::unicode::{display_width_u16, truncate_with_ellipsis};
use crate::widget::data::chart::chart_common::plot::{PlotLayout as FrameLayout, PlotParts};
use crate::widget::traits::{RenderContext, View};

/// Where the plot and its labels go inside the widget's area
#[derive(Clone, Copy)]
pub(super) struct PlotLayout {
    /// The area inside the border (the whole area without one)
    pub(super) inside: Rect,
    /// The title row, when there is a title
    pub(super) title_row: Option<u16>,
    /// The Y label column and the gap column after it
    pub(super) y_label_width: u16,
    pub(super) inner_x: u16,
    pub(super) inner_y: u16,
    pub(super) inner_w: u16,
    pub(super) inner_h: u16,
    pub(super) chart_bounds: Rect,
    pub(super) y_label_x: u16,
    pub(super) x_label_y: u16,
    /// The Y title column, left of the Y labels, when there is a Y title
    pub(super) y_title_x: Option<u16>,
}

impl Chart {
    /// Lay out the plot inside `area` on the shared frame (#990): inside
    /// the border, a title row, the Y title column (#1708), the Y label
    /// column, and under the plot a free row, the X label row and the X
    /// title row; `None` when it is too
    /// small to draw. `bounds` are the data bounds, which the Y labels are
    /// formatted from.
    fn plot_layout(&self, area: Rect, bounds: Bounds) -> Option<PlotLayout> {
        let has_border = self.border_color.is_some();
        let inset = u16::from(has_border);
        let inside = Rect {
            x: inset,
            y: inset,
            width: area.width.saturating_sub(2 * inset),
            height: area.height.saturating_sub(2 * inset),
        };
        // The frame's default parts, as ScatterChart and Histogram have
        // them: an X title row only with an X title, a free row between
        // the plot and the X labels and a free column right of the plot;
        // a Y title column only with a Y title (#1708). The Y label column
        // fits the widest Y label drawn on the plot's rows (#1606)
        let parts = PlotParts {
            title: self.title.is_some(),
            x_title: self.x_axis.title.is_some(),
            y_title: self.y_axis.title.is_some(),
            gap_row: true,
            right_gap: true,
        };
        let frame =
            FrameLayout::with_parts(inside, parts, |rows| self.y_label_columns(bounds, rows));
        let plot = frame.plot;
        if plot.width < 5 || plot.height < 3 {
            return None;
        }

        Some(PlotLayout {
            inside,
            title_row: frame.title_row,
            y_label_width: frame.y_labels.1 + 1,
            inner_x: plot.x,
            inner_y: plot.y,
            inner_w: plot.width,
            inner_h: plot.height,
            chart_bounds: plot,
            y_label_x: frame.y_labels.0,
            x_label_y: frame.x_label_row,
            y_title_x: frame.y_title_column,
        })
    }

    /// Draw border
    fn draw_border(&self, ctx: &mut RenderContext, area: Rect) {
        if let Some(border_color) = self.border_color {
            // Top and bottom
            for x in 0..area.width {
                let mut top = Cell::new('─');
                top.fg = Some(border_color);
                ctx.set(x, 0, top);

                let mut bottom = Cell::new('─');
                bottom.fg = Some(border_color);
                ctx.set(x, area.height - 1, bottom);
            }
            // Left and right
            for y in 0..area.height {
                let mut left = Cell::new('│');
                left.fg = Some(border_color);
                ctx.set(0, y, left);

                let mut right = Cell::new('│');
                right.fg = Some(border_color);
                ctx.set(area.width - 1, y, right);
            }
            // Corners
            let corners = [
                (0u16, 0u16, '┌'),
                (area.width - 1, 0, '┐'),
                (0, area.height - 1, '└'),
                (area.width - 1, area.height - 1, '┘'),
            ];
            for (x, y, ch) in corners {
                let mut cell = Cell::new(ch);
                cell.fg = Some(border_color);
                ctx.set(x, y, cell);
            }
        }
    }

    /// Draw the title, centered inside the frame and cut with `…` at its
    /// right edge, so it never covers the border (#990, #1681)
    fn draw_title(&self, ctx: &mut RenderContext, plot: &PlotLayout, chrome: Color) {
        let (Some(title), Some(y)) = (self.title.as_deref(), plot.title_row) else {
            return;
        };
        let inside = plot.inside;
        let title = &truncate_with_ellipsis(title, usize::from(inside.width));
        let x = inside.x + inside.width.saturating_sub(display_width_u16(title)) / 2;
        let right = inside.x.saturating_add(inside.width);
        ctx.put_str_with(x, y, title, right, |ch| {
            let mut cell = Cell::new(ch).fg(chrome);
            cell.modifier |= crate::render::Modifier::BOLD;
            cell
        });
    }
}

impl View for Chart {
    crate::impl_view_meta!("Chart");

    fn render(&self, ctx: &mut RenderContext) {
        let area = ctx.area;
        if area.width < 10 || area.height < 5 {
            return;
        }

        // The series palette carries the data and each axis has its own color
        // field; the chrome around them - title and legend labels - is
        // ordinary text.
        let chrome = ctx.css_color(Color::WHITE);

        // Fill background
        if let Some(bg) = self.bg_color {
            ctx.fill_box_background(bg);
        }

        self.draw_border(ctx, area);

        let bounds = self.compute_bounds();

        let Some(plot) = self.plot_layout(area, bounds) else {
            return;
        };

        self.draw_title(ctx, &plot, chrome);

        self.draw_y_axis(ctx, &plot, bounds);
        self.draw_x_axis(ctx, &plot, bounds);
        self.draw_axis_titles(ctx, &plot);
        self.draw_series(ctx, &plot, bounds);
        self.draw_legend(ctx, &plot, chrome);
    }
}
