//! Pie chart labels around the pie
//!
//! Each label sits just outside the pie on its slice's middle angle. The
//! pie is sized so every label fits the area where it can be (#1689); a
//! label that still does not fit is moved inside the area, then to the
//! nearest row where it covers no other label, the legend or the pie. A
//! label with no such row is left out.

use super::slices::share_value;
use super::{PieChart, PieLabelStyle};
use crate::layout::Rect;
use crate::render::Cell;
use crate::style::Color;
use crate::utils::number_fit::{fit_percent, format_set, largest_remainder};
use crate::utils::unicode::{display_width, display_width_u16, truncate_with_ellipsis};
use crate::widget::traits::RenderContext;

/// How far out a label sits, in radii: past the pie's edge
const LABEL_DISTANCE: f64 = 1.3;

/// Where the pie and its labels go in the area (relative coordinates)
#[derive(Clone, Copy, Debug)]
pub(super) struct PieFrame {
    /// The pie's center cell
    pub center: (u16, u16),
    /// The pie's radius in columns; it is half as many rows tall
    pub radius: u16,
    /// The first row below the title
    pub top: u16,
}

/// Whether `a` and `b` share a cell
fn overlaps(a: Rect, b: Rect) -> bool {
    a.x < b.x.saturating_add(b.width)
        && b.x < a.x.saturating_add(a.width)
        && a.y < b.y.saturating_add(b.height)
        && b.y < a.y.saturating_add(a.height)
}

impl PieChart {
    /// Each slice's label text, at most `width` columns, in slice order;
    /// empty when the chart has no labels or nothing to share
    ///
    /// Names are cut with `…`. Numbers are never cut: the values are
    /// formatted together by the number-fit rule (#1659, #1690), and a
    /// share is a whole percent.
    pub(super) fn label_texts(&self, width: u16) -> Vec<String> {
        let total = self.total();
        if matches!(self.labels, PieLabelStyle::None) || total == 0.0 {
            return Vec::new();
        }
        let width = usize::from(width);

        // Whole percents that sum to 100; a slice with a size never reads 0%
        let values: Vec<f64> = self.slices.iter().map(|s| s.value).collect();
        let parts = largest_remainder(&values, 100);
        let percent = |i: usize, width: usize| {
            let ratio = if parts[i] == 0 {
                // More than 100 slices with a size: the ones left without a
                // unit read their own share (1%) rather than 0%
                share_value(self.slices[i].value) / total
            } else {
                parts[i] as f64 / 100.0
            };
            fit_percent(ratio, width, Some(0))
        };

        match self.labels {
            PieLabelStyle::None => Vec::new(),
            PieLabelStyle::Value => format_set(&values, width, None),
            PieLabelStyle::Percent => (0..self.slices.len()).map(|i| percent(i, width)).collect(),
            PieLabelStyle::Label => self
                .slices
                .iter()
                .map(|s| truncate_with_ellipsis(&s.label, width))
                .collect(),
            PieLabelStyle::LabelPercent => (0..self.slices.len())
                .map(|i| {
                    // The name gives way first; the share is kept whole
                    let suffix = format!(" ({})", percent(i, usize::MAX));
                    let room = width.saturating_sub(display_width(&suffix));
                    if room == 0 {
                        return percent(i, width);
                    }
                    let name = truncate_with_ellipsis(&self.slices[i].label, room);
                    format!("{name}{suffix}")
                })
                .collect(),
        }
    }

    /// Each slice's middle angle in radians, in slice order
    pub(super) fn label_angles(&self) -> Vec<f64> {
        let mut current = self.start_angle;
        self.slices
            .iter()
            .map(|slice| {
                let angle = self.slice_angle(slice.value);
                let mid = current + angle / 2.0;
                current += angle;
                mid.to_radians()
            })
            .collect()
    }

    /// The largest radius up to `frame.radius` at which every label of
    /// `texts` lies inside `area` (relative) and below `frame.top`; at
    /// least 1
    pub(super) fn radius_for_labels(&self, texts: &[String], frame: PieFrame, area: Rect) -> u16 {
        let (cx, cy) = (f64::from(frame.center.0), f64::from(frame.center.1));
        let (left, right) = (f64::from(area.x), f64::from(area.x) + f64::from(area.width));
        let bottom = f64::from(area.y) + f64::from(area.height);
        let top = f64::from(frame.top);
        let mut radius = f64::from(frame.radius);
        for (i, (text, angle)) in texts.iter().zip(self.label_angles()).enumerate() {
            let w = display_width(text) as f64;
            let (cos, sin) = (angle.cos(), angle.sin());
            // An exploded slice's label moves out with it: its share of the
            // radius on top of the label's own (#1689)
            let explode = if self.explode == Some(i) {
                self.explode_distance
            } else {
                0.0
            };
            let columns = LABEL_DISTANCE + explode;
            // Columns: a label right of the center starts at its point,
            // one left of it ends there
            if cos > 0.0 {
                radius = radius.min((right - cx - w) / (columns * cos));
            } else if cos < 0.0 {
                radius = radius.min((cx - left - w) / (columns * -cos));
            }
            // Rows: half as far out as columns, from `top` to the last row
            let rows = columns / 2.0;
            if sin > 0.0 {
                radius = radius.min((bottom - 1.0 - cy) / (rows * sin));
            } else if sin < 0.0 {
                radius = radius.min((cy - top) / (rows * -sin));
            }
        }
        radius.floor().max(1.0) as u16
    }

    /// Render `texts` around the pie of `frame`, in the chart's `chrome`
    /// color, clear of each other, the pie and `legend` (its box)
    pub(super) fn render_labels(
        &self,
        ctx: &mut RenderContext,
        texts: &[String],
        frame: PieFrame,
        legend: Option<Rect>,
        chrome: Color,
    ) {
        let area = ctx.area;
        if frame.top >= area.height {
            return;
        }
        let (cx, cy) = frame.center;
        let radius = f64::from(frame.radius);
        let last_row = area.height - 1;

        // The exploded slice is drawn away from the center: its cells are
        // in a circle moved by its offset
        let exploded = self.explode.and_then(|i| {
            let angle = *self.label_angles().get(i)?;
            Some(self.explode_offset(i, angle, frame.radius))
        });
        let in_circle = |x: u16, y: u16, (ox, oy): (f64, f64)| {
            let dx = f64::from(x) - f64::from(cx) - ox.trunc();
            let dy = (f64::from(y) - f64::from(cy) - oy.trunc()) * 2.0;
            (dx * dx + dy * dy).sqrt() <= radius
        };
        let in_pie = |x: u16, y: u16| {
            in_circle(x, y, (0.0, 0.0)) || exploded.is_some_and(|o| in_circle(x, y, o))
        };
        let mut placed: Vec<Rect> = Vec::new();

        for (i, (text, angle)) in texts.iter().zip(self.label_angles()).enumerate() {
            let w = display_width_u16(text);
            if w == 0 {
                continue;
            }
            // Its point just outside the pie, moved with its slice when
            // that is exploded (#1689); the label starts there right of the
            // center and ends there left of it, inside the area
            let distance = radius * LABEL_DISTANCE;
            let (ox, oy) = self.explode_offset(i, angle, frame.radius);
            let point_x = f64::from(cx) + distance * angle.cos() + ox;
            let point_y = f64::from(cy) + distance * angle.sin() / 2.0 + oy;
            let x = if angle.cos() < 0.0 {
                (point_x - f64::from(w)).max(0.0) as u16
            } else {
                point_x.max(0.0) as u16
            };
            let x = x.min(area.width.saturating_sub(w));
            let y = (point_y.max(0.0) as u16).clamp(frame.top, last_row);

            // Free: off the legend and the pie, and a column apart from
            // every label placed before
            let free = |row: u16| {
                let cells = Rect::new(x, row, w, 1);
                let spaced = Rect::new(x.saturating_sub(1), row, w.saturating_add(2), 1);
                legend.is_none_or(|box_| !overlaps(box_, cells))
                    && !placed.iter().any(|&p| overlaps(p, spaced))
                    && (x..x.saturating_add(w)).all(|col| !in_pie(col, row))
            };
            // The nearest free row, away from the pie's center first
            let away_down = angle.sin() >= 0.0;
            let row = (0..=last_row - frame.top)
                .flat_map(|d| {
                    let down = y.checked_add(d).filter(|&r| r <= last_row);
                    let up = y.checked_sub(d).filter(|&r| r >= frame.top);
                    if away_down {
                        [down, up]
                    } else {
                        [up, down]
                    }
                })
                .flatten()
                .find(|&row| free(row));
            let Some(row) = row else {
                continue;
            };

            ctx.put_str_with(x, row, text, area.width, |ch| Cell::new(ch).fg(chrome));
            placed.push(Rect::new(x, row, w, 1));
        }
    }
}
