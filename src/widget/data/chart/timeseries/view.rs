//! Time series `View`: the background and header rows (title, legend, unit),
//! then the grid, markers, series and labels on the shared plot frame (#990)

use super::types::TimeLineStyle;
use super::TimeSeries;
use crate::layout::Rect;
use crate::render::Cell;
use crate::style::Color;
use crate::utils::char_width;
use crate::utils::unicode::{display_width_u16, truncate_with_ellipsis};
use crate::widget::data::chart::chart_common::plot::{AxisRange, PlotLayout};
use crate::widget::data::chart::chart_render::fill_background;
use crate::widget::traits::{RenderContext, View};

/// Where the plot sits in the chart area and the time and value ranges it
/// spans, with the shared scale from a time or value to its cell
#[derive(Clone, Copy)]
pub(super) struct Plot {
    /// The plot's cells
    pub rect: Rect,
    /// The first timestamp kept
    pub time_min: u64,
    /// The last timestamp kept
    pub time_max: u64,
    /// The time axis, `time_min` on the first column and `time_max` on the
    /// last
    pub time: AxisRange,
    /// The value axis, `max` on the top row and `min` on the bottom one
    pub value: AxisRange,
}

impl Plot {
    /// The time span in seconds, for the label format
    pub fn time_range(&self) -> u64 {
        self.time_max - self.time_min
    }

    /// Whether `timestamp` lies in the time range
    pub fn contains(&self, timestamp: u64) -> bool {
        (self.time_min..=self.time_max).contains(&timestamp)
    }

    /// The column of `timestamp`, on the cell [`AxisRange::cell`] gives
    pub fn column(&self, timestamp: u64) -> u16 {
        self.rect.x + self.time.cell(timestamp as f64, self.rect.width - 1)
    }

    /// The row of `value`: the cell [`AxisRange::cell_from_max`] gives, the
    /// one the grid and the value labels use (#1622); a value outside a
    /// fixed range goes on the edge of the plot
    pub fn row(&self, value: f64) -> u16 {
        self.rect.y + self.value.cell_from_max(value, self.rect.height - 1)
    }

    /// The last row of the plot
    pub fn bottom(&self) -> u16 {
        self.rect.y + self.rect.height - 1
    }
}

impl TimeSeries {
    /// `ch` in `fg` on `(x, y)`, over the background of the cell it is
    /// drawn on: the widget's background or a series' fill (#1673)
    pub(super) fn put_glyph(
        &self,
        ctx: &mut RenderContext,
        (x, y): (u16, u16),
        ch: char,
        fg: Color,
    ) {
        let bg = ctx.get(x, y).and_then(|cell| cell.bg);
        let mut cell = Cell::new(ch);
        cell.fg = Some(fg);
        cell.bg = bg;
        ctx.set(x, y, cell);
    }

    /// The title, centered on row `y`, cut with `…` when it is wider than
    /// the area (#1681)
    fn draw_title(&self, ctx: &mut RenderContext, title: &str, y: u16, chrome: Color) {
        let area = ctx.area;
        let title = truncate_with_ellipsis(title, usize::from(area.width));
        let title_x = (area.width.saturating_sub(display_width_u16(&title))) / 2;
        let mut dx: u16 = 0;
        for ch in title.chars() {
            let mut cell = Cell::new(ch);
            cell.fg = Some(chrome);
            cell.bg = self.bg_color;
            ctx.set(title_x.saturating_add(dx), y, cell);
            dx = dx.saturating_add(char_width(ch) as u16);
        }
    }

    /// Each series' line glyph and name on row `y`, stepping by each
    /// glyph's display width (#1527)
    fn draw_legend(&self, ctx: &mut RenderContext, y: u16, chrome: Color) {
        let area = ctx.area;
        let current_y = y;

        let mut x = 2u16;
        for series in &self.series {
            if x >= area.width {
                break;
            }
            let marker = match series.line_style {
                TimeLineStyle::Solid => "─",
                TimeLineStyle::Dashed => "╌",
                TimeLineStyle::Dotted => "·",
                TimeLineStyle::Step => "┐",
            };
            for ch in marker.chars() {
                if x < area.width {
                    let mut cell = Cell::new(ch);
                    cell.fg = Some(series.color);
                    cell.bg = self.bg_color;
                    ctx.set(x, current_y, cell);
                }
                x = x.saturating_add(1);
            }
            x = x.saturating_add(1);
            for ch in series.name.chars() {
                if x >= area.width {
                    break;
                }
                let mut cell = Cell::new(ch);
                cell.fg = Some(chrome);
                cell.bg = self.bg_color;
                ctx.set(x, current_y, cell);
                x = x.saturating_add(char_width(ch) as u16);
            }
            x = x.saturating_add(3);
        }
    }

    /// The y-axis label (the unit) on row `y`, cut at the area's edge
    fn draw_y_label(&self, ctx: &mut RenderContext, label: &str, y: u16, chrome: Color) {
        let area = ctx.area;
        let current_y = y;

        let mut x: u16 = 0;
        for ch in label.chars() {
            let cw = char_width(ch) as u16;
            if x + cw > area.width {
                break;
            }
            let mut cell = Cell::new(ch);
            cell.fg = Some(chrome);
            cell.bg = self.bg_color;
            ctx.set(x, current_y, cell);
            x += cw;
        }
    }
}

impl View for TimeSeries {
    fn render(&self, ctx: &mut RenderContext) {
        let area = ctx.area;
        let height = self.height.unwrap_or(area.height);

        if area.width < 10 || height < 5 {
            return;
        }

        // The series palette carries the data and the grid has its own builder
        // field; the chrome around them - title, legend, axis labels - is
        // ordinary text.
        let chrome = ctx.css_color(crate::style::Color::WHITE);

        let mut current_y = 0u16;

        // Background
        if let Some(bg) = self.bg_color {
            fill_background(
                ctx,
                Rect::new(0, 0, area.width, height.min(area.height)),
                bg,
            );
        }

        // Title
        if let Some(ref title) = self.title {
            self.draw_title(ctx, title, current_y, chrome);
            current_y += 1;
        }

        // Legend
        if self.show_legend && !self.series.is_empty() {
            self.draw_legend(ctx, current_y, chrome);
            current_y += 1;
        }

        // Y-axis label (the unit), on its own row above the value axis
        if let Some(ref label) = self.y_label {
            self.draw_y_label(ctx, label, current_y, chrome);
            current_y += 1;
        }

        let (time, (time_min, time_max)) = self.time_axis();
        let value = self.value_axis();
        // The plot under the header rows: the value label column fits the
        // widest label, at most a third of the area (#1614), then the free
        // row and the time label row under the plot, and a row of its own
        // under those for the marker labels, when a marker has one
        let marker_labels = self.markers.iter().any(|m| !m.label.is_empty());
        let layout = PlotLayout::new(
            Rect::new(0, current_y, area.width, height.saturating_sub(current_y)),
            false,
            marker_labels,
            |rows| self.value_label_columns(rows, value),
        );
        let rect = layout.plot;

        if rect.width < 5 || rect.height < 3 {
            return;
        }

        let plot = Plot {
            rect,
            time_min,
            time_max,
            time,
            value,
        };

        if self.show_grid {
            self.draw_grid(ctx, &plot);
        }
        self.draw_markers(ctx, &plot, layout.x_title_row);
        self.render_series(ctx, &plot);

        // The value labels belong to the axis, with or without the grid
        self.draw_value_labels(ctx, &plot, layout.y_labels, chrome);
        self.draw_time_labels(ctx, &plot, layout.x_label_row, chrome);
    }

    crate::impl_view_meta!("TimeSeries");
}
