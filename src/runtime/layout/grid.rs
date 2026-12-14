//! Grid layout algorithm
//!
//! CSS Grid-like layout implementation optimized for TUI.

use super::node::{ComputedLayout, LayoutNode};
use super::tree::LayoutTree;
use crate::style::GridTrack;

/// Maximum grid dimensions to prevent unbounded memory allocation
const MAX_GRID_SIZE: usize = 1000;

/// Compute grid layout for a node and its children
pub fn compute_grid(
    tree: &mut LayoutTree,
    node_id: u64,
    available_width: u16,
    available_height: u16,
) {
    let node = match tree.get(node_id) {
        Some(n) => n,
        None => return,
    };

    let padding = node.spacing.padding;
    let col_gap = node.flex.column_gap.unwrap_or(node.flex.gap);
    let row_gap = node.flex.row_gap.unwrap_or(node.flex.gap);
    // Use references for template vectors (often large, expensive to clone)
    let template_columns = &node.grid.template_columns;
    let template_rows = &node.grid.template_rows;
    // Collect just child IDs (Vec<u64> is cheap to clone)
    let children: Vec<u64> = node.children.to_vec();

    if children.is_empty() {
        return;
    }

    // Calculate content area
    let content_width = available_width
        .saturating_sub(padding.left)
        .saturating_sub(padding.right);
    let content_height = available_height
        .saturating_sub(padding.top)
        .saturating_sub(padding.bottom);

    // Determine grid dimensions
    let num_cols = if template_columns.is_empty() {
        // Auto-detect: use square root of children count, minimum 1
        ((children.len() as f32).sqrt().ceil() as usize).clamp(1, MAX_GRID_SIZE)
    } else {
        template_columns.len().min(MAX_GRID_SIZE)
    };

    let num_rows = if template_rows.is_empty() {
        // Auto-detect: calculate needed rows
        let needed = children.len().div_ceil(num_cols);
        needed.clamp(1, MAX_GRID_SIZE)
    } else {
        template_rows.len().min(MAX_GRID_SIZE)
    };

    // Calculate track sizes
    let col_sizes = calculate_track_sizes(content_width, template_columns, num_cols, col_gap);
    let row_sizes = calculate_track_sizes(content_height, template_rows, num_rows, row_gap);

    // Calculate track positions
    let col_positions = track_positions(&col_sizes, col_gap);
    let row_positions = track_positions(&row_sizes, row_gap);

    // Place children
    for (i, &child_id) in children.iter().enumerate() {
        let child = match tree.get(child_id) {
            Some(c) => c,
            None => continue,
        };

        // Get placement or auto-place
        let (col, row, col_span, row_span) = get_placement(child, i, num_cols);

        // Clamp to grid bounds
        let col = col.min(num_cols.saturating_sub(1));
        let row = row.min(num_rows.saturating_sub(1));
        let col_end = (col + col_span).min(num_cols);
        let row_end = (row + row_span).min(num_rows);

        // Calculate position and size from tracks
        let x = col_positions.get(col).copied().unwrap_or(0);
        let y = row_positions.get(row).copied().unwrap_or(0);

        // Width spans multiple columns (including gaps between them)
        let x_end = col_positions.get(col_end).copied().unwrap_or(x);
        let w = if col_end > col && col_end <= col_positions.len() {
            x_end
                .saturating_sub(x)
                .saturating_sub(if col_end < num_cols { col_gap } else { 0 })
        } else {
            col_sizes.get(col).copied().unwrap_or(0)
        };

        // Height spans multiple rows
        let y_end = row_positions.get(row_end).copied().unwrap_or(y);
        let h = if row_end > row && row_end <= row_positions.len() {
            y_end
                .saturating_sub(y)
                .saturating_sub(if row_end < num_rows { row_gap } else { 0 })
        } else {
            row_sizes.get(row).copied().unwrap_or(0)
        };

        // Update child's computed layout
        if let Some(child_mut) = tree.get_mut(child_id) {
            child_mut.computed = ComputedLayout::new(
                padding.left.saturating_add(x),
                padding.top.saturating_add(y),
                w,
                h,
            );
        }
    }
}

/// Calculate track sizes from template
fn calculate_track_sizes(
    available: u16,
    template: &[GridTrack],
    count: usize,
    gap: u16,
) -> Vec<u16> {
    if count == 0 {
        return vec![];
    }

    let total_gaps = gap.saturating_mul(count.saturating_sub(1) as u16);
    let available = available.saturating_sub(total_gaps);

    let mut sizes: Vec<u16> = vec![0; count];
    let mut total_fr = 0.0f32;
    let mut remaining = available;

    // If template is empty, treat all as 1fr
    let default_track = GridTrack::Fr(1.0);
    let tracks: Vec<&GridTrack> = if template.is_empty() {
        vec![&default_track; count]
    } else {
        // Extend template to cover all tracks
        (0..count)
            .map(|i| template.get(i).unwrap_or(&default_track))
            .collect()
    };

    // First pass: calculate fixed sizes and collect fr units
    for (i, track) in tracks.iter().enumerate() {
        match track {
            GridTrack::Fixed(size) => {
                sizes[i] = *size;
                remaining = remaining.saturating_sub(*size);
            }
            GridTrack::Fr(fr) => {
                total_fr += fr;
            }
            GridTrack::Auto | GridTrack::MinContent | GridTrack::MaxContent => {
                // Treat as 1fr for simplicity
                total_fr += 1.0;
            }
        }
    }

    // Second pass: distribute remaining space to fr units
    if total_fr > 0.0 {
        // The fr and auto tracks (an auto track counts as 1fr)
        let fr_indices: Vec<usize> = tracks
            .iter()
            .enumerate()
            .filter(|(_, t)| {
                matches!(
                    t,
                    GridTrack::Fr(_)
                        | GridTrack::Auto
                        | GridTrack::MinContent
                        | GridTrack::MaxContent
                )
            })
            .map(|(i, _)| i)
            .collect();

        // Rounded at the cumulative boundaries, so equal tracks differ by
        // at most a cell instead of the last one taking the rest (#1514)
        let weights: Vec<f32> = fr_indices
            .iter()
            .map(|&i| match tracks[i] {
                GridTrack::Fr(fr) => *fr,
                _ => 1.0,
            })
            .collect();
        let shares = crate::layout::split_by_weight(remaining, &weights);
        for (&i, size) in fr_indices.iter().zip(shares) {
            sizes[i] = size;
        }
    }

    sizes
}

/// Get cumulative track positions
fn track_positions(sizes: &[u16], gap: u16) -> Vec<u16> {
    let mut positions = Vec::with_capacity(sizes.len() + 1);
    let mut pos = 0u16;
    positions.push(pos);

    for (i, &size) in sizes.iter().enumerate() {
        pos = pos.saturating_add(size);
        if i < sizes.len() - 1 {
            pos = pos.saturating_add(gap);
        }
        positions.push(pos);
    }

    positions
}

/// Get placement for a child (explicit or auto)
fn get_placement(
    child: &LayoutNode,
    index: usize,
    num_cols: usize,
) -> (usize, usize, usize, usize) {
    let grid = &child.grid;

    // Check for explicit column placement (1-indexed in style)
    let col = if grid.column.start > 0 {
        (grid.column.start - 1) as usize
    } else {
        index % num_cols
    };

    // Check for explicit row placement
    let row = if grid.row.start > 0 {
        (grid.row.start - 1) as usize
    } else {
        index / num_cols
    };

    let col_span = track_span(grid.column);
    let row_span = track_span(grid.row);

    (col, row, col_span.max(1), row_span.max(1))
}

/// How many tracks a placement spans; in `i32`/`u16` so that no `i16`
/// overflows (a span of `i16::MIN` or `i16::MAX - i16::MIN`, #1986)
fn track_span(placement: crate::style::GridPlacement) -> usize {
    if placement.end < 0 {
        // Negative end means span
        usize::from(placement.end.unsigned_abs())
    } else if placement.end > placement.start {
        (i32::from(placement.end) - i32::from(placement.start)) as usize
    } else {
        1
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::style::Display;

    fn setup_grid_tree(
        cols: Vec<GridTrack>,
        rows: Vec<GridTrack>,
        child_count: usize,
    ) -> (LayoutTree, u64, Vec<u64>) {
        let mut tree = LayoutTree::new();

        let mut parent = LayoutNode {
            id: 1,
            display: Display::Grid,
            ..Default::default()
        };
        parent.grid.template_columns = cols;
        parent.grid.template_rows = rows;

        let mut child_ids = Vec::new();
        for i in 0..child_count {
            let child = LayoutNode {
                id: (i + 2) as u64,
                ..Default::default()
            };
            child_ids.push(child.id);
            tree.insert(child);
        }

        parent.children = child_ids.clone();
        tree.insert(parent);
        tree.set_root(1);

        (tree, 1, child_ids)
    }

    /// Placements built in code reach the layout without the parser's
    /// checks: the extremes of `i16` must not overflow (#1986)
    #[test]
    fn test_grid_extreme_placements_do_not_panic() {
        use crate::style::GridPlacement;
        for (start, end) in [
            (1, i16::MIN),
            (0, i16::MIN),
            (i16::MIN, i16::MAX),
            (i16::MAX, i16::MIN),
            (i16::MIN, i16::MIN),
            (i16::MAX, i16::MAX),
            (-1, -1),
        ] {
            let (mut tree, parent_id, child_ids) = setup_grid_tree(
                vec![GridTrack::Fr(1.0), GridTrack::Fr(1.0)],
                vec![GridTrack::Fr(1.0)],
                1,
            );
            let placement = GridPlacement::from_to(start, end);
            let child = tree.get_mut(child_ids[0]).unwrap();
            child.grid.column = placement;
            child.grid.row = placement;
            compute_grid(&mut tree, parent_id, 100, 50);
            let computed = tree.get(child_ids[0]).unwrap().computed;
            assert!(computed.x + computed.width <= 100, "{start} / {end}");
        }
        // A span of i16::MIN tracks still spans the whole grid
        let (mut tree, parent_id, child_ids) = setup_grid_tree(
            vec![GridTrack::Fr(1.0), GridTrack::Fr(1.0)],
            vec![GridTrack::Fr(1.0)],
            1,
        );
        tree.get_mut(child_ids[0]).unwrap().grid.column = GridPlacement::from_to(1, i16::MIN);
        compute_grid(&mut tree, parent_id, 100, 50);
        let computed = tree.get(child_ids[0]).unwrap().computed;
        assert_eq!((computed.x, computed.width), (0, 100));
    }

    #[test]
    fn test_grid_equal_columns() {
        let (mut tree, parent_id, child_ids) = setup_grid_tree(
            vec![GridTrack::Fr(1.0), GridTrack::Fr(1.0)],
            vec![GridTrack::Fr(1.0)],
            2,
        );

        compute_grid(&mut tree, parent_id, 100, 50);

        let child1 = tree.get(child_ids[0]).unwrap();
        assert_eq!(child1.computed.x, 0);
        assert_eq!(child1.computed.width, 50);

        let child2 = tree.get(child_ids[1]).unwrap();
        assert_eq!(child2.computed.x, 50);
        assert_eq!(child2.computed.width, 50);
    }

    #[test]
    fn test_grid_fixed_columns() {
        let (mut tree, parent_id, child_ids) = setup_grid_tree(
            vec![GridTrack::Fixed(30), GridTrack::Fr(1.0)],
            vec![GridTrack::Fr(1.0)],
            2,
        );

        compute_grid(&mut tree, parent_id, 100, 50);

        let child1 = tree.get(child_ids[0]).unwrap();
        assert_eq!(child1.computed.width, 30);

        let child2 = tree.get(child_ids[1]).unwrap();
        assert_eq!(child2.computed.width, 70); // Remaining space
    }

    #[test]
    fn test_grid_with_gap() {
        let (mut tree, parent_id, child_ids) = setup_grid_tree(
            vec![GridTrack::Fr(1.0), GridTrack::Fr(1.0)],
            vec![GridTrack::Fr(1.0)],
            2,
        );

        if let Some(parent) = tree.get_mut(parent_id) {
            parent.flex.gap = 10;
        }

        compute_grid(&mut tree, parent_id, 100, 50);

        // 100 - 10 gap = 90 / 2 = 45 each
        let child1 = tree.get(child_ids[0]).unwrap();
        assert_eq!(child1.computed.width, 45);

        let child2 = tree.get(child_ids[1]).unwrap();
        assert_eq!(child2.computed.x, 55); // 45 + 10 gap
    }

    #[test]
    fn test_grid_auto_rows() {
        let (mut tree, parent_id, child_ids) = setup_grid_tree(
            vec![GridTrack::Fr(1.0), GridTrack::Fr(1.0)],
            vec![], // Auto rows
            4,
        );

        compute_grid(&mut tree, parent_id, 100, 100);

        // Should create 2 rows
        let child1 = tree.get(child_ids[0]).unwrap();
        assert_eq!(child1.computed.y, 0);

        let child3 = tree.get(child_ids[2]).unwrap();
        assert_eq!(child3.computed.y, 50); // Second row
    }

    #[test]
    fn test_track_sizes_calculation() {
        let sizes = calculate_track_sizes(
            100,
            &[GridTrack::Fixed(20), GridTrack::Fr(1.0), GridTrack::Fr(2.0)],
            3,
            0,
        );

        assert_eq!(sizes[0], 20); // Fixed
        assert_eq!(sizes[1], 27); // 80 / 3 = 26.67 rounds to 27
        assert_eq!(sizes[2], 53); // 80 * 2 / 3 = 53.33 rounds to 53
    }

    /// Every fr track 0fr: the weights sum to 0, so the fr tracks get no
    /// space (an equal split would give each one a share, #1532)
    #[test]
    fn test_track_sizes_all_zero_fr_get_no_space() {
        let zero = [GridTrack::Fr(0.0), GridTrack::Fr(0.0), GridTrack::Fr(0.0)];
        assert_eq!(calculate_track_sizes(100, &zero, 3, 0), [0, 0, 0]);
        let with_fixed = [GridTrack::Fixed(10), GridTrack::Fr(0.0), GridTrack::Fr(0.0)];
        assert_eq!(calculate_track_sizes(100, &with_fixed, 3, 0), [10, 0, 0]);

        let (mut tree, parent_id, child_ids) = setup_grid_tree(
            vec![GridTrack::Fr(0.0), GridTrack::Fr(0.0)],
            vec![GridTrack::Fr(1.0)],
            2,
        );
        compute_grid(&mut tree, parent_id, 100, 50);
        for &id in &child_ids {
            let c = &tree.get(id).unwrap().computed;
            assert_eq!((c.x, c.width, c.height), (0, 0, 50));
        }
    }

    #[test]
    fn test_track_positions() {
        let sizes = vec![30, 40, 30];
        let positions = track_positions(&sizes, 5);

        assert_eq!(positions, vec![0, 35, 80, 110]);
    }

    #[test]
    fn test_grid_explicit_placement() {
        let (mut tree, parent_id, child_ids) = setup_grid_tree(
            vec![GridTrack::Fr(1.0), GridTrack::Fr(1.0), GridTrack::Fr(1.0)],
            vec![GridTrack::Fr(1.0), GridTrack::Fr(1.0)],
            2,
        );

        // Place first child at column 3, row 2 (1-indexed)
        if let Some(child) = tree.get_mut(child_ids[0]) {
            child.grid.column.start = 3;
            child.grid.row.start = 2;
        }

        // Place second child at column 1, row 1
        if let Some(child) = tree.get_mut(child_ids[1]) {
            child.grid.column.start = 1;
            child.grid.row.start = 1;
        }

        compute_grid(&mut tree, parent_id, 90, 60);

        // Each cell: 30x30
        let child1 = tree.get(child_ids[0]).unwrap();
        assert_eq!(child1.computed.x, 60); // Column 3 (0-indexed: 2) * 30
        assert_eq!(child1.computed.y, 30); // Row 2 (0-indexed: 1) * 30

        let child2 = tree.get(child_ids[1]).unwrap();
        assert_eq!(child2.computed.x, 0);
        assert_eq!(child2.computed.y, 0);
    }

    #[test]
    fn test_grid_spanning_columns() {
        let (mut tree, parent_id, child_ids) = setup_grid_tree(
            vec![GridTrack::Fr(1.0), GridTrack::Fr(1.0), GridTrack::Fr(1.0)],
            vec![GridTrack::Fr(1.0)],
            1,
        );

        // Span 2 columns using negative end (span notation)
        if let Some(child) = tree.get_mut(child_ids[0]) {
            child.grid.column.start = 1;
            child.grid.column.end = -2; // Span 2 columns
        }

        compute_grid(&mut tree, parent_id, 90, 30);

        let child = tree.get(child_ids[0]).unwrap();
        // Should span columns 1-2 (60 pixels)
        assert_eq!(child.computed.width, 60);
    }

    #[test]
    fn test_grid_spanning_rows() {
        let (mut tree, parent_id, child_ids) = setup_grid_tree(
            vec![GridTrack::Fr(1.0)],
            vec![GridTrack::Fr(1.0), GridTrack::Fr(1.0), GridTrack::Fr(1.0)],
            1,
        );

        // Span 2 rows
        if let Some(child) = tree.get_mut(child_ids[0]) {
            child.grid.row.start = 1;
            child.grid.row.end = 3; // End at row 3 (span 2)
        }

        compute_grid(&mut tree, parent_id, 30, 90);

        let child = tree.get(child_ids[0]).unwrap();
        assert_eq!(child.computed.height, 60); // 2 rows
    }

    #[test]
    fn test_grid_auto_placement_many_items() {
        let (mut tree, parent_id, child_ids) = setup_grid_tree(
            vec![GridTrack::Fr(1.0), GridTrack::Fr(1.0)], // 2 columns
            vec![],                                       // Auto rows
            6,
        );

        compute_grid(&mut tree, parent_id, 100, 90);

        // Should create 3 rows for 6 items in 2 columns
        // Row heights: 90 / 3 = 30 each

        // First row
        let c1 = tree.get(child_ids[0]).unwrap();
        assert_eq!(c1.computed.y, 0);

        let c2 = tree.get(child_ids[1]).unwrap();
        assert_eq!(c2.computed.y, 0);

        // Second row
        let c3 = tree.get(child_ids[2]).unwrap();
        assert_eq!(c3.computed.y, 30);

        // Third row
        let c5 = tree.get(child_ids[4]).unwrap();
        assert_eq!(c5.computed.y, 60);
    }

    #[test]
    fn test_grid_empty_template() {
        // No template defined - should auto-detect grid size
        let (mut tree, parent_id, child_ids) = setup_grid_tree(vec![], vec![], 4);

        compute_grid(&mut tree, parent_id, 100, 100);

        // 4 items, sqrt(4) = 2, so 2x2 grid
        let c1 = tree.get(child_ids[0]).unwrap();
        assert_eq!(c1.computed.x, 0);
        assert_eq!(c1.computed.y, 0);

        let c2 = tree.get(child_ids[1]).unwrap();
        assert_eq!(c2.computed.x, 50); // Second column

        let c3 = tree.get(child_ids[2]).unwrap();
        assert_eq!(c3.computed.y, 50); // Second row
    }

    #[test]
    fn test_grid_single_item() {
        let (mut tree, parent_id, child_ids) =
            setup_grid_tree(vec![GridTrack::Fr(1.0)], vec![GridTrack::Fr(1.0)], 1);

        compute_grid(&mut tree, parent_id, 100, 50);

        let child = tree.get(child_ids[0]).unwrap();
        assert_eq!(child.computed.width, 100);
        assert_eq!(child.computed.height, 50);
    }

    #[test]
    fn test_grid_with_padding() {
        let (mut tree, parent_id, child_ids) = setup_grid_tree(
            vec![GridTrack::Fr(1.0), GridTrack::Fr(1.0)],
            vec![GridTrack::Fr(1.0)],
            2,
        );

        if let Some(parent) = tree.get_mut(parent_id) {
            parent.spacing.padding = crate::layout::node::Edges {
                top: 10,
                right: 10,
                bottom: 10,
                left: 10,
            };
        }

        compute_grid(&mut tree, parent_id, 100, 50);

        // Content: 80x30, each cell: 40x30
        let child1 = tree.get(child_ids[0]).unwrap();
        assert_eq!(child1.computed.x, 10); // Padding
        assert_eq!(child1.computed.y, 10);
        assert_eq!(child1.computed.width, 40);

        let child2 = tree.get(child_ids[1]).unwrap();
        assert_eq!(child2.computed.x, 50); // 10 + 40
    }

    #[test]
    fn test_grid_empty_children() {
        let mut tree = LayoutTree::new();
        let parent = LayoutNode {
            id: 1,
            display: Display::Grid,
            children: vec![],
            ..Default::default()
        };
        tree.insert(parent);
        tree.set_root(1);

        // Should not panic
        compute_grid(&mut tree, 1, 100, 100);
    }
    #[test]
    fn equal_fr_tracks_differ_by_at_most_a_cell() {
        // The last track took the remainder: 2, 2, 2, 0 (#1514)
        let t = vec![GridTrack::Fr(1.0); 4];
        assert_eq!(calculate_track_sizes(6, &t, 4, 0), [2, 1, 2, 1]);
        assert_eq!(
            calculate_track_sizes(
                7,
                &[GridTrack::Fixed(1), GridTrack::Fr(1.0), GridTrack::Fr(2.0)],
                3,
                0
            ),
            [1, 2, 4]
        );
    }
}
