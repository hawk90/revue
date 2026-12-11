//! Grid widget View implementation

use super::core::Grid;
use super::types::{GridItem, GridPlacement, TrackSize};
use crate::widget::traits::{RenderContext, View};

impl View for Grid {
    /// Its own bounds, which `render` puts back.
    fn held_size(&self) -> (u16, u16) {
        (self.min_width, self.min_height)
    }

    crate::impl_view_meta!("Grid");

    fn render(&self, ctx: &mut RenderContext) {
        let area = self.apply_constraints(ctx.area);
        if area.width == 0 || area.height == 0 || self.items.is_empty() {
            return;
        }

        // Determine grid dimensions
        let col_count = track_count(&self.columns, &self.items, |p| {
            p.col_end.max(p.col_start.saturating_add(1))
        });
        let row_count = track_count(&self.rows, &self.items, |p| {
            p.row_end.max(p.row_start.saturating_add(1))
        });

        // Build track definitions
        let col_tracks = track_defs(&self.columns, self.auto_cols, col_count);
        let row_tracks = track_defs(&self.rows, self.auto_rows, row_count);

        // CSS wins when it specified a gap; `column-gap`/`row-gap` fall back to
        // `gap`, which falls back to the builder's own value.
        let col_gap = ctx.column_gap_or(self.col_gap);
        let row_gap = ctx.row_gap_or(self.row_gap);

        // Calculate track sizes
        let col_sizes = self.calculate_tracks(area.width, &col_tracks, self.auto_cols, col_gap);
        let row_sizes = self.calculate_tracks(area.height, &row_tracks, self.auto_rows, row_gap);

        // Get track positions
        let col_positions = self.track_positions(&col_sizes, col_gap);
        let row_positions = self.track_positions(&row_sizes, row_gap);

        // Auto-place items
        let placements = self.auto_place_items(col_count, row_count);

        // Render each item
        for (idx, placement) in placements {
            if idx >= self.items.len() {
                continue;
            }

            let item = &self.items[idx];

            let Some((rel_x, rel_y, width, height)) = cell_bounds(
                &placement,
                (&col_positions, &col_sizes),
                (&row_positions, &row_sizes),
            ) else {
                continue;
            };

            let cell_rect = ctx.sub_area(rel_x, rel_y, width, height);

            ctx.render_child(item.widget.as_ref(), cell_rect);
        }
    }
}

/// The number of tracks on one axis: the defined ones, or, with none
/// defined, auto-detected from the items' `line` (end line or start + 1)
fn track_count(
    defined: &[TrackSize],
    items: &[GridItem],
    line: impl Fn(&GridPlacement) -> u16,
) -> usize {
    if defined.is_empty() {
        // Auto-detect from placements
        items
            .iter()
            .map(|item| line(&item.placement) as usize)
            .max()
            .unwrap_or(1)
    } else {
        defined.len()
    }
}

/// The defined tracks, or `count` auto-sized ones when none are defined
fn track_defs(defined: &[TrackSize], auto: TrackSize, count: usize) -> Vec<TrackSize> {
    if defined.is_empty() {
        vec![auto; count]
    } else {
        defined.to_vec()
    }
}

/// The relative (x, y, width, height) of a placed item's cell, from each
/// axis's track start positions and sizes; `None` when it starts past the
/// tracks or is empty
fn cell_bounds(
    placement: &GridPlacement,
    cols: (&[u16], &[u16]),
    rows: (&[u16], &[u16]),
) -> Option<(u16, u16, u16, u16)> {
    let (x, width) = span(placement.col_start, placement.col_end, cols)?;
    let (y, height) = span(placement.row_start, placement.row_end, rows)?;
    Some((x, y, width, height))
}

/// Where the tracks from line `start` to line `end` (1-based, `end`
/// exclusive) start, and how far they reach: to the end of the last track
/// spanned, not the start of the next one, which lies a gap further (#881).
/// A span past the last track ends with it.
fn span(start: u16, end: u16, (positions, sizes): (&[u16], &[u16])) -> Option<(u16, u16)> {
    let first = usize::from(start).saturating_sub(1);
    let last = usize::from(end)
        .saturating_sub(2)
        .min(sizes.len().checked_sub(1)?);
    if first >= sizes.len() || last < first {
        return None;
    }
    let from = positions[first];
    let to = positions[last].saturating_add(sizes[last]);
    let length = to.saturating_sub(from);
    (length > 0).then_some((from, length))
}
