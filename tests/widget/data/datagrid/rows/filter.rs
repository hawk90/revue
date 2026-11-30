//! DataGrid filter + selection interaction tests
//!
//! The selection stays on its row while the row matches, and never points
//! past the filtered rows.

use super::super::footer_cells;
use proptest::prelude::*;
use revue::widget::data::datagrid::{DataGrid, GridColumn, GridRow};

fn make_grid() -> DataGrid {
    DataGrid::new()
        .column(GridColumn::new("name", "Name"))
        .column(GridColumn::new("value", "Value"))
        .row(GridRow::new().cell("name", "Apple").cell("value", "100"))
        .row(GridRow::new().cell("name", "Banana").cell("value", "200"))
        .row(GridRow::new().cell("name", "Cherry").cell("value", "300"))
        .row(GridRow::new().cell("name", "Date").cell("value", "400"))
        .row(
            GridRow::new()
                .cell("name", "Elderberry")
                .cell("value", "500"),
        )
}

#[test]
fn filter_keeps_the_selected_row_while_it_matches() {
    let mut grid = make_grid();

    grid.select_next();
    grid.select_next();
    grid.select_next();
    assert_eq!(grid.selected_row, 3); // Date

    // Apple, Banana, Date match: Date is the third of them
    grid.set_filter("a");
    assert_eq!(grid.filtered_indices(), &[0, 1, 3]);
    assert_eq!(grid.selected_row, 2);

    // Narrower: only Date is left
    grid.set_filter("dat");
    assert_eq!(grid.filtered_indices(), &[3]);
    assert_eq!(grid.selected_row, 0);

    // Cleared: Date is back at its own position
    grid.set_filter("");
    assert_eq!(grid.selected_row, 3);
}

#[test]
fn filter_keeps_the_last_row_selected() {
    let mut grid = make_grid();
    grid.select_last();
    assert_eq!(grid.selected_row, 4); // Elderberry

    grid.set_filter("rr"); // Cherry, Elderberry
    assert_eq!(grid.filtered_indices(), &[2, 4]);
    assert_eq!(grid.selected_row, 1);
}

#[test]
fn filter_selects_the_first_row_when_the_selected_row_is_filtered_out() {
    let mut grid = make_grid();
    grid.select_next();
    grid.select_next();
    assert_eq!(grid.selected_row, 2); // Cherry

    grid.set_filter("a"); // Apple, Banana, Date
    assert_eq!(grid.selected_row, 0);
    assert_eq!(grid.scroll_row, 0);

    // The first row now, not Cherry, stays selected when the filter is cleared
    grid.set_filter("");
    assert_eq!(grid.selected_row, 0);
}

#[test]
fn filter_on_an_empty_grid_selects_nothing_past_the_end() {
    let mut grid = DataGrid::new().column(GridColumn::new("name", "Name"));
    grid.set_filter("a");
    assert_eq!(grid.selected_row, 0);
    assert_eq!(grid.scroll_row, 0);
    grid.set_filter("");
    assert_eq!(grid.selected_row, 0);
}

#[test]
fn filter_scrolls_to_the_kept_row() {
    let rows: Vec<GridRow> = (0..30)
        .map(|i| {
            let name = if i >= 20 {
                format!("x{i}")
            } else {
                format!("y{i}")
            };
            GridRow::new().cell("name", name)
        })
        .collect();
    let mut grid = DataGrid::new()
        .column(GridColumn::new("name", "Name"))
        .rows(rows);
    for _ in 0..25 {
        grid.select_next();
    }
    assert_eq!(grid.selected_row, 25);
    let viewport = 10; // the viewport height before the first render
    assert!(grid.scroll_row > 0);

    // x20..x29 are left; x25 is the sixth of them and stays in view
    grid.set_filter("x");
    assert_eq!(grid.selected_row, 5);
    assert!(grid.scroll_row <= 5 && 5 < grid.scroll_row + viewport);

    // Cleared: x25 is back at 25 and still in view
    grid.set_filter("");
    assert_eq!(grid.selected_row, 25);
    assert!(grid.scroll_row <= 25 && 25 < grid.scroll_row + viewport);
}

#[test]
fn test_filter_resets_scroll_to_zero() {
    let mut grid = make_grid();
    grid.scroll_row = 3;

    grid.set_filter("cherry");
    assert_eq!(grid.scroll_row, 0);
}

#[test]
fn test_filter_then_navigate_works() {
    let mut grid = make_grid();
    grid.set_filter("a");

    let count = grid.filtered_count();
    assert!(count > 0);

    grid.select_next();
    assert_eq!(grid.selected_row, 1);
}

#[test]
fn test_filter_empty_result() {
    let mut grid = make_grid();
    grid.set_filter("zzzzz");

    assert_eq!(grid.filtered_count(), 0);
    assert_eq!(grid.selected_row, 0);
}

#[test]
fn test_filtering() {
    let mut grid = DataGrid::new()
        .column(GridColumn::new("name", "Name"))
        .row(GridRow::new().cell("name", "Alice"))
        .row(GridRow::new().cell("name", "Bob"))
        .row(GridRow::new().cell("name", "Alex"));

    grid.set_filter("al");

    let filtered = grid.filtered_rows();
    assert_eq!(filtered.len(), 2);
}

#[test]
fn test_filter_cache() {
    let mut grid = DataGrid::new()
        .column(GridColumn::new("name", "Name"))
        .row(GridRow::new().cell("name", "Alice"))
        .row(GridRow::new().cell("name", "Bob"))
        .row(GridRow::new().cell("name", "Alex"))
        .row(GridRow::new().cell("name", "Charlie"));

    // Initial: all 4 rows
    assert_eq!(grid.filtered_count(), 4);

    // Multiple calls should use cache
    assert_eq!(grid.filtered_count(), 4);
    assert_eq!(grid.row_count(), 4);

    // Filter: only "al" matches
    grid.set_filter("al");
    assert_eq!(grid.filtered_count(), 2);

    // Cache should be invalidated and recomputed
    assert_eq!(grid.filtered_rows().len(), 2);

    // Clear filter
    grid.set_filter("");
    assert_eq!(grid.filtered_count(), 4);
}

#[test]
fn test_filter_specific_column() {
    let mut grid = DataGrid::new()
        .column(GridColumn::new("a", "A"))
        .column(GridColumn::new("b", "B"))
        .row(GridRow::new().cell("a", "Alice").cell("b", "Smith"))
        .row(GridRow::new().cell("a", "Bob").cell("b", "Alice"));

    grid.filter_column = Some(0);
    grid.set_filter("alice");

    // Should only match first row (column A)
    assert_eq!(grid.filtered_count(), 1);
}

#[test]
fn test_filter_cancels_edit() {
    let mut grid = DataGrid::new()
        .column(GridColumn::new("a", "A").editable(true))
        .row(GridRow::new().cell("a", "test"));

    grid.start_edit();
    assert!(grid.is_editing());

    grid.set_filter("x");
    assert!(!grid.is_editing());
}

#[test]
fn non_filterable_column_does_not_match_the_filter() {
    let mut grid = DataGrid::new()
        .column(GridColumn::new("a", "A"))
        .column(GridColumn::new("b", "B").filterable(false))
        .row(GridRow::new().cell("a", "Alice").cell("b", "x"))
        .row(GridRow::new().cell("a", "Bob").cell("b", "Alice"));

    grid.set_filter("alice");
    assert_eq!(grid.filtered_count(), 1);
    assert_eq!(grid.filtered_rows()[0].get("a"), Some("Alice"));

    // Filtering on the non-filterable column directly matches nothing.
    grid.filter_column = Some(1);
    grid.set_filter("alice");
    assert_eq!(grid.filtered_count(), 0);
}

#[test]
fn test_datagrid_recompute_cache_initializes() {
    let mut grid = DataGrid::new()
        .column(GridColumn::new("a", "A"))
        .row(GridRow::new().cell("a", "1"))
        .row(GridRow::new().cell("a", "2"));

    grid.recompute_cache();
    assert_eq!(grid.filtered_cache, vec![0, 1]);
}

#[test]
fn test_datagrid_filtered_indices() {
    let grid = DataGrid::new()
        .column(GridColumn::new("a", "A"))
        .row(GridRow::new().cell("a", "1"))
        .row(GridRow::new().cell("a", "2"));

    assert_eq!(grid.filtered_indices(), &[0, 1]);
}

#[test]
fn test_datagrid_filtered_count() {
    let grid = DataGrid::new()
        .column(GridColumn::new("a", "A"))
        .row(GridRow::new().cell("a", "1"))
        .row(GridRow::new().cell("a", "2"))
        .row(GridRow::new().cell("a", "3"));

    assert_eq!(grid.filtered_count(), 3);
}

#[test]
fn test_datagrid_filtered_rows() {
    let grid = DataGrid::new()
        .column(GridColumn::new("a", "A"))
        .row(GridRow::new().cell("a", "x"))
        .row(GridRow::new().cell("a", "y"));

    let rows = grid.filtered_rows();
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0].get("a"), Some("x"));
    assert_eq!(rows[1].get("a"), Some("y"));
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(256))]

    /// The filter keeps the rows with a cell that contains the text, case
    /// insensitively, in their order; the footer sum covers only those rows
    #[test]
    fn filter_keeps_the_matching_rows_and_the_footer_follows(
        rows in prop::collection::vec(("[a-cA-C]{0,4}", 0u32..100), 0..30),
        needle in "[a-cA-C]{0,2}",
    ) {
        let mut grid = DataGrid::new()
            .column(GridColumn::new("name", "Name").width(10))
            .column(GridColumn::new("value", "Value").width(20))
            .rows(
                rows.iter()
                    .map(|(name, value)| GridRow::new().cell("name", name.clone()).cell("value", value.to_string()))
                    .collect(),
            )
            .add_sum("value");
        grid.set_filter(needle.clone());

        let needle = needle.to_lowercase();
        let expected: Vec<usize> = rows
            .iter()
            .enumerate()
            .filter(|(_, (name, value))| name.to_lowercase().contains(&needle) || value.to_string().contains(&needle))
            .map(|(i, _)| i)
            .collect();
        prop_assert_eq!(grid.filtered_indices(), &expected[..]);

        let sum: u32 = expected.iter().map(|&i| rows[i].1).sum();
        let footer = if expected.is_empty() { "Sum: —".to_string() } else { format!("Sum: {sum}") };
        prop_assert_eq!(&footer_cells(&grid, 0)[1], &footer);
    }
}
