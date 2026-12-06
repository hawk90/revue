//! View implementation for Streamline chart

use super::core::Streamline;
use crate::render::Cell;
use crate::style::Color;
use crate::utils::unicode::display_width_u16;
use crate::utils::{char_width, display_width};
use crate::widget::data::chart::chart_common::plot::{thin_ticks, AxisRange, Padding};
use crate::widget::data::chart::chart_common::Axis;
use crate::widget::data::chart::chart_render::put_x_labels;
use crate::widget::traits::{RenderContext, View};

/// Where the plot sits and how stacked values map to its cells
struct Plot {
    /// First row of the plot
    top: u16,
    /// Rows in the plot
    height: u16,
    /// Columns in the plot (the whole area width)
    width: u16,
    /// Number of data points across
    num_points: usize,
    /// The stacked values' range, on the shared scale (#990)
    range: AxisRange,
}

impl Plot {
    /// The frame for `stacks` in `height` rows from `top`, `width` columns wide
    fn new(stacks: &[Vec<(f64, f64)>], top: u16, height: u16, width: u16) -> Self {
        let num_points = stacks[0].len();

        // Both ends of every band: a negative value's band ends below its
        // start, so the lowest end is not always a start (#990). Values
        // that are not finite are left out of the range.
        let ends = stacks.iter().flatten().flat_map(|&(y0, y1)| [y0, y1]);
        let range = AxisRange::new(ends, &Axis::new(), Padding::None);

        Self {
            top,
            height,
            width,
            num_points,
            range,
        }
    }

    /// The column of data point `x_idx`
    fn col(&self, x_idx: usize) -> u16 {
        (x_idx as f64 / (self.num_points - 1).max(1) as f64 * (self.width - 1) as f64) as u16
    }

    /// The row of stacked value `value`, the maximum on the top row; a
    /// value past an end goes on that end
    fn row(&self, value: f64) -> u16 {
        self.top + self.range.cell_from_max(value, self.height - 1)
    }

    /// Whether `y` is one of the plot's rows
    fn contains_row(&self, y: u16) -> bool {
        y >= self.top && y < self.top + self.height
    }
}

impl View for Streamline {
    fn render(&self, ctx: &mut RenderContext) {
        let area = ctx.area;
        let height = self.height.unwrap_or(area.height);

        if area.width < 5 || height < 3 {
            return;
        }

        // The layer palette carries the data - flattening ten series to one
        // color leaves a chart that shows nothing - so it stays. The chrome
        // around it (title, legend names, axis labels) is ordinary text.
        let chrome = ctx.css_color(crate::style::Color::WHITE);

        // The background is the whole box's, so the glyphs drawn on it
        // keep it (#990)
        if let Some(bg) = self.bg_color {
            ctx.fill_box_background(bg);
        }

        let mut chart_y: u16 = 0;
        let mut chart_height = height.min(area.height);

        // Title
        if let Some(ref title) = self.title {
            let title_x = (area.width.saturating_sub(display_width_u16(title))) / 2;
            ctx.draw_text(title_x, chart_y, title, chrome);
            chart_y += 1;
            chart_height = chart_height.saturating_sub(1);
        }

        // Legend
        if self.show_legend && !self.layers.is_empty() {
            self.draw_legend(ctx, chart_y, chrome);
            chart_y += 1;
            chart_height = chart_height.saturating_sub(1);
        }

        // Reserve space for x-axis labels
        let plot_height = if self.x_labels.is_empty() {
            chart_height
        } else {
            chart_height.saturating_sub(1)
        };

        if plot_height < 2 {
            return;
        }

        let stacks = self.compute_stacks();
        if stacks.is_empty() || stacks[0].is_empty() {
            return;
        }

        let plot = Plot::new(&stacks, chart_y, plot_height, area.width);

        // Render each layer
        for (layer_idx, layer_stack) in stacks.iter().enumerate() {
            let display_color = self.display_color(layer_idx);

            self.draw_bands(ctx, &plot, layer_stack, display_color);

            // Draw label on the stream
            if self.show_labels && !self.layers[layer_idx].name.is_empty() {
                let label = &self.layers[layer_idx].name;
                draw_stream_label(ctx, &plot, layer_stack, label, chrome, display_color);
            }
        }

        // X-axis labels
        if !self.x_labels.is_empty() {
            self.draw_x_labels(ctx, &plot, chart_y + plot_height, chrome);
        }
    }

    crate::impl_view_meta!("Streamline");
}

impl Streamline {
    /// One row of `█ name` entries from column 1, stopping 10 columns
    /// before the right edge
    fn draw_legend(&self, ctx: &mut RenderContext, y: u16, chrome: Color) {
        let area = ctx.area;
        let mut x: u16 = 1;
        for (i, layer) in self.layers.iter().enumerate() {
            let color = self.get_layer_color(i);
            let mut cell = Cell::new('█');
            cell.fg = Some(color);
            ctx.set(x, y, cell);
            x += 2;
            draw_chars(ctx, x, y, &layer.name, chrome, self.bg_color);
            let name_width = display_width_u16(&layer.name);
            x = x.saturating_add(name_width).saturating_add(2);

            if x > area.width.saturating_sub(10) {
                break;
            }
        }
    }

    /// The layer's color, dimmed to a third when another layer is
    /// highlighted
    fn display_color(&self, layer_idx: usize) -> Color {
        let color = self.get_layer_color(layer_idx);
        let is_highlighted = self.highlighted.is_none() || self.highlighted == Some(layer_idx);

        if is_highlighted {
            color
        } else {
            crate::style::Color::rgb(
                (color.r as u16 / 3) as u8,
                (color.g as u16 / 3) as u8,
                (color.b as u16 / 3) as u8,
            )
        }
    }

    /// One layer's band in every column from the first point to the last:
    /// `█` from its bottom row to its top row, at each point's values in its
    /// own column and at values interpolated linearly between two points in
    /// the columns between them
    fn draw_bands(
        &self,
        ctx: &mut RenderContext,
        plot: &Plot,
        layer_stack: &[(f64, f64)],
        display_color: Color,
    ) {
        let Some(&first) = layer_stack.first() else {
            return;
        };
        self.draw_band_column(ctx, plot, plot.col(0), first, display_color);

        for (i, pair) in layer_stack.windows(2).enumerate() {
            let ((a0, a1), (b0, b1)) = (pair[0], pair[1]);
            let (from, to) = (plot.col(i), plot.col(i + 1));
            let span = f64::from(to - from).max(1.0);
            for x in from + 1..=to {
                let t = f64::from(x - from) / span;
                let band = (a0 + (b0 - a0) * t, a1 + (b1 - a1) * t);
                self.draw_band_column(ctx, plot, x, band, display_color);
            }
            if to == from {
                // Points sharing a column: each one's extent still shows
                self.draw_band_column(ctx, plot, to, (b0, b1), display_color);
            }
        }
    }

    /// One column of a band: `█` from the row of `y0` to the row of `y1`
    fn draw_band_column(
        &self,
        ctx: &mut RenderContext,
        plot: &Plot,
        x: u16,
        (y0, y1): (f64, f64),
        display_color: Color,
    ) {
        let screen_y0 = plot.row(y0);
        let screen_y1 = plot.row(y1);
        let (top_y, bottom_y) = if screen_y0 <= screen_y1 {
            (screen_y0, screen_y1)
        } else {
            (screen_y1, screen_y0)
        };

        for y in top_y..=bottom_y {
            if plot.contains_row(y) {
                let mut cell = Cell::new('█');
                cell.fg = Some(display_color);
                cell.bg = self.bg_color;
                ctx.set(x, y, cell);
            }
        }
    }

    /// The x labels on row `y`, each centered on the column of its data
    /// point (label `i` under point `i`; labels past the last point are
    /// left out), as the frame's X tick labels (#990): thinned to at most
    /// one per widest label plus two columns (half the area at most), the first
    /// and last kept, and cut with `…` to the columns between two kept ones
    fn draw_x_labels(&self, ctx: &mut RenderContext, plot: &Plot, y: u16, chrome: Color) {
        let area = ctx.area;
        let labels = &self.x_labels[..self.x_labels.len().min(plot.num_points)];
        let widest = labels
            .iter()
            .map(|l| display_width_u16(l))
            .max()
            .unwrap_or(0);
        let points: Vec<(u16, f64)> = (0..labels.len()).map(|i| (plot.col(i), i as f64)).collect();
        // Room for the widest label centered on its point and a free
        // column, but never so much that a label wider than half the area
        // leaves only the first
        let gap = widest.saturating_add(2).min(area.width / 2).max(1);
        let kept = thin_ticks(&points, gap);
        let slot = kept
            .windows(2)
            .map(|pair| pair[1].0.saturating_sub(pair[0].0).saturating_sub(1))
            .min()
            .unwrap_or(area.width);
        let style = Cell {
            fg: Some(chrome),
            bg: self.bg_color,
            ..Cell::default()
        };
        let items = kept
            .into_iter()
            .map(|(column, i)| (column, labels[i as usize].clone(), style));
        put_x_labels(ctx, items, (y, (0, area.width)), slot, None);
    }
}

/// The layer's name centered on its widest point, on the layer's color
fn draw_stream_label(
    ctx: &mut RenderContext,
    plot: &Plot,
    layer_stack: &[(f64, f64)],
    label: &str,
    chrome: Color,
    display_color: Color,
) {
    let mut max_width_x = 0;
    let mut max_width = 0.0f64;

    for (x_idx, &(y0, y1)) in layer_stack.iter().enumerate() {
        let width = (y1 - y0).abs();
        if width > max_width {
            max_width = width;
            max_width_x = x_idx;
        }
    }

    let (y0, y1) = layer_stack[max_width_x];
    let mid_y = (y0 + y1) / 2.0;
    let screen_x = plot.col(max_width_x);
    let screen_y = plot.row(mid_y);

    let half = u16::try_from(display_width(label) / 2).unwrap_or(u16::MAX);
    let label_x = screen_x.saturating_sub(half);

    if plot.contains_row(screen_y) {
        draw_chars(ctx, label_x, screen_y, label, chrome, Some(display_color));
    }
}

/// Draw `text` from column `x` on row `y`, one cell per char, advancing by
/// each char's width and stopping at the area's right edge
fn draw_chars(ctx: &mut RenderContext, x: u16, y: u16, text: &str, fg: Color, bg: Option<Color>) {
    let width = ctx.area.width;
    let mut dx: u16 = 0;
    for ch in text.chars() {
        let cw = char_width(ch) as u16;
        if x.saturating_add(dx) >= width {
            break;
        }
        let mut c = Cell::new(ch);
        c.fg = Some(fg);
        c.bg = bg;
        ctx.set(x + dx, y, c);
        dx = dx.saturating_add(cw);
    }
}
