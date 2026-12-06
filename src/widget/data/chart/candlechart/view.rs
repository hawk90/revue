//! Candlestick chart `View` on the shared chart frame (#990): the header,
//! the price label column and one column per candle, the volume bars and
//! the crosshair line, top to bottom

use super::{Candle, CandleChart};
use crate::layout::Rect;
use crate::render::{Cell, Modifier};
use crate::style::Color;
use crate::utils::unicode::display_width_u16;
use crate::widget::data::chart::chart_common::plot::{AxisRange, PlotLayout, PlotParts};
use crate::widget::data::chart::chart_common::ChartGrid;
use crate::widget::data::chart::chart_render::render_grid_lines;
use crate::widget::theme::{DISABLED_FG, MUTED_TEXT, PLACEHOLDER_FG, SEPARATOR_COLOR};
use crate::widget::traits::{RenderContext, View};

/// The placeholder drawn when no candle is in the window
const NO_DATA: &str = "No data";

/// Where the parts of the chart go, in rows and columns from the top left
/// of the widget
struct Layout {
    /// The rows and columns the candles are on: `height` rows, one column
    /// per candle from the left of the plot
    plot: Rect,
    /// The price label column and its width, the gap column after it not
    /// included
    labels: (u16, u16),
    /// The first row under the plot
    below: u16,
}

/// A header field: its text, its color (`None` is the text color) and
/// whether it is bold
type Field = (String, Option<Color>, bool);

impl CandleChart {
    /// The rows the title takes
    fn title_rows(&self) -> u16 {
        u16::from(self.title.is_some())
    }

    /// Lay the chart out in `width` columns on the shared frame: the
    /// title row, then the price label column, as wide as the widest price
    /// label (at most a third of the width) and one gap column, alike on
    /// every chart row, and the plot right of it, `height` rows tall
    fn layout(&self, width: u16, range: AxisRange) -> Layout {
        let parts = PlotParts {
            title: self.title.is_some(),
            x_title: false,
            y_title: false,
            gap_row: false,
            right_gap: false,
        };
        // The frame keeps a row under the plot for X labels, which this
        // chart has none of: that row is the first one under the plot
        let rows = self
            .title_rows()
            .saturating_add(self.height)
            .saturating_add(1);
        let frame = PlotLayout::with_parts(Rect::new(0, 0, width, rows), parts, |_| {
            self.price_label_columns(range)
        });
        let mut plot = frame.plot;
        if !self.show_axis {
            // No label column and no gap column
            plot.width = plot.width.saturating_add(plot.x);
            plot.x = 0;
        }
        Layout {
            plot,
            labels: frame.y_labels,
            below: frame.x_label_row,
        }
    }

    /// The header fields: the title, the current price and the change from
    /// the previous close
    fn header_fields(&self, title: &str) -> Vec<Field> {
        let mut fields = vec![(title.to_string(), None, true)];
        if let Some(price) = self.current_price() {
            fields.push((
                format!("  {:.prec$}", price, prec = self.precision),
                None,
                false,
            ));
            if let Some((change, percent)) = self.price_change() {
                let color = if change >= 0.0 {
                    self.bullish_color
                } else {
                    self.bearish_color
                };
                let sign = if change >= 0.0 { "+" } else { "" };
                let mut text = format!("  {sign}{change:.prec$}", prec = self.precision);
                // A previous close of 0 (or not finite) has no percent
                // change: the field is left out, the change kept (#1696)
                if percent.is_finite() {
                    text.push_str(&format!(" ({sign}{percent:.2}%)"));
                }
                fields.push((text, Some(color), false));
            }
        }
        fields
    }

    /// The crosshair line's fields: the open, high, low, close (and
    /// volume) of the crosshair candle
    fn crosshair_fields(&self, candles: &[Candle]) -> Option<Vec<String>> {
        let candle = candles.get(self.crosshair?)?;
        let price =
            |name: &str, value: f64| format!("{name}:{value:.prec$}", prec = self.precision);
        let mut fields = vec![
            price("O", candle.open),
            price("H", candle.high),
            price("L", candle.low),
            price("C", candle.close),
        ];
        if let Some(volume) = candle.volume {
            fields.push(format!("V:{volume:.0}"));
        }
        Some(fields)
    }

    /// The rows the volume bars take with their separator, 0 without them
    fn volume_rows(&self, candles: &[Candle]) -> u16 {
        if self.show_volume && self.volume_bars(candles).is_some() {
            self.volume_height.saturating_add(1)
        } else {
            0
        }
    }
}

/// Draw `text` at `(x, y)` with each cell made by `make`, only when all of
/// it fits before column `right`: a number is never partly shown (#1659).
/// Returns the column after it, or `None` when it does not fit.
fn put_whole(
    ctx: &mut RenderContext,
    (x, y): (u16, u16),
    text: &str,
    right: u16,
    make: impl FnMut(char) -> Cell,
) -> Option<u16> {
    let end = x.checked_add(display_width_u16(text))?;
    if end > right {
        return None;
    }
    ctx.put_str_with(x, y, text, right, make);
    Some(end)
}

/// A cell showing `ch` in `fg` (`None` keeps the text color)
fn cell(ch: char, fg: Option<Color>) -> Cell {
    let mut cell = Cell::new(ch);
    cell.fg = fg;
    cell
}

impl View for CandleChart {
    crate::impl_view_meta!("CandleChart");

    /// Its size comes from its own `height` and `width`, not from the area.
    fn measure(&self, max_width: u16, max_height: u16) -> Option<(u16, u16)> {
        let to_u16 = |n: usize| u16::try_from(n).unwrap_or(u16::MAX);
        let header = self.title.as_deref().map_or(0, |title| {
            let text: String = self.header_fields(title).into_iter().map(|f| f.0).collect();
            display_width_u16(&text)
        });
        let candles = self.drawn_candles();
        let (width, height) = if candles.is_empty() {
            (display_width_u16(NO_DATA), 1)
        } else {
            let range = self.get_price_range(&candles);
            let layout = self.layout(max_width, range);
            let plot = layout.plot.x.saturating_add(to_u16(candles.len()));
            // The label column is at most a third of the width: a width
            // three times the widest label shows every label whole
            let labels = self.price_label_columns(range).saturating_mul(3);
            let plot = plot.max(labels);
            let crosshair = self
                .crosshair_fields(&candles)
                .map_or(0, |fields| display_width_u16(&fields.join(" ")));
            let rows = self.height.saturating_add(self.volume_rows(&candles));
            let rows = rows.saturating_add(u16::from(crosshair > 0));
            (plot.max(crosshair), rows)
        };
        let width = width.max(header);
        let height = height.saturating_add(self.title_rows());
        Some((width.min(max_width), height.min(max_height)))
    }

    fn render(&self, ctx: &mut RenderContext) {
        let area = ctx.area;
        if area.width == 0 || area.height == 0 {
            return;
        }
        // The header is ordinary text: the stylesheet's color, else the
        // terminal's
        let text_fg = ctx.css_color_if_set();

        // Title, current price and change; a price field that does not fit
        // whole is left out with the one after it
        if let Some(title) = &self.title {
            let mut x = 0;
            for (i, (text, fg, bold)) in self.header_fields(title).into_iter().enumerate() {
                let make = |ch| {
                    let mut c = cell(ch, fg.or(text_fg));
                    if bold {
                        c.modifier |= Modifier::BOLD;
                    }
                    c
                };
                if i == 0 {
                    // The title is text: cut at the edge
                    x += ctx.put_str_with(x, 0, &text, area.width, make);
                } else if let Some(end) = put_whole(ctx, (x, 0), &text, area.width, make) {
                    x = end;
                } else {
                    break;
                }
            }
        }

        let candles = self.drawn_candles();
        if candles.is_empty() {
            let fg = Some(PLACEHOLDER_FG);
            ctx.put_str_with(0, self.title_rows(), NO_DATA, area.width, |ch| cell(ch, fg));
            return;
        }

        let range = self.get_price_range(&candles);
        let layout = self.layout(area.width, range);
        let plot = layout.plot;

        // Price labels, right-aligned in the label column on the rows of
        // their prices
        if self.show_axis {
            let (x, width) = layout.labels;
            for (row, label) in self.price_labels(range, usize::from(width)) {
                let pad = width.saturating_sub(display_width_u16(&label));
                ctx.put_str_with(x + pad, plot.y + row, &label, x + width, |ch| {
                    cell(ch, Some(DISABLED_FG))
                });
            }
        }

        // The grid under the candles: a line on each price label's row
        // (#1695); the chart has no time ticks, so no vertical lines
        if self.show_grid {
            let rows: Vec<u16> = self.price_ticks(range).iter().map(|&(r, _)| r).collect();
            let grid_area = Rect {
                height: self.height,
                ..plot
            };
            render_grid_lines(
                ctx,
                grid_area,
                &ChartGrid::y_only().style(self.grid_style),
                &[],
                &rows,
            );
        }

        // One column per candle, each on the rows of its prices
        for (x, candle) in (plot.x..area.width).zip(&candles) {
            // The rows in the area only
            let rows = plot.y..area.height.max(plot.y);
            for (y, glyph) in rows.zip(self.render_candle(candle, range)) {
                if let Some((ch, color)) = glyph {
                    ctx.set(x, y, cell(ch, Some(color)));
                }
            }
        }

        // Volume bars under a separator, both from the first candle column
        let mut below = layout.below;
        if self.show_volume {
            if let Some(bars) = self.volume_bars(&candles) {
                for (x, _) in (plot.x..area.width).zip(&candles) {
                    ctx.set(x, below, cell('─', Some(SEPARATOR_COLOR)));
                }
                let top = below.saturating_add(1);
                for (x, &(filled, color)) in (plot.x..area.width).zip(&bars) {
                    for up in 0..filled.min(self.volume_height) {
                        let y = top.saturating_add(self.volume_height - 1 - up);
                        ctx.set(x, y, cell('█', Some(color)));
                    }
                }
                below = top.saturating_add(self.volume_height);
            }
        }

        // The crosshair candle's prices; a field that does not fit whole is
        // left out with the ones after it
        if let Some(fields) = self.crosshair_fields(&candles) {
            let mut x = 0;
            for (i, field) in fields.iter().enumerate() {
                let text = if i == 0 {
                    field.clone()
                } else {
                    format!(" {field}")
                };
                let make = |ch| cell(ch, Some(MUTED_TEXT));
                match put_whole(ctx, (x, below), &text, area.width, make) {
                    Some(end) => x = end,
                    None => break,
                }
            }
        }
    }
}
