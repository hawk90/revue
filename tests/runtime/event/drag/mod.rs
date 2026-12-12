//! Drag event tests

use revue::event::{
    cancel_drag, drag_context, end_drag, is_dragging, start_drag, update_drag_position,
    DragContext, DragData, DragState, DropTarget,
};
use revue::layout::Rect;
use serial_test::serial;

#[test]
fn test_drag_data_text() {
    let data = DragData::text("Hello");
    assert_eq!(data.type_id, "text");
    assert_eq!(data.as_text(), Some("Hello"));
    assert_eq!(data.display_label(), "Hello");
}

#[test]
fn test_drag_data_list_item() {
    let data = DragData::list_item(5, "Item 5");
    assert_eq!(data.type_id, "list_item");
    assert_eq!(data.as_list_index(), Some(5));
    assert_eq!(data.display_label(), "Item 5");
}

/// Data with no label shows one `…` cell, not three periods (#1611)
#[test]
fn test_drag_data_without_label_shows_one_ellipsis() {
    let data = DragData::new("custom", 7u32);
    assert_eq!(data.display_label(), "…");
}

#[test]
fn test_drag_data_custom() {
    #[derive(Debug)]
    struct MyData {
        value: i32,
    }

    let data = DragData::new("my_data", MyData { value: 42 });
    assert_eq!(data.type_id, "my_data");
    assert_eq!(data.get::<MyData>().map(|d| d.value), Some(42));
}

#[test]
fn test_drag_state() {
    assert!(!DragState::Idle.is_active());
    assert!(DragState::Dragging.is_active());
    assert!(DragState::OverTarget.is_active());
    assert!(!DragState::Dropped.is_active());

    assert!(!DragState::Dragging.is_over_target());
    assert!(DragState::OverTarget.is_over_target());
}

#[test]
fn test_drag_context_basic() {
    let mut ctx = DragContext::new();
    assert!(!ctx.is_dragging());

    ctx.start_drag(DragData::text("Test"), 10, 10);
    assert_eq!(ctx.state(), DragState::Pending);

    // Move beyond threshold
    ctx.update_position(20, 10);
    assert_eq!(ctx.state(), DragState::Dragging);
    assert!(ctx.is_dragging());
}

#[test]
fn test_drag_context_threshold() {
    let mut ctx = DragContext::new().threshold(5);

    ctx.start_drag(DragData::text("Test"), 10, 10);

    // Move less than threshold - still pending
    ctx.update_position(12, 10);
    assert_eq!(ctx.state(), DragState::Pending);

    // Move beyond threshold
    ctx.update_position(16, 10);
    assert_eq!(ctx.state(), DragState::Dragging);
}

#[test]
fn test_drop_target() {
    let target = DropTarget::new(1, Rect::new(10, 10, 20, 10)).accepts(&["text", "file"]);

    assert!(target.contains(15, 15));
    assert!(!target.contains(5, 5));

    let text_data = DragData::text("Hello");
    assert!(target.can_accept(&text_data));

    let other_data = DragData::new("other", 42);
    assert!(!target.can_accept(&other_data));
}

#[test]
fn test_drop_target_accepts_all() {
    let target = DropTarget::new(1, Rect::new(0, 0, 10, 10)).accepts_all();

    let text_data = DragData::text("Hello");
    let other_data = DragData::new("whatever", 42);

    assert!(target.can_accept(&text_data));
    assert!(target.can_accept(&other_data));
}

#[test]
fn test_drag_context_with_targets() {
    let mut ctx = DragContext::new().threshold(0);

    // Register a target
    ctx.register_target(DropTarget::new(1, Rect::new(50, 50, 20, 10)).accepts(&["text"]));

    // Start drag
    ctx.start_drag(DragData::text("Test"), 10, 10);
    ctx.update_position(11, 10); // Trigger dragging state

    // Move to target
    ctx.update_position(55, 55);
    assert_eq!(ctx.state(), DragState::OverTarget);
    assert_eq!(ctx.hovered_target(), Some(1));

    // Move away
    ctx.update_position(10, 10);
    assert_eq!(ctx.state(), DragState::Dragging);
    assert_eq!(ctx.hovered_target(), None);
}

#[test]
fn test_drag_context_end_drag() {
    let mut ctx = DragContext::new().threshold(0);

    ctx.register_target(DropTarget::new(1, Rect::new(50, 50, 20, 10)).accepts_all());

    ctx.start_drag(DragData::text("Hello"), 10, 10);
    ctx.update_position(55, 55); // Over target

    let result = ctx.end_drag();
    assert!(result.is_some());

    let (data, target) = result.unwrap();
    assert_eq!(data.as_text(), Some("Hello"));
    assert_eq!(target, Some(1));

    assert_eq!(ctx.state(), DragState::Dropped);
}

#[test]
fn test_drag_context_cancel() {
    let mut ctx = DragContext::new().threshold(0);

    ctx.start_drag(DragData::text("Test"), 10, 10);
    ctx.update_position(20, 20);
    assert!(ctx.is_dragging());

    ctx.cancel();
    assert_eq!(ctx.state(), DragState::Cancelled);
    assert!(!ctx.is_dragging());
    assert!(ctx.data().is_none());
}

#[test]
fn test_drag_offset() {
    let mut ctx = DragContext::new();

    ctx.start_drag(DragData::text("Test"), 10, 20);
    ctx.update_position(25, 15);

    assert_eq!(ctx.offset(), (15, -5));
}

#[test]
fn the_preview_shows_only_while_dragging_and_only_when_on() {
    let mut on = DragContext::new().threshold(0).preview(true);
    on.start_drag(DragData::text("x"), 0, 0);
    on.update_position(1, 0);
    assert!(on.should_show_preview());

    let mut off = DragContext::new().threshold(0).preview(false);
    off.start_drag(DragData::text("x"), 0, 0);
    off.update_position(1, 0);
    assert!(!off.should_show_preview());
}

#[test]
fn the_threshold_counts_the_distance_moved_not_the_position() {
    // From x 1 to x 3 is 2 cells, short of a threshold of 3.
    let mut ctx = DragContext::new().threshold(3);
    ctx.start_drag(DragData::text("x"), 1, 1);
    ctx.update_position(3, 1);
    assert_eq!(ctx.state(), DragState::Pending);
    ctx.update_position(1, 3);
    assert_eq!(ctx.state(), DragState::Pending);
    ctx.update_position(4, 1);
    assert_eq!(ctx.state(), DragState::Dragging);
}

/// A drag already past its threshold, with targets 1 at (0..10, 0..10) and
/// 2 at (20..30, 0..10), hovering target 1.
fn dragging_over_target_one() -> DragContext {
    let mut ctx = DragContext::new().threshold(0);
    ctx.register_target(DropTarget::new(1, Rect::new(0, 0, 10, 10)).accepts_all());
    ctx.register_target(DropTarget::new(2, Rect::new(20, 0, 10, 10)).accepts_all());
    ctx.start_drag(DragData::text("x"), 5, 5);
    ctx.update_position(6, 5);
    ctx
}

#[test]
fn a_drag_over_a_target_says_which() {
    let ctx = dragging_over_target_one();
    assert!(ctx.is_over_target());
    assert!(ctx.is_target_hovered(1));
    assert!(!ctx.is_target_hovered(2));
}

#[test]
fn registering_a_target_again_moves_that_target_only() {
    let mut ctx = dragging_over_target_one();
    ctx.register_target(DropTarget::new(1, Rect::new(40, 0, 10, 10)).accepts_all());

    ctx.update_position(45, 5);
    assert_eq!(ctx.hovered_target(), Some(1));
    ctx.update_position(25, 5);
    assert_eq!(ctx.hovered_target(), Some(2), "target 2 did not move");
    ctx.update_position(5, 5);
    assert_eq!(ctx.hovered_target(), None, "target 1 left (0, 0)");
}

#[test]
fn unregistering_another_target_keeps_the_hover() {
    let mut ctx = dragging_over_target_one();
    ctx.unregister_target(2);

    assert!(ctx.get_target(2).is_none());
    assert!(ctx.get_target(1).is_some());
    assert_eq!(ctx.hovered_target(), Some(1));
    assert_eq!(ctx.state(), DragState::OverTarget);
}

#[test]
fn unregistering_the_hovered_target_drops_the_hover() {
    let mut ctx = dragging_over_target_one();
    ctx.unregister_target(1);

    assert!(ctx.get_target(1).is_none());
    assert!(ctx.get_target(2).is_some());
    assert_eq!(ctx.hovered_target(), None);
    assert_eq!(ctx.state(), DragState::Dragging);
}

#[test]
#[serial]
fn the_global_drag_runs_start_to_end() {
    assert!(cancel_drag());
    assert!(!is_dragging());

    assert!(start_drag(DragData::text("moved"), 0, 0));
    assert!(is_dragging());
    assert!(update_drag_position(10, 0));
    assert!(is_dragging());
    assert_eq!(drag_context().read().unwrap().position(), (10, 0));

    let (data, target) = end_drag().expect("a drag was running");
    assert_eq!(data.as_text(), Some("moved"));
    assert_eq!(target, None);
    assert!(!is_dragging());
    assert!(end_drag().is_none(), "nothing left to end");
}

#[test]
#[serial]
fn the_global_drag_can_be_cancelled() {
    assert!(start_drag(DragData::text("x"), 0, 0));
    assert!(cancel_drag());
    assert!(!is_dragging());
    assert!(end_drag().is_none());
}

#[test]
fn files_and_tree_nodes_read_as_text_and_list_items_do_not() {
    assert_eq!(DragData::file("/tmp/a.txt").as_text(), Some("/tmp/a.txt"));
    assert_eq!(
        DragData::tree_node("node-7", "Seven").as_text(),
        Some("node-7")
    );
    assert_eq!(DragData::list_item(3, "Three").as_text(), None);
}
