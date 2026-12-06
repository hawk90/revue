//! Labels on a shared row: each label takes the free cells around its own
//! columns before it is cut (vertical BarChart values #1693, vertical
//! BarChart and BoxPlot names #1699)

use crate::utils::unicode::{display_width_u16, truncate_with_ellipsis};

/// What another item puts on a label's row
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum RowSpan {
    /// Nothing: its columns are free
    Free,
    /// Something drawn on the row (a bar) at columns `[start, end)`: a
    /// label stops at it
    Block(u16, u16),
    /// Another label that always gets columns `[start, end)`: the free
    /// columns between the two are shared halfway, with one left free
    /// between them
    Label(u16, u16),
}

/// The columns `[left, right)` a label that always gets `own` may take on
/// a row spanning `bounds`, next to the `others` on that row; `None` when
/// no column is left
///
/// A span starting before `own` bounds the label on the left, any other on
/// the right.
pub(crate) fn spread_room(
    own: (u16, u16),
    others: impl IntoIterator<Item = RowSpan>,
    bounds: (u16, u16),
) -> Option<(u16, u16)> {
    let (mut left, mut right) = bounds;
    for span in others {
        match span {
            RowSpan::Free => {}
            RowSpan::Block(start, end) => {
                if start < own.0 {
                    left = left.max(end);
                } else {
                    right = right.min(start);
                }
            }
            RowSpan::Label(start, end) => {
                let before = start < own.0;
                let (a, b) = if before { (end, own.0) } else { (own.1, start) };
                let usable = b.saturating_sub(a).saturating_sub(1);
                if before {
                    left = left.max(b - (usable - usable / 2));
                } else {
                    right = right.min(a + usable / 2);
                }
            }
        }
    }
    (left < right).then_some((left, right))
}

/// The column a label `width` wide starting at `centered` (where it is
/// centered on its item, possibly before column 0) takes inside `room`
pub(crate) fn place_in_room(centered: i32, width: u16, (left, right): (u16, u16)) -> u16 {
    let x = centered
        .min(i32::from(right) - i32::from(width))
        .max(i32::from(left));
    u16::try_from(x).unwrap_or(left)
}

/// Names on one row, each centered on its item and spread over the free
/// cells of the row (#1699): name `i` always gets the columns of `owns[i]`
/// its centered text covers, takes a neighbor's columns its neighbor's
/// shorter name leaves free, and shares the free columns toward a
/// neighbor's name halfway, one column between them. A name that still
/// does not fit is cut with `…` to its room.
///
/// `center(i, w)` is where name `i`, `w` columns wide, starts when centered
/// on its item. Returns each name's column and text; `None` for an empty
/// name or one with no room.
pub(crate) fn spread_names(
    names: &[&str],
    owns: &[(u16, u16)],
    center: impl Fn(usize, u16) -> i32,
    bounds: (u16, u16),
) -> Vec<Option<(u16, String)>> {
    // The columns each name always gets: its centered text inside its own
    let claims: Vec<RowSpan> = names
        .iter()
        .zip(owns)
        .enumerate()
        .map(|(i, (name, &(start, end)))| {
            let w = display_width_u16(name);
            let c = center(i, w);
            let s = c.clamp(i32::from(start), i32::from(end));
            let e = (c + i32::from(w)).clamp(i32::from(start), i32::from(end));
            if s < e {
                // In `start..=end`, so in u16
                RowSpan::Label(s as u16, e as u16)
            } else {
                RowSpan::Free
            }
        })
        .collect();
    names
        .iter()
        .enumerate()
        .map(|(i, name)| {
            let RowSpan::Label(s, e) = claims[i] else {
                return None;
            };
            let others = claims
                .iter()
                .enumerate()
                .filter(|&(j, _)| j != i)
                .map(|(_, &span)| span);
            let (left, right) = spread_room((s, e), others, bounds)?;
            let label = truncate_with_ellipsis(name, usize::from(right - left));
            let w = display_width_u16(&label);
            Some((place_in_room(center(i, w), w, (left, right)), label))
        })
        .collect()
}
