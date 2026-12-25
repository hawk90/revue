use revue::layout::Rect;
use revue::render::Buffer;
use revue::widget::traits::RenderContext;
use revue::widget::{SortableList, View};

#[test]
fn test_sortable_list_new_with_strings() {
    let list = SortableList::new(vec![
        String::from("One"),
        String::from("Two"),
        String::from("Three"),
    ]);

    assert_eq!(list.items().len(), 3);
    assert_eq!(list.items()[0].label, "One");
    assert_eq!(list.items()[1].label, "Two");
    assert_eq!(list.items()[2].label, "Three");
}

#[test]
fn test_sortable_list_new_empty() {
    let list = SortableList::new(Vec::<String>::new());

    assert_eq!(list.items().len(), 0);
    assert!(list.items().is_empty());
}

#[test]
fn test_sortable_list_new_with_iter() {
    let list = SortableList::new((0..5).map(|i| format!("Item {}", i)));

    assert_eq!(list.items().len(), 5);
    assert_eq!(list.items()[0].label, "Item 0");
    assert_eq!(list.items()[4].label, "Item 4");
}

#[test]
fn test_sortable_list_item_indices() {
    let list = SortableList::new(vec!["First", "Second", "Third"]);

    assert_eq!(list.items()[0].original_index, 0);
    assert_eq!(list.items()[1].original_index, 1);
    assert_eq!(list.items()[2].original_index, 2);
}

#[test]
fn test_sortable_list_default_state() {
    let list = SortableList::new(vec!["A", "B"]);

    assert_eq!(list.selected(), None);
    assert_eq!(list.scroll, 0);
    assert_eq!(list.dragging, None);
    assert_eq!(list.drop_target, None);
    assert!(list.on_reorder.is_none());
    assert_eq!(list.item_height, 1);
    assert!(list.show_handles);
}

#[test]
fn test_sortable_list_default_colors() {
    let list = SortableList::new(vec!["X"]);

    // Since #661 the item color is only stored when the builder names one;
    // otherwise it defers to the stylesheet and falls back to
    // rgb(200, 200, 200) when rendered.
    assert_eq!(list.item_color, None);
    let mut buffer = Buffer::new(5, 1);
    let mut ctx = RenderContext::new(&mut buffer, Rect::new(0, 0, 5, 1));
    list.render(&mut ctx);
    assert_eq!(buffer.get(4, 0).unwrap().symbol, 'X');
    assert_eq!(
        buffer.get(4, 0).unwrap().fg,
        Some(revue::style::Color::rgb(200, 200, 200))
    );
    assert_eq!(list.selected_color, revue::style::Color::rgb(100, 150, 255));
    assert_eq!(list.drag_color, revue::style::Color::rgb(255, 200, 100));
}

#[test]
fn test_sortable_list_item_defaults() {
    let list = SortableList::new(vec!["Test"]);

    assert!(!list.items()[0].selected);
    assert!(!list.items()[0].dragging);
}

#[test]
fn test_sortable_list_unique_id() {
    let list1 = SortableList::new(vec!["A"]);
    let list2 = SortableList::new(vec!["B"]);

    assert_ne!(list1._id, list2._id);
}

#[test]
fn test_sortable_list_fields_are_public() {
    let mut list = SortableList::new(vec!["A", "B"]);

    list.selected = Some(0);
    list.scroll = 5;
    list.dragging = Some(1);
    list.drop_target = Some(0);

    assert_eq!(list.selected(), Some(0));
    assert_eq!(list.scroll, 5);
    assert_eq!(list.dragging, Some(1));
    assert_eq!(list.drop_target, Some(0));
}

#[test]
fn test_sortable_list_with_unicode() {
    let list = SortableList::new(vec!["🎉 Item", "🚀 Another", "✨ Third"]);

    assert_eq!(list.items().len(), 3);
    assert_eq!(list.items()[0].label, "🎉 Item");
    assert_eq!(list.items()[1].label, "🚀 Another");
    assert_eq!(list.items()[2].label, "✨ Third");
}

#[test]
fn test_sortable_list_with_empty_strings() {
    let list = SortableList::new(vec!["", "", ""]);

    assert_eq!(list.items().len(), 3);
    assert_eq!(list.items()[0].label, "");
    assert_eq!(list.items()[1].label, "");
    assert_eq!(list.items()[2].label, "");
}

#[test]
fn test_sortable_list_single_item() {
    let list = SortableList::new(vec!["Only Item"]);

    assert_eq!(list.items().len(), 1);
    assert_eq!(list.items()[0].label, "Only Item");
    assert_eq!(list.items()[0].original_index, 0);
}

// Found by tests/widget/catalog/sequences/mod.rs (a deeper run): the shrunk sequence was
// `Down(Left)@(+0,start) Drag(Left)@(start,mid) <remove 0>
// Up(Left)@(start,start)` - an item removed during a drag left the drag's
// indices pointing into the old list, and dropping inserted out of range.
#[test]
fn test_remove_during_a_drag_cancels_it() {
    use revue::event::{MouseButton, MouseEvent, MouseEventKind};
    use revue::widget::traits::Interactive;

    let area = Rect::new(2, 1, 40, 10);
    let mut list = SortableList::new(["a", "b", "c", "d"]);
    let at = |x, y, kind| MouseEvent::new(x, y, kind);
    list.handle_mouse(&at(2, 1, MouseEventKind::Down(MouseButton::Left)), area);
    assert!(list.is_dragging());
    list.handle_mouse(&at(2, 6, MouseEventKind::Drag(MouseButton::Left)), area);
    list.remove(0);
    assert!(!list.is_dragging());
    list.handle_mouse(&at(2, 1, MouseEventKind::Up(MouseButton::Left)), area);
    let labels: Vec<&str> = list.items().iter().map(|i| i.label.as_str()).collect();
    assert_eq!(labels, ["b", "c", "d"]);

    // A drag whose indices went stale through items_mut() is dropped
    let mut list = SortableList::new(["a", "b", "c", "d"]);
    list.set_selected(Some(3));
    list.start_drag();
    list.update_drop_target(5, 0);
    list.items_mut().truncate(2);
    list.end_drag();
    assert_eq!(list.items().len(), 2);
    assert!(!list.is_dragging());
}
