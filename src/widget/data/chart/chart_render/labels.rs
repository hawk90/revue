//! Axis labels shared by the charts: fitting an axis's numbers into their
//! slots by the number-fit rule (#1659), drawing one label in its cells,
//! and the X labels along a row

use crate::layout::Rect;
use crate::render::Cell;
use crate::utils::char_width;
use crate::utils::number_fit::{format_set, format_set_with, without_noise, ELLIPSIS};
use crate::utils::unicode::{display_width, display_width_u16, truncate_with_ellipsis};
use crate::widget::data::chart::chart_common::AxisFormat;
use crate::widget::traits::RenderContext;

// ============================================================================
// Number labels (#1659)
// ============================================================================

/// A lone `…` in `width` columns, nothing at width 0
fn lone_ellipsis(width: usize) -> String {
    if width == 0 {
        String::new()
    } else {
        ELLIPSIS.to_string()
    }
}

/// The labels of `values`, one axis formatted together in `width` columns
/// by `format` (#1659): one unit and one decimal count for all of them.
/// `Auto` tries the lossless notations, then, when `lossy`, the lossy ones;
/// `Integer`, `Fixed` and `Percent` are a precision the user set, which is
/// never rounded away; a `Custom` template is opaque and gets each value to
/// 15 significant digits (#1664). A label that does not fit is a lone `…`.
pub(crate) fn format_axis(
    format: &AxisFormat,
    values: &[f64],
    width: usize,
    lossy: bool,
) -> Vec<String> {
    match format {
        AxisFormat::Auto => format_set_with(values, width, None, lossy),
        AxisFormat::Integer => format_set(values, width, Some(0)),
        AxisFormat::Fixed(decimals) => format_set(values, width, Some(*decimals)),
        AxisFormat::Percent => {
            let percents: Vec<f64> = values.iter().map(|v| v * 100.0).collect();
            format_set(&percents, width.saturating_sub(1), Some(0))
                .into_iter()
                .map(|label| {
                    if label.is_empty() || label == ELLIPSIS {
                        lone_ellipsis(width)
                    } else {
                        label + "%"
                    }
                })
                .collect()
        }
        AxisFormat::Custom(template) => values
            .iter()
            .map(|&v| {
                let label = template.replace("{}", &without_noise(v));
                if display_width(&label) <= width {
                    label
                } else {
                    lone_ellipsis(width)
                }
            })
            .collect(),
    }
}

/// Whether every label of `labels` is shown whole in `width` columns
fn all_fit(labels: &[String], width: usize) -> bool {
    width > 0
        && labels
            .iter()
            .all(|label| label != ELLIPSIS && display_width(label) <= width)
}

/// The width of the widest label of `values` shown in full, in columns:
/// the width an axis's label column is widened to (#1659)
pub(crate) fn widest_label(
    format: impl Fn(&[f64], usize, bool) -> Vec<String>,
    values: &[f64],
) -> u16 {
    format(values, usize::MAX, false)
        .iter()
        .map(|label| display_width_u16(label))
        .max()
        .unwrap_or(0)
}

/// The labels of one Y axis (or any column of numbers) in `columns`
/// columns: each row has its own label, so thinning gains no width, and
/// the ladder is lossless notation, then lossy, then a lone `…` (#1659)
pub(crate) fn fit_column(
    format: impl Fn(&[f64], usize, bool) -> Vec<String>,
    values: &[f64],
    columns: u16,
) -> Vec<String> {
    let width = usize::from(columns);
    let labels = format(values, width, false);
    if all_fit(&labels, width) {
        labels
    } else {
        format(values, width, true)
    }
}

/// `points` (columns from left to right, each with its value) thinned to
/// at most one per `gap` columns: a point is kept `gap` columns or more past
/// the one kept before it, and the last always is, in place of kept ones
/// closer than `gap` to it, so both ends stay (#1661)
pub(crate) fn thin_points(points: &[(u16, f64)], gap: u16) -> Vec<(u16, f64)> {
    let (Some(&first), Some(&last)) = (points.first(), points.last()) else {
        return Vec::new();
    };
    let mut kept = vec![first];
    if points.len() == 1 {
        return kept;
    }
    let after = |kept: &[(u16, f64)]| kept[kept.len() - 1].0.saturating_add(gap);
    for &point in &points[1..points.len() - 1] {
        if point.0 >= after(&kept) {
            kept.push(point);
        }
    }
    while kept.len() > 1 && last.0 < after(&kept) {
        kept.pop();
    }
    // With the first closer than `gap` to the last, the first alone
    if last.0 >= after(&kept) {
        kept.push(last);
    }
    kept
}

/// The columns each label among `points` may take: the fewest columns
/// between two of them less one, so neighbors never touch, or all of
/// `left..right` for one label
fn points_slot(points: &[(u16, f64)], (left, right): (u16, u16)) -> u16 {
    points
        .windows(2)
        .map(|pair| pair[1].0.saturating_sub(pair[0].0))
        .min()
        .map_or(right.saturating_sub(left), |gap| gap.saturating_sub(1))
}

/// The first column of each label, centered on its point's column and kept
/// inside `left..right`; `None` when a label does not fit there or would
/// touch the label before it
fn place(
    points: &[(u16, f64)],
    labels: &[String],
    (left, right): (u16, u16),
) -> Option<Vec<(u16, String)>> {
    let mut next_free = left;
    let mut placed = Vec::with_capacity(labels.len());
    for (&(column, _), label) in points.iter().zip(labels) {
        let width = display_width_u16(label);
        let start = label_start(column, width, (left, right))?;
        if start < next_free {
            return None;
        }
        placed.push((start, label.clone()));
        next_free = start.saturating_add(width).saturating_add(1);
    }
    Some(placed)
}

/// The first column of a label `width` columns wide centered on `column`
/// and moved inside `left..right`, or `None` when it is wider than that
fn label_start(column: u16, width: u16, (left, right): (u16, u16)) -> Option<u16> {
    if width > right.saturating_sub(left) {
        return None;
    }
    Some(
        column
            .saturating_sub(width / 2)
            .min(right - width)
            .max(left),
    )
}

/// The last resort: the last label first, then the others from the left
/// that touch neither it nor the one before them
fn place_keeping_ends(
    points: &[(u16, f64)],
    labels: &[String],
    (left, right): (u16, u16),
) -> Vec<(u16, String)> {
    let mut items: Vec<(u16, &String)> = points
        .iter()
        .zip(labels)
        .filter_map(|(&(column, _), label)| {
            label_start(column, display_width_u16(label), (left, right)).map(|s| (s, label))
        })
        .collect();
    let Some((last_start, last)) = items.pop() else {
        return Vec::new();
    };
    let mut placed = Vec::new();
    let mut next_free = left;
    for (start, label) in items {
        let end = start.saturating_add(display_width_u16(label));
        if start >= next_free && end < last_start {
            placed.push((start, label.clone()));
            next_free = end.saturating_add(1);
        }
    }
    placed.push((last_start, last.clone()));
    placed
}

/// The X labels of one axis on a row inside the columns `left..right`, by
/// the number-fit rule (#1659): `points(gap)` gives the columns to label
/// (with their values) at least `gap` columns apart, both ends kept, and
/// `format(values, width, lossy)` labels them together in `width` columns.
///
/// The labels take the columns between two labeled points less one. The
/// lossless notations come first; when they do not fit, the labels are
/// thinned, a wider gap at a time, until they do or only the ends are left;
/// then the lossy notations, then a lone `…`. A label moved in from an edge
/// takes room from its neighbor: the last steps narrow the slot until no
/// two labels touch. Each label is centered on its
/// column and moved inside `left..right`, never cut and never touching its
/// neighbors. Returns each label with its first column.
pub(crate) fn fit_x_labels(
    points: impl Fn(u16) -> Vec<(u16, f64)>,
    format: impl Fn(&[f64], usize, bool) -> Vec<String>,
    bounds: (u16, u16),
) -> Vec<(u16, String)> {
    let room = bounds.1.saturating_sub(bounds.0);
    let mut gap: u16 = 2;
    loop {
        let shown = points(gap);
        let values: Vec<f64> = shown.iter().map(|&(_, v)| v).collect();
        let slot = points_slot(&shown, bounds);
        let labels = format(&values, usize::from(slot), false);
        if all_fit(&labels, usize::from(slot)) {
            if let Some(placed) = place(&shown, &labels, bounds) {
                return placed;
            }
        }
        if shown.len() <= 2 || gap >= room {
            // The lossy notations, in narrower slots until the labels do
            // not touch (a label moved in from an edge takes room from
            // its neighbor), then a lone `…`
            for width in (1..=slot).rev() {
                let labels = format(&values, usize::from(width), true);
                if let Some(placed) = place(&shown, &labels, bounds) {
                    return placed;
                }
            }
            let labels = format(&values, 1, true);
            return place_keeping_ends(&shown, &labels, bounds);
        }
        gap += 1;
    }
}

/// Draw `labels` (each with its first column, from [`fit_x_labels`]) on row
/// `y`, each cell `style`; a label that would share a cell with `cover` is
/// left out (#1629)
pub(crate) fn draw_x_labels(
    ctx: &mut RenderContext,
    labels: &[(u16, String)],
    y: u16,
    style: Cell,
    cover: Option<Rect>,
) {
    for (start, label) in labels {
        let width = display_width_u16(label);
        if width == 0 || under_cover(cover, (*start, y), width) {
            continue;
        }
        put_label(ctx, label, (*start, y), width, false, style);
    }
}

/// Draw `label` on row `y` in the `columns` cells from column `x`, cut with
/// `…` when it is wider, against the right end of those cells when
/// `right_align` and from `x` otherwise. Each cell is `style` with the
/// label's glyph.
pub(crate) fn put_label(
    ctx: &mut RenderContext,
    label: &str,
    (x, y): (u16, u16),
    columns: u16,
    right_align: bool,
    style: Cell,
) {
    let label = truncate_with_ellipsis(label, usize::from(columns));
    let start = if right_align {
        x.saturating_add(columns.saturating_sub(display_width_u16(&label)))
    } else {
        x
    };
    let mut dx: u16 = 0;
    for ch in label.chars() {
        let mut cell = style;
        cell.symbol = ch;
        ctx.set(start.saturating_add(dx), y, cell);
        dx = dx.saturating_add(char_width(ch) as u16);
    }
}

/// Whether a label on row `y` over the `width` columns from column `x`
/// shares a cell with `cover`, the legend box drawn over the chart: such a
/// label is left out rather than shown in part (#1629)
pub(crate) fn under_cover(cover: Option<Rect>, (x, y): (u16, u16), width: u16) -> bool {
    cover.is_some_and(|c| {
        let rows = c.y..c.y.saturating_add(c.height);
        let end = x.saturating_add(width);
        rows.contains(&y) && x < c.x.saturating_add(c.width) && c.x < end
    })
}

/// Draw text labels (names, not numbers: those go through
/// [`fit_x_labels`]) on row `y`, each `(tick, label)` centered on column
/// `tick` and cut with `…` to `slot` columns, from left to right. A label is kept inside the columns `left..right`: one past
/// an end is moved in, and one moved onto the label before it starts one
/// column after that label, cut with `…` to the columns left, so labels
/// never overwrite each other and the last tick keeps its label while
/// there is room for one (#1622, #1623). A label that would share a cell
/// with `cover` is left out (#1629). Each label's cells are its `style`.
pub(crate) fn put_x_labels(
    ctx: &mut RenderContext,
    labels: impl IntoIterator<Item = (u16, String, Cell)>,
    (y, (left, right)): (u16, (u16, u16)),
    slot: u16,
    cover: Option<Rect>,
) {
    let mut next_free = left;
    for (tick, label, style) in labels {
        let label = truncate_with_ellipsis(&label, usize::from(slot));
        let width = display_width_u16(&label);
        let start = tick
            .saturating_sub(width / 2)
            .min(right.saturating_sub(width))
            .max(next_free);
        let columns = width.min(right.saturating_sub(start));
        if columns == 0 || under_cover(cover, (start, y), columns) {
            continue;
        }
        put_label(ctx, &label, (start, y), columns, false, style);
        next_free = start.saturating_add(columns).saturating_add(1);
    }
}
