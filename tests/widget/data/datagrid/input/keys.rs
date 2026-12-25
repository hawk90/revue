//! DataGrid key handling tests

use revue::event::Key;
use revue::widget::data::datagrid::{DataGrid, GridColumn, GridRow};

#[test]
fn test_handle_key_navigation() {
    let mut grid = DataGrid::new()
        .column(GridColumn::new("a", "A"))
        .column(GridColumn::new("b", "B"))
        .row(GridRow::new().cell("a", "1").cell("b", "2"))
        .row(GridRow::new().cell("a", "3").cell("b", "4"));

    // Vim keys: the arrows, then g and G for the first and last row
    assert!(grid.handle_key(&Key::Char('j')));
    assert_eq!(grid.selected_row, 1);

    assert!(grid.handle_key(&Key::Char('k')));
    assert_eq!(grid.selected_row, 0);

    assert!(grid.handle_key(&Key::Char('l')));
    assert_eq!(grid.selected_col, 1);

    assert!(grid.handle_key(&Key::Char('h')));
    assert_eq!(grid.selected_col, 0);

    assert!(grid.handle_key(&Key::Char('g')));
    assert_eq!(grid.selected_row, 0);

    assert!(grid.handle_key(&Key::Char('G')));
    assert_eq!(grid.selected_row, 1);
}

#[test]
fn test_handle_key_enter_non_editable() {
    let mut grid = DataGrid::new()
        .column(GridColumn::new("a", "A").editable(false).sortable(true))
        .row(GridRow::new().cell("a", "B"))
        .row(GridRow::new().cell("a", "A"));

    // Enter on a column that is not editable sorts by it
    grid.handle_key(&Key::Enter);
    assert_eq!(grid.sort_column, Some(0));
}

#[test]
fn test_handle_key_space_multi_select() {
    let mut grid = DataGrid::new()
        .multi_select(true)
        .column(GridColumn::new("a", "A"))
        .row(GridRow::new().cell("a", "1"));

    assert!(grid.handle_key(&Key::Char(' ')));
    assert!(grid.rows[0].selected);
}

#[test]
fn test_handle_key_unhandled() {
    let mut grid = DataGrid::new()
        .column(GridColumn::new("a", "A"))
        .row(GridRow::new().cell("a", "1"));

    assert!(!grid.handle_key(&Key::Tab));
}
