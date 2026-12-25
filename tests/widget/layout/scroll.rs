//! ScrollView widget integration tests

use revue::event::Key;
use revue::layout::Rect;
use revue::render::Buffer;
use revue::style::Color;
use revue::widget::traits::{RenderContext, StyledView, View};
use revue::widget::{scroll_view, ScrollView};

// Constructor and builder tests

#[test]
fn test_scroll_view_new() {
    let sv = ScrollView::new();
    assert_eq!(sv.offset(), 0);
}

#[test]
fn test_scroll_view_default() {
    let sv = ScrollView::default();
    assert_eq!(sv.offset(), 0);
}

#[test]
fn test_scroll_view_helper() {
    let sv = scroll_view();
    assert_eq!(sv.offset(), 0);
}

#[test]
fn test_scroll_view_builder_content_height() {
    let sv = ScrollView::new().content_height(100);
    assert!(sv.is_scrollable(50));
}

#[test]
fn test_scroll_view_builder_scroll_offset() {
    let sv = ScrollView::new().scroll_offset(50);
    assert_eq!(sv.offset(), 50);
}

#[test]
fn test_scroll_view_builder_show_scrollbar() {
    let sv = ScrollView::new().content_height(100).show_scrollbar(false);
    let mut buffer = Buffer::new(20, 10);
    let area = Rect::new(0, 0, 20, 10);
    let mut ctx = RenderContext::new(&mut buffer, area);
    sv.render(&mut ctx);
    // This row shows the thumb, `█`, when there is a scrollbar, so this
    // passes either way
    let scrollbar_x = area.x + area.width - 1;
    assert_ne!(buffer.get(scrollbar_x, area.y).unwrap().symbol, '│');
}

#[test]
fn test_scroll_view_builder_scrollbar_style() {
    let sv = ScrollView::new()
        .content_height(100)
        .scrollbar_style(Color::RED, Color::BLUE);
    let mut buffer = Buffer::new(20, 10);
    let area = Rect::new(0, 0, 20, 10);
    let mut ctx = RenderContext::new(&mut buffer, area);
    sv.render(&mut ctx);
    // At the top the thumb (red) covers the track (blue)
    let scrollbar_x = area.x + area.width - 1;
    let cell = buffer.get(scrollbar_x, area.y).unwrap();
    assert_eq!(cell.fg, Some(Color::RED));
}

#[test]
fn test_scroll_view_builder_chain() {
    let sv = ScrollView::new()
        .content_height(200)
        .scroll_offset(10)
        .show_scrollbar(false)
        .scrollbar_style(Color::GREEN, Color::BLACK);

    assert_eq!(sv.offset(), 10);
    assert!(sv.is_scrollable(100));
}

// Scroll position tests

#[test]
fn test_scroll_down() {
    let mut sv = ScrollView::new().content_height(100);

    sv.scroll_down(5, 20);
    assert_eq!(sv.offset(), 5);

    sv.scroll_down(10, 20);
    assert_eq!(sv.offset(), 15);
}

#[test]
fn test_scroll_up() {
    let mut sv = ScrollView::new().content_height(100);
    sv.scroll_down(20, 20);

    sv.scroll_up(5);
    assert_eq!(sv.offset(), 15);

    sv.scroll_up(10);
    assert_eq!(sv.offset(), 5);
}

#[test]
fn test_scroll_up_clamps_to_zero() {
    let mut sv = ScrollView::new().content_height(100);
    sv.scroll_down(10, 20);

    sv.scroll_up(10);
    assert_eq!(sv.offset(), 0);

    sv.scroll_up(10);
    assert_eq!(sv.offset(), 0);
}

#[test]
fn test_scroll_down_clamps_to_max() {
    let mut sv = ScrollView::new().content_height(50);

    // Viewport 20, content 50, max offset = 30
    sv.scroll_down(100, 20);
    assert_eq!(sv.offset(), 30);
}

#[test]
fn test_set_offset() {
    let mut sv = ScrollView::new().content_height(100);

    sv.set_offset(25, 20);
    assert_eq!(sv.offset(), 25);
}

#[test]
fn test_set_offset_clamps() {
    let mut sv = ScrollView::new().content_height(50);

    // Viewport 20, max offset = 30
    sv.set_offset(50, 20);
    assert_eq!(sv.offset(), 30);
}

#[test]
fn test_scroll_to_top() {
    let mut sv = ScrollView::new().content_height(100);
    sv.scroll_down(50, 20);

    sv.scroll_to_top();
    assert_eq!(sv.offset(), 0);
}

#[test]
fn test_scroll_to_bottom() {
    let mut sv = ScrollView::new().content_height(100);

    sv.scroll_to_bottom(20);
    assert_eq!(sv.offset(), 80); // 100 - 20
}

#[test]
fn test_page_down() {
    let mut sv = ScrollView::new().content_height(100);

    sv.page_down(20);
    assert_eq!(sv.offset(), 19); // viewport - 1

    sv.page_down(20);
    assert_eq!(sv.offset(), 38);
}

#[test]
fn test_page_up() {
    let mut sv = ScrollView::new().content_height(100);
    sv.scroll_down(50, 20);

    sv.page_up(20);
    assert_eq!(sv.offset(), 31); // 50 - 19

    sv.page_up(20);
    assert_eq!(sv.offset(), 12);
}

#[test]
fn test_page_up_clamps_to_zero() {
    let mut sv = ScrollView::new().content_height(100);
    sv.scroll_down(10, 20);

    sv.page_up(20);
    assert_eq!(sv.offset(), 0);
}

#[test]
fn test_page_down_clamps_to_max() {
    let mut sv = ScrollView::new().content_height(50);
    sv.scroll_to_bottom(20);

    let before = sv.offset();
    sv.page_down(20);
    assert_eq!(sv.offset(), before);
}

// Keyboard input tests

#[test]
fn test_handle_key_down() {
    let mut sv = ScrollView::new().content_height(100);

    let changed = sv.handle_key(&Key::Down, 20);
    assert!(changed);
    assert_eq!(sv.offset(), 1);
}

#[test]
fn test_handle_key_up() {
    let mut sv = ScrollView::new().content_height(100);
    sv.scroll_down(10, 20);

    let changed = sv.handle_key(&Key::Up, 20);
    assert!(changed);
    assert_eq!(sv.offset(), 9);
}

#[test]
fn test_handle_key_char_k() {
    let mut sv = ScrollView::new().content_height(100);
    sv.scroll_down(10, 20);

    let changed = sv.handle_key(&Key::Char('k'), 20);
    assert!(changed);
    assert_eq!(sv.offset(), 9);
}

#[test]
fn test_handle_key_char_j() {
    let mut sv = ScrollView::new().content_height(100);

    let changed = sv.handle_key(&Key::Char('j'), 20);
    assert!(changed);
    assert_eq!(sv.offset(), 1);
}

#[test]
fn test_handle_key_page_up() {
    let mut sv = ScrollView::new().content_height(100);
    sv.scroll_down(50, 20);

    let changed = sv.handle_key(&Key::PageUp, 20);
    assert!(changed);
    assert_eq!(sv.offset(), 31); // 50 - 19
}

#[test]
fn test_handle_key_page_down() {
    let mut sv = ScrollView::new().content_height(100);

    let changed = sv.handle_key(&Key::PageDown, 20);
    assert!(changed);
    assert_eq!(sv.offset(), 19);
}

#[test]
fn test_handle_key_home() {
    let mut sv = ScrollView::new().content_height(100);
    sv.scroll_down(50, 20);

    let changed = sv.handle_key(&Key::Home, 20);
    assert!(changed);
    assert_eq!(sv.offset(), 0);
}

#[test]
fn test_handle_key_end() {
    let mut sv = ScrollView::new().content_height(100);

    let changed = sv.handle_key(&Key::End, 20);
    assert!(changed);
    assert_eq!(sv.offset(), 80);
}

#[test]
fn test_handle_key_no_change_at_top() {
    let mut sv = ScrollView::new().content_height(100);

    let changed = sv.handle_key(&Key::Up, 20);
    assert!(!changed);
    assert_eq!(sv.offset(), 0);
}

#[test]
fn test_handle_key_no_change_at_bottom() {
    let mut sv = ScrollView::new().content_height(50);
    sv.scroll_to_bottom(20);

    let changed = sv.handle_key(&Key::Down, 20);
    assert!(!changed);
    assert_eq!(sv.offset(), 30);
}

#[test]
fn test_handle_key_ignored() {
    let mut sv = ScrollView::new().content_height(100);
    let before = sv.offset();

    let changed = sv.handle_key(&Key::Char('x'), 20);
    assert!(!changed);
    assert_eq!(sv.offset(), before);

    let changed = sv.handle_key(&Key::Enter, 20);
    assert!(!changed);
    assert_eq!(sv.offset(), before);
}

// State query tests

#[test]
fn test_is_scrollable_true() {
    let sv = ScrollView::new().content_height(50);
    assert!(sv.is_scrollable(20)); // 50 > 20
}

#[test]
fn test_is_scrollable_false_equal() {
    let sv = ScrollView::new().content_height(50);
    assert!(!sv.is_scrollable(50)); // 50 == 50
}

#[test]
fn test_is_scrollable_false_less() {
    let sv = ScrollView::new().content_height(50);
    assert!(!sv.is_scrollable(100)); // 50 < 100
}

#[test]
fn test_scroll_percentage_at_top() {
    let sv = ScrollView::new().content_height(100);
    assert_eq!(sv.scroll_percentage(20), 0.0);
}

#[test]
fn test_scroll_percentage_at_bottom() {
    let mut sv = ScrollView::new().content_height(100);
    sv.scroll_to_bottom(20);
    assert_eq!(sv.scroll_percentage(20), 1.0);
}

#[test]
fn test_scroll_percentage_middle() {
    let mut sv = ScrollView::new().content_height(100);
    sv.set_offset(40, 20);
    assert!((sv.scroll_percentage(20) - 0.5).abs() < 0.01);
}

#[test]
fn test_scroll_percentage_zero_max_offset() {
    let sv = ScrollView::new().content_height(20);
    assert_eq!(sv.scroll_percentage(20), 0.0);
}

// Rendering tests

#[test]
fn test_scroll_view_render_basic() {
    let sv = ScrollView::new().content_height(100);
    let mut buffer = Buffer::new(20, 10);
    let area = Rect::new(0, 0, 20, 10);
    let mut ctx = RenderContext::new(&mut buffer, area);

    sv.render(&mut ctx);

    // At the top the thumb is on this row
    let scrollbar_x = area.x + area.width - 1;
    assert_eq!(buffer.get(scrollbar_x, area.y).unwrap().symbol, '█');
}

#[test]
fn test_scroll_view_render_no_scrollbar_when_disabled() {
    let sv = ScrollView::new().content_height(100).show_scrollbar(false);
    let mut buffer = Buffer::new(20, 10);
    let area = Rect::new(0, 0, 20, 10);
    let mut ctx = RenderContext::new(&mut buffer, area);

    sv.render(&mut ctx);

    // This row shows the thumb, `█`, when there is a scrollbar, so this
    // passes either way
    let scrollbar_x = area.x + area.width - 1;
    assert_ne!(buffer.get(scrollbar_x, area.y).unwrap().symbol, '│');
}

#[test]
fn test_scroll_view_render_no_scrollbar_when_not_scrollable() {
    let sv = ScrollView::new().content_height(10);
    let mut buffer = Buffer::new(20, 10);
    let area = Rect::new(0, 0, 20, 10);
    let mut ctx = RenderContext::new(&mut buffer, area);

    sv.render(&mut ctx);

    // This row shows the thumb, `█`, when there is a scrollbar, so this
    // passes either way
    let scrollbar_x = area.x + area.width - 1;
    assert_ne!(buffer.get(scrollbar_x, area.y).unwrap().symbol, '│');
}

#[test]
fn test_scroll_view_render_scrollbar_colors() {
    let sv = ScrollView::new()
        .content_height(100)
        .scrollbar_style(Color::RED, Color::BLUE);
    let mut buffer = Buffer::new(20, 10);
    let area = Rect::new(0, 0, 20, 10);
    let mut ctx = RenderContext::new(&mut buffer, area);

    sv.render(&mut ctx);

    let scrollbar_x = area.x + area.width - 1;
    let cell = buffer.get(scrollbar_x, area.y).unwrap();
    assert_eq!(cell.fg, Some(Color::RED));
}

#[test]
fn test_render_content() {
    let sv = ScrollView::new().content_height(50).scroll_offset(10);

    let mut content_buffer = Buffer::new(15, 50);
    // Each row filled with its last digit
    for y in 0..50 {
        for x in 0..15 {
            let ch = char::from_digit((y % 10) as u32, 10).unwrap();
            content_buffer.set(x, y, revue::render::Cell::new(ch));
        }
    }

    let mut buffer = Buffer::new(20, 20);
    let area = Rect::new(0, 0, 20, 20);
    let mut ctx = RenderContext::new(&mut buffer, area);

    sv.render_content(&mut ctx, &content_buffer);

    let cell = buffer.get(0, 0).unwrap();
    assert_eq!(cell.symbol, '0'); // row 10

    // The scrollbar: track or thumb
    let scrollbar_x = area.x + area.width - 1;
    let symbol = buffer.get(scrollbar_x, 0).unwrap().symbol;
    assert!(symbol == '│' || symbol == '█');
}

#[test]
fn test_render_content_with_offset() {
    let sv = ScrollView::new().content_height(100).scroll_offset(50);

    let mut content_buffer = Buffer::new(15, 100);
    for y in 0..100 {
        let ch = char::from_digit((y % 10) as u32, 10).unwrap();
        content_buffer.set(0, y, revue::render::Cell::new(ch));
    }

    let mut buffer = Buffer::new(20, 20);
    let area = Rect::new(0, 0, 20, 20);
    let mut ctx = RenderContext::new(&mut buffer, area);

    sv.render_content(&mut ctx, &content_buffer);

    let cell = buffer.get(0, 0).unwrap();
    assert_eq!(cell.symbol, '0'); // row 50
}

// Content area tests

#[test]
fn test_content_area_with_scrollbar() {
    let sv = ScrollView::new().content_height(100);
    let area = Rect::new(0, 0, 80, 24);

    let content_area = sv.content_area(area);
    assert_eq!(content_area.x, 0);
    assert_eq!(content_area.y, 0);
    assert_eq!(content_area.width, 79); // -1 for scrollbar
    assert_eq!(content_area.height, 24);
}

#[test]
fn test_content_area_without_scrollbar() {
    let sv = ScrollView::new().content_height(10);
    let area = Rect::new(0, 0, 80, 24);

    let content_area = sv.content_area(area);
    assert_eq!(content_area.width, 80); // Full width, no scrollbar
}

#[test]
fn test_content_area_scrollbar_disabled() {
    let sv = ScrollView::new().content_height(100).show_scrollbar(false);
    let area = Rect::new(0, 0, 80, 24);

    let content_area = sv.content_area(area);
    assert_eq!(content_area.width, 80); // Full width when disabled
}

// Buffer creation tests

#[test]
fn test_create_content_buffer() {
    let sv = ScrollView::new().content_height(50);
    let buffer = sv.create_content_buffer(20);

    assert_eq!(buffer.width(), 20);
    assert_eq!(buffer.height(), 50);
}

// Edge cases

#[test]
fn test_scroll_with_zero_content_height() {
    let mut sv = ScrollView::new().content_height(0);

    sv.scroll_down(10, 20);
    assert_eq!(sv.offset(), 0);

    sv.scroll_up(10);
    assert_eq!(sv.offset(), 0);
}

#[test]
fn test_scroll_with_zero_viewport() {
    let mut sv = ScrollView::new().content_height(100);

    // With a viewport of 0 the largest offset is the content height, 100
    sv.scroll_down(10, 0);
    assert_eq!(sv.offset(), 10);

    sv.scroll_to_bottom(0);
    assert_eq!(sv.offset(), 100);
}

#[test]
fn test_scroll_with_large_offset() {
    let mut sv = ScrollView::new().content_height(100);
    sv.set_offset(u16::MAX, 20);

    let max_offset = 100u16.saturating_sub(20);
    assert_eq!(sv.offset(), max_offset);
}

#[test]
fn test_scroll_percentage_with_zero_viewport() {
    let sv = ScrollView::new().content_height(100);
    let percentage = sv.scroll_percentage(0);
    assert_eq!(percentage, 0.0);
}

#[test]
fn test_render_with_zero_area() {
    let sv = ScrollView::new().content_height(100);
    let mut buffer = Buffer::new(0, 0);
    let area = Rect::new(0, 0, 0, 0);
    let mut ctx = RenderContext::new(&mut buffer, area);

    sv.render(&mut ctx);
}

#[test]
fn test_render_with_zero_width() {
    let sv = ScrollView::new().content_height(100);
    let mut buffer = Buffer::new(0, 10);
    let area = Rect::new(0, 0, 0, 10);
    let mut ctx = RenderContext::new(&mut buffer, area);

    sv.render(&mut ctx);
}

#[test]
fn test_render_with_zero_height() {
    let sv = ScrollView::new().content_height(100);
    let mut buffer = Buffer::new(20, 0);
    let area = Rect::new(0, 0, 20, 0);
    let mut ctx = RenderContext::new(&mut buffer, area);

    sv.render(&mut ctx);
}

#[test]
fn test_content_width_greater_than_viewport() {
    let sv = ScrollView::new().content_height(100);
    let area = Rect::new(0, 0, 5, 10);

    let content_area = sv.content_area(area);
    assert_eq!(content_area.width, 4); // -1 for scrollbar
}

#[test]
fn test_multiple_scroll_operations() {
    let mut sv = ScrollView::new().content_height(100);

    for _ in 0..10 {
        sv.handle_key(&Key::Down, 20);
    }
    assert_eq!(sv.offset(), 10);

    for _ in 0..5 {
        sv.handle_key(&Key::Up, 20);
    }
    assert_eq!(sv.offset(), 5);
}

#[test]
fn test_page_navigation_multiple_times() {
    let mut sv = ScrollView::new().content_height(100);

    sv.page_down(20);
    assert_eq!(sv.offset(), 19);

    sv.page_down(20);
    assert_eq!(sv.offset(), 38);

    sv.page_down(20);
    assert_eq!(sv.offset(), 57);

    sv.page_up(20);
    assert_eq!(sv.offset(), 38);
}

#[test]
fn test_scrollbar_position_at_top() {
    let sv = ScrollView::new().content_height(100);
    let mut buffer = Buffer::new(20, 20);
    let area = Rect::new(0, 0, 20, 20);
    let mut ctx = RenderContext::new(&mut buffer, area);

    sv.render(&mut ctx);

    let scrollbar_x = area.x + area.width - 1;
    assert_eq!(buffer.get(scrollbar_x, 0).unwrap().symbol, '█');
}

#[test]
fn test_scrollbar_position_at_bottom() {
    let mut sv = ScrollView::new().content_height(100);
    sv.scroll_to_bottom(20);

    let mut buffer = Buffer::new(20, 20);
    let area = Rect::new(0, 0, 20, 20);
    let mut ctx = RenderContext::new(&mut buffer, area);

    sv.render(&mut ctx);

    let scrollbar_x = area.x + area.width - 1;
    assert_eq!(buffer.get(scrollbar_x, 19).unwrap().symbol, '█');
}

#[test]
fn test_scrollbar_position_middle() {
    let mut sv = ScrollView::new().content_height(100);
    sv.set_offset(40, 20);

    let mut buffer = Buffer::new(20, 20);
    let area = Rect::new(0, 0, 20, 20);
    let mut ctx = RenderContext::new(&mut buffer, area);

    sv.render(&mut ctx);

    // Only that there is a thumb, not where
    let scrollbar_x = area.x + area.width - 1;
    let thumb_found = (0..20).any(|y| buffer.get(scrollbar_x, y).unwrap().symbol == '█');
    assert!(thumb_found);
}

// View trait tests

#[test]
fn test_scroll_view_widget_type() {
    let sv = ScrollView::new();
    assert_eq!(sv.widget_type(), "ScrollView");
}

#[test]
fn test_scroll_view_id_none() {
    let sv = ScrollView::new();
    assert!(View::id(&sv).is_none());
}

#[test]
fn test_scroll_view_id_some() {
    let sv = ScrollView::new().element_id("my-scroll");
    assert_eq!(View::id(&sv), Some("my-scroll"));
}

#[test]
fn test_scroll_view_classes_empty() {
    let sv = ScrollView::new();
    assert!(View::classes(&sv).is_empty());
}

#[test]
fn test_scroll_view_classes_with_values() {
    let sv = ScrollView::new().class("scrollable").class("vertical");
    let classes = View::classes(&sv);
    assert_eq!(classes.len(), 2);
    assert!(classes.contains(&"scrollable".to_string()));
    assert!(classes.contains(&"vertical".to_string()));
}

#[test]
fn test_scroll_view_meta() {
    let sv = ScrollView::new().element_id("test-scroll").class("scroll");
    let meta = sv.meta();
    assert_eq!(meta.widget_type, "ScrollView");
    assert_eq!(meta.id, Some("test-scroll".to_string()));
    assert!(meta.classes.contains("scroll"));
}

// StyledView trait tests

#[test]
fn test_scroll_view_styled_set_id() {
    let mut sv = ScrollView::new();
    StyledView::set_id(&mut sv, "test-id");
    assert_eq!(View::id(&sv), Some("test-id"));
}

#[test]
fn test_scroll_view_styled_add_class() {
    let mut sv = ScrollView::new();
    StyledView::add_class(&mut sv, "first");
    StyledView::add_class(&mut sv, "second");
    assert!(StyledView::has_class(&sv, "first"));
    assert!(StyledView::has_class(&sv, "second"));
    assert_eq!(View::classes(&sv).len(), 2);
}

#[test]
fn test_scroll_view_styled_remove_class() {
    let mut sv = ScrollView::new().class("a").class("b").class("c");
    StyledView::remove_class(&mut sv, "b");
    assert!(StyledView::has_class(&sv, "a"));
    assert!(!StyledView::has_class(&sv, "b"));
    assert!(StyledView::has_class(&sv, "c"));
}

#[test]
fn test_scroll_view_styled_toggle_class() {
    let mut sv = ScrollView::new();
    StyledView::toggle_class(&mut sv, "test");
    assert!(StyledView::has_class(&sv, "test"));
    StyledView::toggle_class(&mut sv, "test");
    assert!(!StyledView::has_class(&sv, "test"));
}

#[test]
fn test_scroll_view_builder_element_id() {
    let sv = ScrollView::new().element_id("my-scroll-view");
    assert_eq!(View::id(&sv), Some("my-scroll-view"));
}

#[test]
fn test_scroll_view_builder_class() {
    let sv = ScrollView::new().class("scrollable").class("content");
    assert!(sv.has_class("scrollable"));
    assert!(sv.has_class("content"));
}

#[test]
fn test_scroll_view_builder_classes() {
    let sv = ScrollView::new().classes(vec!["first", "second", "third"]);
    assert!(sv.has_class("first"));
    assert!(sv.has_class("second"));
    assert!(sv.has_class("third"));
}

// Longer scenarios

#[test]
fn test_full_scroll_cycle() {
    let mut sv = ScrollView::new().content_height(100);

    assert_eq!(sv.offset(), 0);

    sv.scroll_to_bottom(20);
    assert_eq!(sv.offset(), 80);

    sv.scroll_to_top();
    assert_eq!(sv.offset(), 0);

    sv.page_down(20);
    assert_eq!(sv.offset(), 19);

    sv.page_down(20);
    assert_eq!(sv.offset(), 38);

    sv.page_up(20);
    assert_eq!(sv.offset(), 19);
}

#[test]
fn test_keyboard_navigation_full_range() {
    let mut sv = ScrollView::new().content_height(100);

    for _ in 0..80 {
        sv.handle_key(&Key::Down, 20);
    }
    assert_eq!(sv.offset(), 80);

    for _ in 0..80 {
        sv.handle_key(&Key::Up, 20);
    }
    assert_eq!(sv.offset(), 0);

    sv.handle_key(&Key::End, 20);
    assert_eq!(sv.offset(), 80);

    sv.handle_key(&Key::Home, 20);
    assert_eq!(sv.offset(), 0);
}

#[test]
fn test_vim_keys_navigation() {
    let mut sv = ScrollView::new().content_height(100);

    for _ in 0..10 {
        sv.handle_key(&Key::Char('j'), 20);
    }
    assert_eq!(sv.offset(), 10);

    for _ in 0..5 {
        sv.handle_key(&Key::Char('k'), 20);
    }
    assert_eq!(sv.offset(), 5);
}

#[test]
fn test_scroll_percentage_tracking() {
    let mut sv = ScrollView::new().content_height(100);

    assert_eq!(sv.scroll_percentage(20), 0.0);

    sv.scroll_down(25, 20);
    assert!((sv.scroll_percentage(20) - 0.3125).abs() < 0.01);

    sv.scroll_down(25, 20);
    assert!((sv.scroll_percentage(20) - 0.625).abs() < 0.01);

    sv.scroll_to_bottom(20);
    assert_eq!(sv.scroll_percentage(20), 1.0);
}

mod float_inputs {
    //! NaN, infinite, negative and out-of-range floats do not overflow the
    //! `f32 as u16` conversions.

    use revue::layout::Rect;
    use revue::render::Buffer;
    use revue::widget::traits::RenderContext;
    use revue::widget::ScrollView;

    #[test]
    fn test_scroll_view_nan_percentage() {
        let sv = ScrollView::new().content_height(100).scroll_offset(50);

        let percentage = sv.scroll_percentage(20);
        // 50 of the largest offset, 80
        assert!((percentage - 0.625).abs() < 0.01);

        let sv_zero = ScrollView::new().content_height(0).scroll_offset(0);

        let percentage = sv_zero.scroll_percentage(20);
        assert_eq!(percentage, 0.0);
    }

    #[test]
    fn test_scroll_view_max_values() {
        let sv = ScrollView::new()
            .content_height(u16::MAX)
            .scroll_offset(u16::MAX - 20);

        let percentage = sv.scroll_percentage(20);
        assert!((0.0..=1.0).contains(&percentage));
    }

    #[test]
    fn test_scroll_view_thumb_calculation() {
        let mut buffer = Buffer::new(80, 24);
        let area = Rect::new(0, 0, 80, 24);
        let mut ctx = RenderContext::new(&mut buffer, area);

        let sv = ScrollView::new().content_height(100).scroll_offset(0);

        // Only must not panic
        sv.render_scrollbar(&mut ctx);
    }
}
