//! Heat map widget rendering: title, column header, data lines and legend, one line each

use super::HeatMap;
use crate::utils::display_width;
use crate::utils::number_fit::format_set;
use crate::utils::unicode::truncate_with_ellipsis;
use crate::widget::theme::{DISABLED_FG, LIGHT_GRAY, PLACEHOLDER_FG};
use crate::widget::RenderContext;
use crate::widget::View;
use crate::widget::{hstack, vstack, Stack, Text};

/// Width of the row-label column: up to 6 columns of label plus a gap.
const ROW_LABEL_WIDTH: usize = 7;

/// Columns `text` takes, as a stack child size.
pub(super) fn width_of(text: &str) -> u16 {
    crate::utils::unicode::display_width_u16(text)
}

impl HeatMap {
    /// Column labels, indented past the row-label column, each centered
    /// in a column `cell_width` wide
    fn column_header(&self, labels: &[String], cell_width: usize) -> Stack {
        let mut col_header = hstack();
        if self.row_labels.is_some() {
            col_header = col_header.child_sized(
                Text::new(" ".repeat(ROW_LABEL_WIDTH)),
                ROW_LABEL_WIDTH as u16,
            );
        }

        for label in labels.iter().take(self.cols) {
            // Cut with `…` to the cell width (#1692)
            let truncated = truncate_with_ellipsis(label, cell_width);
            let pad = cell_width.saturating_sub(display_width(&truncated));
            let centered = format!(
                "{}{}{}",
                " ".repeat(pad / 2),
                truncated,
                " ".repeat(pad - pad / 2)
            );
            let width = width_of(&centered);
            col_header = col_header.child_sized(Text::new(centered).fg(LIGHT_GRAY), width);
        }
        col_header
    }

    /// One terminal line of data row `row_idx`: its label and its cells,
    /// `cell_width` wide, showing `texts` (the row's values as shown) when
    /// values are shown
    fn data_line(
        &self,
        row_idx: usize,
        row: &[f64],
        texts: Option<&[String]>,
        cell_width: usize,
    ) -> Stack {
        let mut row_view = hstack();

        // Row label, right-aligned in its column (blank for rows
        // past the end of the labels, so the cells stay aligned)
        if let Some(labels) = &self.row_labels {
            let label = labels.get(row_idx).map(String::as_str).unwrap_or("");
            // Cut with `…` to the label column (#1692)
            let truncated = truncate_with_ellipsis(label, ROW_LABEL_WIDTH - 1);
            let pad = (ROW_LABEL_WIDTH - 1).saturating_sub(display_width(&truncated));
            let text = format!("{}{} ", " ".repeat(pad), truncated);
            row_view = row_view.child_sized(Text::new(text).fg(LIGHT_GRAY), ROW_LABEL_WIDTH as u16);
        }

        // Cells
        for (col_idx, &value) in row.iter().enumerate() {
            let text = texts.and_then(|t| t.get(col_idx)).map(String::as_str);
            let (cell_text, width) = self.cell_text(row_idx, col_idx, value, text, cell_width);
            row_view = row_view.child_sized(cell_text, width);
        }
        row_view
    }

    /// The color scale from low to high, then the value range in the
    /// columns of `width` the scale leaves
    fn legend_line(&self, width: u16) -> Stack {
        let mut legend = hstack();
        legend = legend.child_sized(Text::new("Low ").fg(PLACEHOLDER_FG), 4);

        for i in 0..10 {
            let v = i as f64 / 9.0;
            let color = self.color_at_position(v);
            legend = legend.child_sized(Text::new("█").fg(color), 1);
        }

        legend = legend.child_sized(Text::new(" High").fg(PLACEHOLDER_FG), 5);
        // The range's ends formatted together in the columns left after the
        // scale and `  ( - )`, half each, so the number-fit ladder shortens
        // them (#1700, #1659); with the values shown, in the cells' decimals.
        // No room for a digit each: no range.
        let slot = usize::from(width.saturating_sub(LEGEND_FIXED)) / 2;
        if slot > 0 {
            let precision = self.shows_values().then_some(self.value_decimals);
            let ends = format_set(&[self.min_val, self.max_val], slot, precision);
            let range = format!("  ({} - {})", ends[0], ends[1]);
            let range_width = width_of(&range);
            legend = legend.child_sized(Text::new(range).fg(DISABLED_FG), range_width);
        }
        legend
    }
}

/// The legend's columns besides the two range ends: `Low `, the 10-cell
/// scale, ` High`, `  (`, ` - ` and `)`
const LEGEND_FIXED: u16 = 4 + 10 + 5 + 3 + 3 + 1;

impl View for HeatMap {
    crate::impl_view_meta!("HeatMap");

    fn measure(&self, max_width: u16, max_height: u16) -> Option<(u16, u16)> {
        self.content(max_width, max_height)
            .measure(max_width, max_height)
    }

    fn render(&self, ctx: &mut RenderContext) {
        self.content(ctx.area.width, ctx.area.height).render(ctx);
    }
}

impl HeatMap {
    /// What the map draws in `width` columns and `lines` lines; `render`
    /// and `measure` share it.
    /// Only the data lines that fit are built, so a tall map or a large
    /// `cell_height` costs no more than the area (#1676).
    fn content(&self, width: u16, lines: u16) -> Stack {
        let lines = usize::from(lines);
        let mut used = 0usize;
        // Every line is one row tall and every piece of a line exactly as
        // wide as its text, so the column header, row labels and cells line
        // up instead of being spread over equal shares of the area.
        let mut content = vstack();

        // The values as shown, formatted together, and the column width
        // they need
        let texts = self.shows_values().then(|| self.value_texts());
        let cell_width = match &texts {
            Some(texts) => self.value_column_width(texts),
            None => self.cell_width,
        };

        // Title
        if let Some(title) = &self.title {
            content = content.child_sized(Text::new(title).bold(), 1);
            used += 1;
        }

        // Column labels, indented past the row-label column
        if let Some(labels) = &self.col_labels {
            content = content.child_sized(self.column_header(labels, cell_width), 1);
            used += 1;
        }

        // Data rows, `cell_height` lines each, while they fit
        'rows: for (row_idx, row) in self.data.iter().enumerate() {
            for _ in 0..self.cell_height {
                if used >= lines {
                    break 'rows;
                }
                let row_texts = texts.as_ref().and_then(|t| t.get(row_idx));
                let line = self.data_line(row_idx, row, row_texts.map(Vec::as_slice), cell_width);
                content = content.child_sized(line, 1);
                used += 1;
            }
        }

        // Legend, when its line fits: a legend the area cuts off would still
        // count toward the measured width (#1685)
        if self.show_legend && used < lines {
            content = content.child_sized(self.legend_line(width), 1);
        }

        content
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Only the lines that fit are built: a map far taller than the area
    /// builds as many data lines as the area has rows, whatever its rows
    /// or `cell_height` (#1676). Counted here, as the built lines are not
    /// seen from outside.
    #[test]
    fn content_builds_only_the_lines_that_fit() {
        let tall = HeatMap::from_flat(&[1.0; 4], 2, 2).cell_height(30_000);
        assert_eq!(tall.content(80, 5).len(), 5);
        // 5 data lines; the legend has no line left, so it is not built
        assert_eq!(tall.clone().show_legend(true).content(80, 5).len(), 5);
        let short = HeatMap::from_flat(&[1.0; 4], 2, 2).show_legend(true);
        assert_eq!(short.content(80, 2).len(), 2);
        assert_eq!(short.content(80, 3).len(), 3, "the legend line fits");
        let many = HeatMap::from_flat(&[], 65_535, 1);
        assert_eq!(many.content(80, 5).len(), 5);
        // The title and the column header take their lines first
        let titled = HeatMap::from_flat(&[1.0; 4], 2, 2)
            .cell_height(30_000)
            .title("T")
            .col_labels(vec!["a".into(), "b".into()]);
        assert_eq!(titled.content(80, 5).len(), 5);
        assert_eq!(titled.content(80, 1).len(), 2, "the header lines stay");
        assert_eq!(titled.content(80, 0).len(), 2);
        // A map that fits builds every line: 2 rows of 2 lines
        let small = HeatMap::from_flat(&[1.0; 4], 2, 2).cell_height(2);
        assert_eq!(small.content(80, 4).len(), 4);
        assert_eq!(small.content(80, 100).len(), 4);
        assert_eq!(small.content(80, 3).len(), 3);
    }
}
