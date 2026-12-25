//! Selection manipulation for the multi-select widget tests

use revue::widget::{MultiSelect, MultiSelectOption};

fn create_test_select() -> MultiSelect {
    MultiSelect::new().options(vec!["Apple", "Banana", "Cherry", "Date", "Elderberry"])
}

/// Put the tag cursor on tag `pos` (entering from the right, as the Left key does).
fn tag_cursor_at(select: &mut MultiSelect, pos: usize) {
    let last = select.selection_count() - 1;
    select.tag_cursor_left();
    for _ in pos..last {
        select.tag_cursor_left();
    }
    assert_eq!(select.get_tag_cursor(), Some(pos));
}

// State query tests

#[test]
fn test_is_open_after_open() {
    let mut select = create_test_select();

    select.open();

    assert!(select.is_open());
}

#[test]
fn test_is_open_after_close() {
    let mut select = create_test_select();
    select.open();

    select.close();

    assert!(!select.is_open());
}

#[test]
fn test_get_selected_values_empty() {
    let select = create_test_select();

    let values = select.get_selected_values();

    assert!(values.is_empty());
}

#[test]
fn test_get_selected_values() {
    let select = MultiSelect::new()
        .options(vec!["Apple", "Banana", "Cherry"])
        .selected_indices(vec![0, 2]);

    let values = select.get_selected_values();

    assert_eq!(values.len(), 2);
    assert_eq!(values[0], "Apple");
    assert_eq!(values[1], "Cherry");
}

#[test]
fn test_get_selected_labels() {
    let select = MultiSelect::new()
        .options_detailed(vec![
            MultiSelectOption::new("Display Apple", "apple"),
            MultiSelectOption::new("Display Banana", "banana"),
        ])
        .selected_indices(vec![0, 1]);

    let labels = select.get_selected_labels();

    assert_eq!(labels.len(), 2);
    assert_eq!(labels[0], "Display Apple");
    assert_eq!(labels[1], "Display Banana");
}

#[test]
fn test_selection_count_empty() {
    let select = create_test_select();

    let count = select.selection_count();

    assert_eq!(count, 0);
}

#[test]
fn test_selection_count_with_selections() {
    let select = MultiSelect::new()
        .options(vec!["A", "B", "C", "D"])
        .selected_indices(vec![0, 1, 3]);

    let count = select.selection_count();

    assert_eq!(count, 3);
}

#[test]
fn test_is_selected_true() {
    let select = MultiSelect::new()
        .options(vec!["Apple", "Banana"])
        .selected_indices(vec![0]);

    let result = select.is_selected(0);

    assert!(result);
}

#[test]
fn test_is_selected_false() {
    let select = MultiSelect::new()
        .options(vec!["Apple", "Banana"])
        .selected_indices(vec![0]);

    let result = select.is_selected(1);

    assert!(!result);
}

#[test]
fn test_can_select_more_unlimited() {
    let select = MultiSelect::new()
        .options(vec!["A", "B", "C"])
        .selected_indices(vec![0, 1, 2]);

    let result = select.can_select_more();

    assert!(result);
}

#[test]
fn test_can_select_more_with_limit_available() {
    let select = MultiSelect::new()
        .options(vec!["A", "B", "C", "D"])
        .selected_indices(vec![0, 1])
        .max_selections(3);

    let result = select.can_select_more();

    assert!(result);
}

#[test]
fn test_can_select_more_at_limit() {
    let select = MultiSelect::new()
        .options(vec!["A", "B", "C", "D"])
        .selected_indices(vec![0, 1, 2])
        .max_selections(3);

    let result = select.can_select_more();

    assert!(!result);
}

#[test]
fn test_is_empty_false() {
    let select = MultiSelect::new().options(vec!["A", "B"]);

    let result = select.is_empty();

    assert!(!result);
}

// Dropdown state tests

#[test]
fn test_open_resets_filter() {
    let mut select = MultiSelect::new()
        .options(vec!["A", "B"])
        .selected_indices(vec![0]);
    select.set_query("zzz");
    select.tag_cursor_left();
    assert!(select.get_filtered().is_empty());
    assert_eq!(select.get_tag_cursor(), Some(0));

    select.open();

    assert!(select.is_open());
    assert_eq!(select.get_filtered(), &[0, 1]);
    assert_eq!(select.get_tag_cursor(), None);
}

#[test]
fn test_close_clears_query() {
    let mut select = MultiSelect::new().options(vec!["A", "B"]);
    select.open();
    select.set_query("test");
    assert!(select.get_filtered().is_empty());

    select.close();

    assert!(!select.is_open());
    assert!(select.get_query().is_empty());
    assert_eq!(select.get_filtered(), &[0, 1]);
}

#[test]
fn test_toggle_from_closed() {
    let mut select = create_test_select();

    select.toggle();

    assert!(select.is_open());
}

#[test]
fn test_toggle_from_open() {
    let mut select = create_test_select();
    select.open();

    select.toggle();

    assert!(!select.is_open());
}

// Selection manipulation tests

#[test]
fn test_select_option_out_of_bounds() {
    let mut select = MultiSelect::new().options(vec!["A", "B", "C"]);

    select.select_option(10);

    assert_eq!(select.selection_count(), 0);
}

#[test]
fn test_select_option_already_selected() {
    let mut select = MultiSelect::new()
        .options(vec!["A", "B", "C"])
        .selected_indices(vec![0]);

    select.select_option(0);

    assert_eq!(select.selection_count(), 1);
}

#[test]
fn test_deselect_option() {
    let mut select = MultiSelect::new()
        .options(vec!["A", "B", "C"])
        .selected_indices(vec![0, 1, 2]);

    select.deselect_option(1);

    assert_eq!(select.selection_count(), 2);
    assert!(!select.is_selected(1));
    assert!(select.is_selected(0));
    assert!(select.is_selected(2));
}

#[test]
fn test_deselect_option_not_selected() {
    let mut select = MultiSelect::new()
        .options(vec!["A", "B", "C"])
        .selected_indices(vec![0, 2]);

    select.deselect_option(1);

    assert_eq!(select.selection_count(), 2);
}

#[test]
fn test_toggle_option_from_selected() {
    let mut select = MultiSelect::new()
        .options(vec!["A", "B", "C"])
        .selected_indices(vec![0, 1]);

    select.toggle_option(1);

    assert!(!select.is_selected(1));
    assert!(select.is_selected(0));
}

#[test]
fn test_clear_selection() {
    let mut select = MultiSelect::new()
        .options(vec!["A", "B", "C"])
        .selected_indices(vec![0, 1, 2]);

    select.clear_selection();

    assert_eq!(select.selection_count(), 0);
}

#[test]
fn test_clear_selection_already_empty() {
    let mut select = create_test_select();

    select.clear_selection();

    assert_eq!(select.selection_count(), 0);
}

#[test]
fn test_select_all() {
    let mut select = MultiSelect::new().options(vec!["A", "B", "C"]);

    select.select_all();

    assert_eq!(select.selection_count(), 3);
    assert!(select.is_selected(0));
    assert!(select.is_selected(1));
    assert!(select.is_selected(2));
}

#[test]
fn test_select_all_with_disabled() {
    let mut select = MultiSelect::new().options_detailed(vec![
        MultiSelectOption::simple("A"),
        MultiSelectOption::simple("B").disabled(true),
        MultiSelectOption::simple("C"),
    ]);

    select.select_all();

    assert_eq!(select.selection_count(), 2);
    assert!(select.is_selected(0));
    assert!(!select.is_selected(1));
    assert!(select.is_selected(2));
}

#[test]
fn test_select_all_with_max_limit() {
    let mut select = MultiSelect::new()
        .options(vec!["A", "B", "C", "D", "E"])
        .max_selections(3);

    select.select_all();

    assert_eq!(select.selection_count(), 3);
}

#[test]
fn test_select_all_empty() {
    let mut select = MultiSelect::new();

    select.select_all();

    assert_eq!(select.selection_count(), 0);
}

#[test]
fn test_remove_last_tag() {
    let mut select = MultiSelect::new()
        .options(vec!["A", "B", "C"])
        .selected_indices(vec![0, 1, 2]);

    select.remove_last_tag();

    assert_eq!(select.selection_count(), 2);
    assert!(!select.is_selected(2));
    assert!(select.is_selected(0));
    assert!(select.is_selected(1));
}

#[test]
fn test_remove_last_tag_from_single() {
    let mut select = MultiSelect::new()
        .options(vec!["A", "B", "C"])
        .selected_indices(vec![0]);

    select.remove_last_tag();

    assert_eq!(select.selection_count(), 0);
}

#[test]
fn test_remove_last_tag_from_empty() {
    let mut select = create_test_select();

    select.remove_last_tag();

    assert_eq!(select.selection_count(), 0);
}

#[test]
fn test_remove_tag_at_cursor_middle() {
    let mut select = MultiSelect::new()
        .options(vec!["A", "B", "C", "D"])
        .selected_indices(vec![0, 1, 2]);
    tag_cursor_at(&mut select, 1);

    select.remove_tag_at_cursor();

    assert_eq!(select.selection_count(), 2);
    assert_eq!(select.get_selected_indices(), &[0, 2]);
    assert_eq!(select.get_tag_cursor(), Some(1));
}

#[test]
fn test_remove_tag_at_cursor_first() {
    let mut select = MultiSelect::new()
        .options(vec!["A", "B", "C"])
        .selected_indices(vec![0, 1, 2]);
    tag_cursor_at(&mut select, 0);

    select.remove_tag_at_cursor();

    assert_eq!(select.selection_count(), 2);
    assert_eq!(select.get_selected_indices(), &[1, 2]);
    assert_eq!(select.get_tag_cursor(), Some(0));
}

#[test]
fn test_remove_tag_at_cursor_last() {
    let mut select = MultiSelect::new()
        .options(vec!["A", "B", "C"])
        .selected_indices(vec![0, 1, 2]);
    tag_cursor_at(&mut select, 2);

    select.remove_tag_at_cursor();

    assert_eq!(select.selection_count(), 2);
    assert_eq!(select.get_selected_indices(), &[0, 1]);
    assert_eq!(select.get_tag_cursor(), Some(1));
}

#[test]
fn test_remove_tag_at_cursor_single_item() {
    let mut select = MultiSelect::new()
        .options(vec!["A", "B", "C"])
        .selected_indices(vec![1]);
    tag_cursor_at(&mut select, 0);

    select.remove_tag_at_cursor();

    assert_eq!(select.selection_count(), 0);
    assert_eq!(select.get_tag_cursor(), None);
}

#[test]
fn test_remove_tag_at_cursor_no_cursor() {
    let mut select = MultiSelect::new()
        .options(vec!["A", "B"])
        .selected_indices(vec![0, 1]);

    select.remove_tag_at_cursor();

    assert_eq!(select.selection_count(), 2);
}

// Found by tests/widget/catalog/sequences/mod.rs: the shrunk sequence was
// `<select all> Escape Left <clear selection>` - the tag cursor kept
// pointing at a tag that clear_selection() had removed.
#[test]
fn test_tag_cursor_follows_a_shrinking_selection() {
    use revue::event::Key;
    let mut s = MultiSelect::new().options(vec!["a", "b", "c", "d"]);
    s.select_all();
    s.handle_key(&Key::Left);
    assert_eq!(s.get_tag_cursor(), Some(3));

    s.remove_last_tag();
    assert_eq!(s.get_tag_cursor(), Some(2));
    s.deselect_option(2);
    assert_eq!(s.get_tag_cursor(), Some(1));
    s.clear_selection();
    assert_eq!(s.get_tag_cursor(), None);
}

/// `select_all` that shrinks the selection keeps the tag cursor on a tag, so
/// Right does not panic on an empty selection (#1094)
#[test]
fn multi_select_right_after_select_all_does_not_panic() {
    use revue::event::Key;
    let mut s = MultiSelect::new()
        .options(vec!["A", "B"])
        .selected_indices(vec![0])
        .max_selections(0);
    s.handle_key(&Key::Left);
    s.handle_key(&Key::Char('a'));
    assert_eq!(s.get_tag_cursor(), None);
    s.handle_key(&Key::Right);
    assert!(s.get_selected_indices().is_empty());
}

// ── #1094: the builders keep the selection unique and bounded ───────────

#[test]
fn multi_select_builders_keep_the_selection_unique_and_bounded() {
    let s = MultiSelect::new()
        .options(vec!["A", "B"])
        .selected_indices(vec![0, 0]);
    assert_eq!(s.get_selected_indices(), &[0]);
    let s = MultiSelect::new()
        .options(vec!["A", "B"])
        .selected_values(vec!["A", "A"]);
    assert_eq!(s.get_selected_indices(), &[0]);
    let s = MultiSelect::new()
        .options(vec!["A", "B", "C"])
        .max_selections(1)
        .selected_indices(vec![0, 1, 2]);
    assert_eq!(s.get_selected_indices(), &[0]);
    let s = MultiSelect::new()
        .selected_indices(vec![0, 1, 2])
        .options(vec!["A", "B", "C"])
        .max_selections(2);
    assert_eq!(s.get_selected_indices(), &[0, 1]);
}

#[test]
fn multi_select_select_all_keeps_the_tag_cursor_on_a_tag() {
    use revue::event::Key;
    let mut s = MultiSelect::new()
        .options_detailed(vec![MultiSelectOption::new("A", "a").disabled(true)])
        .selected_indices(vec![0]);
    s.handle_key(&Key::Left);
    s.handle_key(&Key::Char('a'));
    assert_eq!(s.get_tag_cursor(), None);
}
