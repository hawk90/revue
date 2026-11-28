//! StatusBar widget tests

use revue::layout::Rect;
use revue::render::Buffer;
use revue::render::Modifier;
use revue::style::Color;
use revue::style::Style;
use revue::style::VisualStyle;
use revue::widget::footer;
use revue::widget::header;
use revue::widget::key_hint;
use revue::widget::status_section;
use revue::widget::statusbar;
use revue::widget::traits::RenderContext;
use revue::widget::KeyHint;
use revue::widget::StatusBar;
use revue::widget::StatusSection;
use revue::widget::StyledView;
use revue::widget::View;

#[allow(deprecated)] // never read (#799)
use revue::widget::SectionAlign;
use revue::widget::StatusBarPosition;

fn row(bar: &StatusBar, y: u16) -> String {
    let mut buffer = Buffer::new(40, 5);
    let mut ctx = RenderContext::new(&mut buffer, Rect::new(0, 0, 40, 5));
    bar.render(&mut ctx);
    (0..40)
        .map(|x| buffer.get(x, y).map(|c| c.symbol).unwrap_or(' '))
        .collect::<String>()
        .trim_end()
        .to_string()
}

fn contents(sections: &[StatusSection]) -> Vec<&str> {
    sections.iter().map(|s| s.content.as_str()).collect()
}

#[test]
#[allow(deprecated)]
fn test_section_align_default() {
    assert_eq!(SectionAlign::default(), SectionAlign::Left);
    assert_ne!(SectionAlign::Left, SectionAlign::Center);
    assert_ne!(SectionAlign::Center, SectionAlign::Right);
}

#[test]
fn test_status_bar_new() {
    let bar = StatusBar::new();
    assert!(bar.get_left().is_empty());
    assert!(bar.get_center().is_empty());
    assert!(bar.get_right().is_empty());
    assert!(bar.get_key_hints().is_empty());
    assert_eq!(bar.get_height(), 1);
    assert_eq!(bar.get_separator(), None);
    assert_eq!(bar.get_fg(), None);
    assert_eq!(bar.get_position(), StatusBarPosition::Bottom);
}

#[test]
fn test_status_bar_default_and_helper_match_new() {
    for bar in [StatusBar::default(), statusbar()] {
        assert!(bar.get_left().is_empty());
        assert_eq!(bar.get_height(), 1);
        assert_eq!(bar.get_bg(), StatusBar::new().get_bg());
        assert_eq!(bar.get_position(), StatusBarPosition::Bottom);
    }
}

#[test]
fn test_status_bar_position_default_and_variants() {
    assert_eq!(StatusBarPosition::default(), StatusBarPosition::Bottom);
    assert_ne!(StatusBarPosition::Top, StatusBarPosition::Bottom);
}

#[test]
fn test_status_bar_header_and_footer_positions() {
    assert_eq!(StatusBar::new().get_position(), StatusBarPosition::Bottom);
    assert_eq!(header().get_position(), StatusBarPosition::Top);
    assert_eq!(footer().get_position(), StatusBarPosition::Bottom);
    assert_eq!(
        StatusBar::new().header().get_position(),
        StatusBarPosition::Top
    );
    assert_eq!(header().footer().get_position(), StatusBarPosition::Bottom);
}

#[test]
fn test_status_bar_position_builder_moves_the_bar() {
    let top = StatusBar::new()
        .position(StatusBarPosition::Top)
        .left_text("Top");
    assert_eq!(top.get_position(), StatusBarPosition::Top);
    assert_eq!(row(&top, 0), "Top");
    assert_eq!(row(&top, 4), "");

    let bottom = top.position(StatusBarPosition::Bottom);
    assert_eq!(row(&bottom, 0), "");
    assert_eq!(row(&bottom, 4), "Top");
}

#[test]
fn test_status_bar_render_y() {
    assert_eq!(header().get_render_y(24), 0);
    assert_eq!(footer().get_render_y(24), 23);
    assert_eq!(footer().height(2).get_render_y(24), 22);
    assert_eq!(header().height(2).get_render_y(24), 0);
}

#[test]
fn test_status_bar_sections() {
    let bar = StatusBar::new()
        .left(StatusSection::new("Left").bold())
        .left_text("File.txt")
        .center_text("Line 1, Col 1")
        .center(StatusSection::new("Center"))
        .right_text("UTF-8")
        .right(StatusSection::new("Right").fg(Color::RED));

    assert_eq!(contents(bar.get_left()), ["Left", "File.txt"]);
    assert!(bar.get_left()[0].bold);
    assert_eq!(contents(bar.get_center()), ["Line 1, Col 1", "Center"]);
    assert_eq!(contents(bar.get_right()), ["UTF-8", "Right"]);
    assert_eq!(bar.get_right()[1].fg, Some(Color::RED));
}

#[test]
fn test_status_bar_colors() {
    let bar = StatusBar::new().bg(Color::BLUE).fg(Color::YELLOW);
    assert_eq!(bar.get_bg(), Color::BLUE);
    assert_eq!(bar.get_fg(), Some(Color::YELLOW));
}

#[test]
fn test_status_bar_keys() {
    let bar = StatusBar::new()
        .key("^X", "Exit")
        .keys(vec![KeyHint::new("^S", "Save"), KeyHint::new("^O", "Open")])
        .key("^Q", "Quit");
    let hints: Vec<(&str, &str)> = bar
        .get_key_hints()
        .iter()
        .map(|h| (h.key.as_str(), h.description.as_str()))
        .collect();
    assert_eq!(
        hints,
        [
            ("^X", "Exit"),
            ("^S", "Save"),
            ("^O", "Open"),
            ("^Q", "Quit")
        ]
    );
}

#[test]
fn test_status_bar_separator_and_height() {
    let bar = StatusBar::new().separator('|').height(2);
    assert_eq!(bar.get_separator(), Some('|'));
    assert_eq!(bar.get_height(), 2);
    assert_eq!(StatusBar::new().height(0).get_height(), 1);
}

#[test]
fn test_status_bar_update_sections() {
    let mut bar = StatusBar::new()
        .left_text("L0")
        .left_text("L1")
        .center_text("C0")
        .right_text("R0");
    bar.update_left(1, "L1 updated");
    bar.update_center(0, "C0 updated");
    bar.update_right(0, "R0 updated");
    assert_eq!(contents(bar.get_left()), ["L0", "L1 updated"]);
    assert_eq!(contents(bar.get_center()), ["C0 updated"]);
    assert_eq!(contents(bar.get_right()), ["R0 updated"]);
}

#[test]
fn test_status_bar_update_keeps_section_style() {
    let mut bar = StatusBar::new().left(StatusSection::new("Mode").bold().fg(Color::GREEN));
    bar.update_left(0, "INSERT");
    assert_eq!(bar.get_left()[0].content, "INSERT");
    assert!(bar.get_left()[0].bold);
    assert_eq!(bar.get_left()[0].fg, Some(Color::GREEN));
}

#[test]
fn test_status_bar_update_invalid_index() {
    let mut bar = StatusBar::new().left_text("Test");
    bar.update_left(5, "Won't update");
    bar.update_center(0, "No center");
    bar.update_right(3, "No right");
    assert_eq!(contents(bar.get_left()), ["Test"]);
    assert!(bar.get_center().is_empty());
    assert!(bar.get_right().is_empty());
}

#[test]
fn test_status_bar_clear() {
    let mut bar = StatusBar::new()
        .left_text("L")
        .center_text("C")
        .right_text("R")
        .key("Ctrl+S", "Save")
        .separator('|')
        .bg(Color::BLUE);
    bar.clear();
    assert!(bar.get_left().is_empty());
    assert!(bar.get_center().is_empty());
    assert!(bar.get_right().is_empty());
    assert!(bar.get_key_hints().is_empty());
    // Only content is cleared, not configuration.
    assert_eq!(bar.get_separator(), Some('|'));
    assert_eq!(bar.get_bg(), Color::BLUE);
}

#[test]
fn test_status_bar_render_left_and_right_text() {
    let bar = StatusBar::new().left_text("Left").right_text("Right");
    let bottom = row(&bar, 4);
    assert!(bottom.starts_with("Left"), "{bottom:?}");
    assert!(bottom.ends_with("Right"), "{bottom:?}");
    assert_eq!(row(&bar, 0), "");
}

/// #799: the separator only left a gap; its character was never drawn.
#[test]
fn test_status_bar_draws_the_separator_between_sections() {
    let bar = StatusBar::new()
        .height(1)
        .separator('|')
        .left_text("A")
        .left_text("B")
        .right_text("C")
        .right_text("D");
    let text = row(&bar, 4);
    assert!(text.starts_with("A|B"), "left sections: {text:?}");
    assert!(
        !text.starts_with("A|B|"),
        "separator after the last section: {text:?}"
    );
    assert!(text.ends_with("C|D"), "right sections: {text:?}");
}

// =============================================================================
// Constructor Tests
// =============================================================================

#[test]
fn test_statusbar_new() {
    let bar = StatusBar::new();
    // 기본 설정으로 생성되는지 확인 - 렌더링을 통해 검증
    let mut buffer = Buffer::new(80, 24);
    let area = Rect::new(0, 0, 80, 24);
    let mut ctx = RenderContext::new(&mut buffer, area);
    bar.render(&mut ctx);
    // 패닉하지 않고 렌더링되어야 함
    assert!(buffer.get(0, 23).is_some());
}

#[test]
fn test_statusbar_default() {
    let bar = StatusBar::default();
    let mut buffer = Buffer::new(80, 24);
    let area = Rect::new(0, 0, 80, 24);
    let mut ctx = RenderContext::new(&mut buffer, area);
    bar.render(&mut ctx);
    assert!(buffer.get(0, 23).is_some());
}

#[test]
fn test_statusbar_helper() {
    let bar = statusbar();
    let mut buffer = Buffer::new(80, 24);
    let area = Rect::new(0, 0, 80, 24);
    let mut ctx = RenderContext::new(&mut buffer, area);
    bar.render(&mut ctx);
    assert!(buffer.get(0, 23).is_some());
}

// =============================================================================
// Builder Methods - Position Tests
// =============================================================================

#[test]
fn test_statusbar_header_position() {
    let bar = StatusBar::new().header();
    let mut buffer = Buffer::new(80, 24);
    let area = Rect::new(0, 0, 80, 24);
    let mut ctx = RenderContext::new(&mut buffer, area);
    bar.render(&mut ctx);
    // 상단에 렌더링되어야 함 (y=0)
    assert!(buffer.get(0, 0).is_some());
}

#[test]
fn test_statusbar_footer_position() {
    let bar = StatusBar::new().footer();
    let mut buffer = Buffer::new(80, 24);
    let area = Rect::new(0, 0, 80, 24);
    let mut ctx = RenderContext::new(&mut buffer, area);
    bar.render(&mut ctx);
    // 하단에 렌더링되어야 함 (y=23)
    assert!(buffer.get(0, 23).is_some());
}

#[test]
fn test_statusbar_header() {
    let bar = StatusBar::new().header();
    let mut buffer = Buffer::new(80, 24);
    let area = Rect::new(0, 0, 80, 24);
    let mut ctx = RenderContext::new(&mut buffer, area);
    bar.render(&mut ctx);
    // 상단 위치여야 함
    assert!(buffer.get(0, 0).is_some());
}

#[test]
fn test_statusbar_footer() {
    let bar = StatusBar::new().footer();
    let mut buffer = Buffer::new(80, 24);
    let area = Rect::new(0, 0, 80, 24);
    let mut ctx = RenderContext::new(&mut buffer, area);
    bar.render(&mut ctx);
    // 하단 위치여야 함
    assert!(buffer.get(0, 23).is_some());
}

#[test]
fn test_helper_header() {
    let bar = header();
    let mut buffer = Buffer::new(80, 24);
    let area = Rect::new(0, 0, 80, 24);
    let mut ctx = RenderContext::new(&mut buffer, area);
    bar.render(&mut ctx);
    // 상단 위치여야 함
    assert!(buffer.get(0, 0).is_some());
}

#[test]
fn test_helper_footer() {
    let bar = footer();
    let mut buffer = Buffer::new(80, 24);
    let area = Rect::new(0, 0, 80, 24);
    let mut ctx = RenderContext::new(&mut buffer, area);
    bar.render(&mut ctx);
    // 하단 위치여야 함
    assert!(buffer.get(0, 23).is_some());
}

// =============================================================================
// Builder Methods - Section Tests
// =============================================================================

#[test]
fn test_statusbar_left_section() {
    let section = StatusSection::new("Left Text");
    let bar = StatusBar::new().left(section);
    let mut buffer = Buffer::new(80, 24);
    let area = Rect::new(0, 0, 80, 24);
    let mut ctx = RenderContext::new(&mut buffer, area);
    bar.render(&mut ctx);
    // 왼쪽 섹션이 렌더링되어야 함
    let cell = buffer.get(0, 23);
    assert!(cell.is_some());
    assert_eq!(cell.unwrap().symbol, 'L');
}

#[test]
fn test_statusbar_center_section() {
    let section = StatusSection::new("Center Text");
    let bar = StatusBar::new().center(section);
    let mut buffer = Buffer::new(80, 24);
    let area = Rect::new(0, 0, 80, 24);
    let mut ctx = RenderContext::new(&mut buffer, area);
    bar.render(&mut ctx);
    // 중앙 섹션이 렌더링되어야 함
    let cell = buffer.get(40, 23);
    assert!(cell.is_some());
}

#[test]
fn test_statusbar_right_section() {
    let section = StatusSection::new("Right Text");
    let bar = StatusBar::new().right(section);
    let mut buffer = Buffer::new(80, 24);
    let area = Rect::new(0, 0, 80, 24);
    let mut ctx = RenderContext::new(&mut buffer, area);
    bar.render(&mut ctx);
    // 오른쪽 섹션이 렌더링되어야 함
    let cell = buffer.get(79, 23);
    assert!(cell.is_some());
}

#[test]
fn test_statusbar_left_text() {
    let bar = StatusBar::new().left_text("File.txt");
    let mut buffer = Buffer::new(80, 24);
    let area = Rect::new(0, 0, 80, 24);
    let mut ctx = RenderContext::new(&mut buffer, area);
    bar.render(&mut ctx);
    let cell = buffer.get(0, 23).unwrap();
    assert_eq!(cell.symbol, 'F');
}

#[test]
fn test_statusbar_center_text() {
    let bar = StatusBar::new().center_text("Line 1, Col 1");
    let mut buffer = Buffer::new(80, 24);
    let area = Rect::new(0, 0, 80, 24);
    let mut ctx = RenderContext::new(&mut buffer, area);
    bar.render(&mut ctx);
    // 중앙 텍스트가 렌더링되어야 함
    let mut found = false;
    for x in 0..80 {
        if let Some(cell) = buffer.get(x, 23) {
            if cell.symbol == 'L' {
                found = true;
                break;
            }
        }
    }
    assert!(found);
}

#[test]
fn test_statusbar_right_text() {
    let bar = StatusBar::new().right_text("UTF-8");
    let mut buffer = Buffer::new(80, 24);
    let area = Rect::new(0, 0, 80, 24);
    let mut ctx = RenderContext::new(&mut buffer, area);
    bar.render(&mut ctx);
    // 오른쪽 텍스트가 렌더링되어야 함
    let mut found = false;
    for x in 0..80 {
        if let Some(cell) = buffer.get(x, 23) {
            if cell.symbol == 'U' {
                found = true;
                break;
            }
        }
    }
    assert!(found);
}

#[test]
fn test_statusbar_multiple_left_sections() {
    let bar = StatusBar::new()
        .left_text("First")
        .left_text("Second")
        .left_text("Third");
    let mut buffer = Buffer::new(80, 24);
    let area = Rect::new(0, 0, 80, 24);
    let mut ctx = RenderContext::new(&mut buffer, area);
    bar.render(&mut ctx);
    // 첫 번째 섹션의 첫 글자가 있어야 함
    assert_eq!(buffer.get(0, 23).unwrap().symbol, 'F');
}

#[test]
fn test_statusbar_multiple_center_sections() {
    let bar = StatusBar::new()
        .center_text("A")
        .center_text("B")
        .center_text("C");
    let mut buffer = Buffer::new(80, 24);
    let area = Rect::new(0, 0, 80, 24);
    let mut ctx = RenderContext::new(&mut buffer, area);
    bar.render(&mut ctx);
    // 렌더링되어야 함
    assert!(buffer.get(40, 23).is_some());
}

#[test]
fn test_statusbar_multiple_right_sections() {
    let bar = StatusBar::new()
        .right_text("X")
        .right_text("Y")
        .right_text("Z");
    let mut buffer = Buffer::new(80, 24);
    let area = Rect::new(0, 0, 80, 24);
    let mut ctx = RenderContext::new(&mut buffer, area);
    bar.render(&mut ctx);
    // 렌더링되어야 함
    assert!(buffer.get(79, 23).is_some());
}

// =============================================================================
// Builder Methods - Color Tests
// =============================================================================

#[test]
fn test_statusbar_bg() {
    let bar = StatusBar::new().bg(Color::BLUE);
    let mut buffer = Buffer::new(80, 24);
    let area = Rect::new(0, 0, 80, 24);
    let mut ctx = RenderContext::new(&mut buffer, area);
    bar.render(&mut ctx);
    let cell = buffer.get(0, 23).unwrap();
    assert_eq!(cell.bg, Some(Color::BLUE));
}

#[test]
fn test_statusbar_fg() {
    let bar = StatusBar::new().fg(Color::YELLOW).left_text("Test");
    let mut buffer = Buffer::new(80, 24);
    let area = Rect::new(0, 0, 80, 24);
    let mut ctx = RenderContext::new(&mut buffer, area);
    bar.render(&mut ctx);
    let cell = buffer.get(0, 23).unwrap();
    assert_eq!(cell.fg, Some(Color::YELLOW));
}

#[test]
fn test_statusbar_both_colors() {
    let bar = StatusBar::new()
        .bg(Color::BLACK)
        .fg(Color::WHITE)
        .left_text("Test");
    let mut buffer = Buffer::new(80, 24);
    let area = Rect::new(0, 0, 80, 24);
    let mut ctx = RenderContext::new(&mut buffer, area);
    bar.render(&mut ctx);
    let cell = buffer.get(0, 23).unwrap();
    assert_eq!(cell.bg, Some(Color::BLACK));
    assert_eq!(cell.fg, Some(Color::WHITE));
}

// =============================================================================
// Builder Methods - Key Hints Tests
// =============================================================================

#[test]
fn test_statusbar_key() {
    let bar = StatusBar::new().key("^X", "Exit").height(2);
    let mut buffer = Buffer::new(80, 24);
    let area = Rect::new(0, 0, 80, 24);
    let mut ctx = RenderContext::new(&mut buffer, area);
    bar.render(&mut ctx);
    // 키 힌트가 렌더링되어야 함
    assert!(buffer.get(0, 22).is_some());
}

#[test]
fn test_statusbar_multiple_keys() {
    let bar = StatusBar::new()
        .key("^S", "Save")
        .key("^O", "Open")
        .key("^X", "Exit")
        .height(2);
    let mut buffer = Buffer::new(80, 24);
    let area = Rect::new(0, 0, 80, 24);
    let mut ctx = RenderContext::new(&mut buffer, area);
    bar.render(&mut ctx);
    // 키 힌트가 렌더링되어야 함
    assert!(buffer.get(0, 22).is_some());
}

#[test]
fn test_statusbar_keys_vec() {
    let hints = vec![KeyHint::new("^S", "Save"), KeyHint::new("^O", "Open")];
    let bar = StatusBar::new().keys(hints).height(2);
    let mut buffer = Buffer::new(80, 24);
    let area = Rect::new(0, 0, 80, 24);
    let mut ctx = RenderContext::new(&mut buffer, area);
    bar.render(&mut ctx);
    assert!(buffer.get(0, 22).is_some());
}

// =============================================================================
// Builder Methods - Separator and Height Tests
// =============================================================================

#[test]
fn test_statusbar_separator() {
    let bar = StatusBar::new()
        .separator('|')
        .left_text("First")
        .left_text("Second");
    let mut buffer = Buffer::new(80, 24);
    let area = Rect::new(0, 0, 80, 24);
    let mut ctx = RenderContext::new(&mut buffer, area);
    bar.render(&mut ctx);
    // 구분자가 있어야 함
    let first_section_end = "First".len();
    let cell = buffer.get(first_section_end as u16, 23);
    assert!(cell.is_some());
}

#[test]
fn test_statusbar_height() {
    let bar = StatusBar::new().height(2);
    let mut buffer = Buffer::new(80, 24);
    let area = Rect::new(0, 0, 80, 24);
    let mut ctx = RenderContext::new(&mut buffer, area);
    bar.render(&mut ctx);
    // 높이 2만큼 렌더링되어야 함
    assert!(buffer.get(0, 22).is_some());
    assert!(buffer.get(0, 23).is_some());
}

#[test]
fn test_statusbar_height_minimum() {
    // 높이는 최소 1이어야 함
    let bar = StatusBar::new().height(0);
    let mut buffer = Buffer::new(80, 24);
    let area = Rect::new(0, 0, 80, 24);
    let mut ctx = RenderContext::new(&mut buffer, area);
    bar.render(&mut ctx);
    // 최소 높이 1로 렌더링되어야 함
    assert!(buffer.get(0, 23).is_some());
}

#[test]
fn test_statusbar_height_large() {
    let bar = StatusBar::new().height(5);
    let mut buffer = Buffer::new(80, 24);
    let area = Rect::new(0, 0, 80, 24);
    let mut ctx = RenderContext::new(&mut buffer, area);
    bar.render(&mut ctx);
    // 렌더링되어야 함
    assert!(buffer.get(0, 19).is_some());
}

// =============================================================================
// StatusSection Tests
// =============================================================================

#[test]
fn test_section_new() {
    let section = StatusSection::new("Test");
    assert_eq!(section.content, "Test");
    assert_eq!(section.fg, None);
    assert_eq!(section.bg, None);
    assert!(!section.bold);
    assert_eq!(section.min_width, 0);
    assert_eq!(section.priority, 0);
}

#[test]
fn test_section_helper() {
    let section = status_section("Helper");
    assert_eq!(section.content, "Helper");
}

#[test]
fn test_section_fg() {
    let section = StatusSection::new("Test").fg(Color::RED);
    assert_eq!(section.fg, Some(Color::RED));
}

#[test]
fn test_section_bg() {
    let section = StatusSection::new("Test").bg(Color::BLUE);
    assert_eq!(section.bg, Some(Color::BLUE));
}

#[test]
fn test_section_bold() {
    let section = StatusSection::new("Test").bold();
    assert!(section.bold);
}

#[test]
fn test_section_min_width() {
    let section = StatusSection::new("Hi").min_width(10);
    assert_eq!(section.min_width, 10);
}

#[test]
fn test_section_priority() {
    let section = StatusSection::new("Test").priority(5);
    assert_eq!(section.priority, 5);
}

#[test]
fn test_section_width() {
    let section = StatusSection::new("Hello");
    assert_eq!(section.width(), 5);

    let section_with_min = StatusSection::new("Hi").min_width(10);
    assert_eq!(section_with_min.width(), 10);
}

#[test]
fn test_section_builder_chain() {
    let section = StatusSection::new("Test")
        .fg(Color::YELLOW)
        .bg(Color::BLACK)
        .bold()
        .min_width(15)
        .priority(3);

    assert_eq!(section.content, "Test");
    assert_eq!(section.fg, Some(Color::YELLOW));
    assert_eq!(section.bg, Some(Color::BLACK));
    assert!(section.bold);
    assert_eq!(section.min_width, 15);
    assert_eq!(section.priority, 3);
}

// =============================================================================
// KeyHint Tests
// =============================================================================

#[test]
fn test_key_hint_new() {
    let hint = KeyHint::new("^X", "Exit");
    assert_eq!(hint.key, "^X");
    assert_eq!(hint.description, "Exit");
}

#[test]
fn test_key_hint_helper() {
    let hint = key_hint("^S", "Save");
    assert_eq!(hint.key, "^S");
    assert_eq!(hint.description, "Save");
}

// =============================================================================
// Update Methods Tests
// =============================================================================

#[test]
fn test_update_left() {
    let mut bar = StatusBar::new().left_text("Original").left_text("Second");

    bar.update_left(0, "Updated");

    // 렌더링하여 업데이트 확인
    let mut buffer = Buffer::new(80, 24);
    let area = Rect::new(0, 0, 80, 24);
    let mut ctx = RenderContext::new(&mut buffer, area);
    bar.render(&mut ctx);
    // 업데이트된 텍스트가 렌더링되어야 함
    assert_eq!(buffer.get(0, 23).unwrap().symbol, 'U');
}

#[test]
fn test_update_center() {
    let mut bar = StatusBar::new().center_text("Original");

    bar.update_center(0, "Updated");

    let mut buffer = Buffer::new(80, 24);
    let area = Rect::new(0, 0, 80, 24);
    let mut ctx = RenderContext::new(&mut buffer, area);
    bar.render(&mut ctx);
    // 업데이트된 텍스트가 있어야 함
    let mut found = false;
    for x in 0..80 {
        if let Some(cell) = buffer.get(x, 23) {
            if cell.symbol == 'U' {
                found = true;
                break;
            }
        }
    }
    assert!(found);
}

#[test]
fn test_update_right() {
    let mut bar = StatusBar::new().right_text("Original");

    bar.update_right(0, "Updated");

    let mut buffer = Buffer::new(80, 24);
    let area = Rect::new(0, 0, 80, 24);
    let mut ctx = RenderContext::new(&mut buffer, area);
    bar.render(&mut ctx);
    // 업데이트된 텍스트가 있어야 함
    let mut found = false;
    for x in 0..80 {
        if let Some(cell) = buffer.get(x, 23) {
            if cell.symbol == 'U' {
                found = true;
                break;
            }
        }
    }
    assert!(found);
}

#[test]
fn test_update_left_invalid_index() {
    let mut bar = StatusBar::new().left_text("Test");

    // 유효하지 않은 인덱스로 업데이트해도 패닉하지 않아야 함
    bar.update_left(5, "Should not update");

    let mut buffer = Buffer::new(80, 24);
    let area = Rect::new(0, 0, 80, 24);
    let mut ctx = RenderContext::new(&mut buffer, area);
    bar.render(&mut ctx);
    // 원본 텍스트가 그대로 있어야 함
    assert_eq!(buffer.get(0, 23).unwrap().symbol, 'T');
}

#[test]
fn test_update_center_invalid_index() {
    let mut bar = StatusBar::new().center_text("Test");

    bar.update_center(10, "Should not update");

    let mut buffer = Buffer::new(80, 24);
    let area = Rect::new(0, 0, 80, 24);
    let mut ctx = RenderContext::new(&mut buffer, area);
    bar.render(&mut ctx);
    // 원본 텍스트 유지
    let mut found = false;
    for x in 0..80 {
        if let Some(cell) = buffer.get(x, 23) {
            if cell.symbol == 'T' {
                found = true;
                break;
            }
        }
    }
    assert!(found);
}

#[test]
fn test_update_right_invalid_index() {
    let mut bar = StatusBar::new().right_text("Test");

    bar.update_right(100, "Should not update");

    let mut buffer = Buffer::new(80, 24);
    let area = Rect::new(0, 0, 80, 24);
    let mut ctx = RenderContext::new(&mut buffer, area);
    bar.render(&mut ctx);
    // 원본 텍스트 유지
    let mut found = false;
    for x in 0..80 {
        if let Some(cell) = buffer.get(x, 23) {
            if cell.symbol == 'T' {
                found = true;
                break;
            }
        }
    }
    assert!(found);
}

// =============================================================================
// Clear Method Tests
// =============================================================================

#[test]
fn test_clear() {
    let mut bar = StatusBar::new()
        .left_text("Left")
        .center_text("Center")
        .right_text("Right")
        .key("^X", "Exit");

    bar.clear();

    // 모든 섹션이 삭제된 후 렌더링
    let mut buffer = Buffer::new(80, 24);
    let area = Rect::new(0, 0, 80, 24);
    let mut ctx = RenderContext::new(&mut buffer, area);
    bar.render(&mut ctx);
    // 배경만 있어야 함
    assert!(buffer.get(0, 23).is_some());
}

// =============================================================================
// Render Tests - Basic
// =============================================================================

#[test]
fn test_statusbar_render_basic() {
    let mut buffer = Buffer::new(80, 24);
    let area = Rect::new(0, 0, 80, 24);
    let mut ctx = RenderContext::new(&mut buffer, area);

    let bar = StatusBar::new()
        .left_text("Left")
        .center_text("Center")
        .right_text("Right");

    bar.render(&mut ctx);

    // 배경이 렌더링되었는지 확인
    let cell = buffer.get(0, 23);
    assert!(cell.is_some());
    assert_eq!(cell.unwrap().bg, Some(Color::rgb(40, 40, 40)));
}

#[test]
fn test_statusbar_render_top() {
    let mut buffer = Buffer::new(80, 24);
    let area = Rect::new(0, 0, 80, 24);
    let mut ctx = RenderContext::new(&mut buffer, area);

    let bar = StatusBar::new().header().left_text("Header");

    bar.render(&mut ctx);

    // 상단에 렌더링되는지 확인
    let cell = buffer.get(0, 0);
    assert!(cell.is_some());
}

#[test]
fn test_statusbar_render_bottom() {
    let mut buffer = Buffer::new(80, 24);
    let area = Rect::new(0, 0, 80, 24);
    let mut ctx = RenderContext::new(&mut buffer, area);

    let bar = StatusBar::new().footer().left_text("Footer");

    bar.render(&mut ctx);

    // 하단에 렌더링되는지 확인
    let cell = buffer.get(0, 23);
    assert!(cell.is_some());
}

#[test]
fn test_statusbar_render_with_text() {
    let mut buffer = Buffer::new(80, 24);
    let area = Rect::new(0, 0, 80, 24);
    let mut ctx = RenderContext::new(&mut buffer, area);

    let bar = StatusBar::new().left_text("File.txt");

    bar.render(&mut ctx);

    // 텍스트가 렌더링되었는지 확인
    let cell = buffer.get(0, 23);
    assert!(cell.is_some());
    assert_eq!(cell.unwrap().symbol, 'F');
}

#[test]
fn test_statusbar_render_custom_bg() {
    let mut buffer = Buffer::new(80, 24);
    let area = Rect::new(0, 0, 80, 24);
    let mut ctx = RenderContext::new(&mut buffer, area);

    let bar = StatusBar::new().bg(Color::BLUE);

    bar.render(&mut ctx);

    let cell = buffer.get(0, 23).unwrap();
    assert_eq!(cell.bg, Some(Color::BLUE));
}

#[test]
fn test_statusbar_render_custom_fg() {
    let mut buffer = Buffer::new(80, 24);
    let area = Rect::new(0, 0, 80, 24);
    let mut ctx = RenderContext::new(&mut buffer, area);

    let bar = StatusBar::new().fg(Color::YELLOW).left_text("Test");

    bar.render(&mut ctx);

    let cell = buffer.get(0, 23).unwrap();
    assert_eq!(cell.fg, Some(Color::YELLOW));
}

#[test]
fn test_statusbar_render_section_colors() {
    let mut buffer = Buffer::new(80, 24);
    let area = Rect::new(0, 0, 80, 24);
    let mut ctx = RenderContext::new(&mut buffer, area);

    let section = StatusSection::new("Colored").fg(Color::RED).bg(Color::BLUE);

    let bar = StatusBar::new().left(section);

    bar.render(&mut ctx);

    // 섹션의 색상이 적용되어야 함
    let cell = buffer.get(0, 23).unwrap();
    assert_eq!(cell.fg, Some(Color::RED));
    assert_eq!(cell.bg, Some(Color::BLUE));
}

#[test]
fn test_statusbar_render_bold_section() {
    let mut buffer = Buffer::new(80, 24);
    let area = Rect::new(0, 0, 80, 24);
    let mut ctx = RenderContext::new(&mut buffer, area);

    let section = StatusSection::new("Bold").bold();

    let bar = StatusBar::new().left(section);

    bar.render(&mut ctx);

    let cell = buffer.get(0, 23).unwrap();
    assert!(cell.modifier.contains(Modifier::BOLD));
}

#[test]
fn test_statusbar_render_min_width() {
    let mut buffer = Buffer::new(80, 24);
    let area = Rect::new(0, 0, 80, 24);
    let mut ctx = RenderContext::new(&mut buffer, area);

    let section = StatusSection::new("Hi").min_width(10);

    let bar = StatusBar::new().left(section);

    bar.render(&mut ctx);

    // 최소 너비만큼 공간이 확보되어야 함
    let cell = buffer.get(9, 23);
    assert!(cell.is_some());
    assert_eq!(cell.unwrap().symbol, ' ');
}

// =============================================================================
// Render Tests - Multiple Sections
// =============================================================================

#[test]
fn test_statusbar_render_multiple_left() {
    let mut buffer = Buffer::new(80, 24);
    let area = Rect::new(0, 0, 80, 24);
    let mut ctx = RenderContext::new(&mut buffer, area);

    let bar = StatusBar::new()
        .left_text("First")
        .left_text("Second")
        .left_text("Third");

    bar.render(&mut ctx);

    // 모든 섹션이 렌더링되어야 함
    assert!(buffer.get(0, 23).is_some());
    assert!(buffer.get(10, 23).is_some());
    assert!(buffer.get(20, 23).is_some());
}

#[test]
fn test_statusbar_render_all_alignments() {
    let mut buffer = Buffer::new(80, 24);
    let area = Rect::new(0, 0, 80, 24);
    let mut ctx = RenderContext::new(&mut buffer, area);

    let bar = StatusBar::new()
        .left_text("Left")
        .center_text("Center")
        .right_text("Right");

    bar.render(&mut ctx);

    // 왼쪽, 중앙, 오른쪽 모두 렌더링되어야 함
    let cell_left = buffer.get(0, 23);
    assert!(cell_left.is_some());

    // 중앙 섹션은 중간에 있어야 함
    let cell_center = buffer.get(40, 23);
    assert!(cell_center.is_some());

    // 오른쪽 섹션은 오른쪽에 있어야 함
    let cell_right = buffer.get(79, 23);
    assert!(cell_right.is_some());
}

// =============================================================================
// Render Tests - Key Hints
// =============================================================================

#[test]
fn test_statusbar_render_key_hints_two_row() {
    let mut buffer = Buffer::new(80, 24);
    let area = Rect::new(0, 0, 80, 24);
    let mut ctx = RenderContext::new(&mut buffer, area);

    let bar = StatusBar::new()
        .height(2)
        .key("^S", "Save")
        .key("^O", "Open");

    bar.render(&mut ctx);

    // 키 힌트가 두 번째 행에 렌더링되어야 함
    let cell = buffer.get(0, 22); // 23은 첫 번째 행
    assert!(cell.is_some());
}

#[test]
fn test_statusbar_render_key_hints_inline() {
    let mut buffer = Buffer::new(80, 24);
    let area = Rect::new(0, 0, 80, 24);
    let mut ctx = RenderContext::new(&mut buffer, area);

    let bar = StatusBar::new()
        .left_text("L")
        .right_text("R")
        .key("^X", "Exit");

    bar.render(&mut ctx);

    // 키 힌트가 인라인으로 렌더링되어야 함
    let cell = buffer.get(5, 23);
    assert!(cell.is_some());
}

// =============================================================================
// Render Tests - Edge Cases
// =============================================================================

#[test]
fn test_statusbar_render_zero_width() {
    let mut buffer = Buffer::new(0, 24);
    let area = Rect::new(0, 0, 0, 24);
    let mut ctx = RenderContext::new(&mut buffer, area);

    let bar = StatusBar::new().left_text("Test");

    // 너비가 0이어도 패닉하지 않아야 함
    bar.render(&mut ctx);
}

#[test]
fn test_statusbar_render_zero_height() {
    let mut buffer = Buffer::new(80, 0);
    let area = Rect::new(0, 0, 80, 0);
    let mut ctx = RenderContext::new(&mut buffer, area);

    let bar = StatusBar::new().left_text("Test");

    // 높이가 0이어도 패닉하지 않아야 함
    bar.render(&mut ctx);
}

#[test]
fn test_statusbar_render_small_area() {
    let mut buffer = Buffer::new(10, 5);
    let area = Rect::new(0, 0, 10, 5);
    let mut ctx = RenderContext::new(&mut buffer, area);

    let bar = StatusBar::new()
        .left_text("VeryLongTextThatExceedsArea")
        .right_text("AlsoLong");

    bar.render(&mut ctx);

    // 영역을 벗어나는 텍스트는 잘려야 함
    let cell = buffer.get(9, 4);
    assert!(cell.is_some());
}

#[test]
fn test_statusbar_render_empty_sections() {
    let mut buffer = Buffer::new(80, 24);
    let area = Rect::new(0, 0, 80, 24);
    let mut ctx = RenderContext::new(&mut buffer, area);

    let bar = StatusBar::new();

    bar.render(&mut ctx);

    // 빈 상태바라도 배경은 렌더링되어야 함
    let cell = buffer.get(0, 23);
    assert!(cell.is_some());
}

#[test]
fn test_statusbar_render_unicode_text() {
    let mut buffer = Buffer::new(80, 24);
    let area = Rect::new(0, 0, 80, 24);
    let mut ctx = RenderContext::new(&mut buffer, area);

    let bar = StatusBar::new().left_text("日本語テスト");

    bar.render(&mut ctx);

    // 유니코드가 렌더링되어야 함
    let cell = buffer.get(0, 23);
    assert!(cell.is_some());
}

#[test]
fn test_statusbar_render_emoji() {
    let mut buffer = Buffer::new(80, 24);
    let area = Rect::new(0, 0, 80, 24);
    let mut ctx = RenderContext::new(&mut buffer, area);

    let bar = StatusBar::new().left_text("🎉 Celebration");

    bar.render(&mut ctx);

    // 이모지가 렌더링되어야 함
    let cell = buffer.get(0, 23);
    assert!(cell.is_some());
}

#[test]
fn test_statusbar_render_height_greater_than_area() {
    let mut buffer = Buffer::new(80, 24);
    let area = Rect::new(0, 0, 80, 24);
    let mut ctx = RenderContext::new(&mut buffer, area);

    let bar = StatusBar::new().height(100);

    bar.render(&mut ctx);

    // 높이가 영역을 초과해도 패닉하지 않아야 함
    let cell = buffer.get(0, 23);
    assert!(cell.is_some());
}

// =============================================================================
// StyledView and CSS Tests
// =============================================================================

#[test]
fn test_statusbar_css_id() {
    let bar = StatusBar::new().element_id("my-statusbar");
    assert_eq!(View::id(&bar), Some("my-statusbar"));

    let meta = bar.meta();
    assert_eq!(meta.id, Some("my-statusbar".to_string()));
}

#[test]
fn test_statusbar_css_classes() {
    let bar = StatusBar::new().class("footer").class("dark");

    assert!(bar.has_class("footer"));
    assert!(bar.has_class("dark"));
    assert!(!bar.has_class("header"));

    let meta = bar.meta();
    assert!(meta.classes.contains("footer"));
    assert!(meta.classes.contains("dark"));
}

#[test]
fn test_statusbar_styled_view_set_id() {
    let mut bar = StatusBar::new();
    bar.set_id("test-id");
    assert_eq!(View::id(&bar), Some("test-id"));
}

#[test]
fn test_statusbar_styled_view_add_class() {
    let mut bar = StatusBar::new();
    bar.add_class("active");
    assert!(bar.has_class("active"));
}

#[test]
fn test_statusbar_styled_view_remove_class() {
    let mut bar = StatusBar::new().class("active");
    bar.remove_class("active");
    assert!(!bar.has_class("active"));
}

#[test]
fn test_statusbar_styled_view_toggle_class() {
    let mut bar = StatusBar::new();

    bar.toggle_class("selected");
    assert!(bar.has_class("selected"));

    bar.toggle_class("selected");
    assert!(!bar.has_class("selected"));
}

#[test]
fn test_statusbar_styled_view_has_class() {
    let bar = StatusBar::new().class("visible");
    assert!(bar.has_class("visible"));
    assert!(!bar.has_class("hidden"));
}

#[test]
fn test_statusbar_classes_builder() {
    let bar = StatusBar::new().classes(vec!["class1", "class2", "class3"]);

    assert!(bar.has_class("class1"));
    assert!(bar.has_class("class2"));
    assert!(bar.has_class("class3"));
    assert_eq!(View::classes(&bar).len(), 3);
}

#[test]
fn test_statusbar_duplicate_class_not_added() {
    let bar = StatusBar::new().class("test").class("test");

    let classes = View::classes(&bar);
    assert_eq!(classes.len(), 1);
    assert!(classes.contains(&"test".to_string()));
}

/// Draw `bar` in a 20x2 area, over `style` if given
fn drawn(bar: &StatusBar, style: Option<&Style>) -> Buffer {
    let mut buffer = Buffer::new(20, 2);
    let area = Rect::new(0, 0, 20, 2);
    let mut ctx = match style {
        Some(style) => RenderContext::with_style(&mut buffer, area, style),
        None => RenderContext::new(&mut buffer, area),
    };
    bar.render(&mut ctx);
    buffer
}

/// Every cell of a [`drawn`] two-row bar is in `bg`, except the section
/// with its own background and the key, which keep theirs
fn assert_bar_bg(buffer: &Buffer, bg: Color) {
    for y in 0..2 {
        for x in 0..20 {
            let want = match (x, y) {
                (4..=6, 0) => Color::RED,
                (0, 1) => revue::widget::SECONDARY_TEXT,
                _ => bg,
            };
            assert_eq!(buffer.get(x, y).unwrap().bg, Some(want), "({x}, {y})");
        }
    }
}

#[test]
fn test_statusbar_background_comes_from_the_stylesheet_unless_set() {
    // The fill, plain sections, separators, a key hint's description, and
    // the blank columns all take the stylesheet's background (#1636)
    let style = Style {
        visual: VisualStyle {
            background: Color::BLUE,
            ..VisualStyle::default()
        },
        ..Default::default()
    };
    let bar = StatusBar::new()
        .height(2)
        .separator('|')
        .left_text("a")
        .left_text("b")
        .left(StatusSection::new("own").bg(Color::RED))
        .right_text("r")
        .key("q", "quit");
    let buffer = drawn(&bar, Some(&style));
    let text = |y: u16| -> String { (0..20).map(|x| buffer.get(x, y).unwrap().symbol).collect() };
    assert_eq!(text(0), "a|b|own            r");
    assert_eq!(text(1), "q quit              ");
    assert_bar_bg(&buffer, Color::BLUE);
    // A background set on the bar wins over the stylesheet, and with neither
    // the bar keeps its own
    assert_bar_bg(
        &drawn(&bar.clone().bg(Color::YELLOW), Some(&style)),
        Color::YELLOW,
    );
    assert_bar_bg(&drawn(&bar, None), revue::widget::DARK_BG);
}

#[test]
fn test_statusbar_inline_override_css() {
    let bar = StatusBar::new()
        .fg(Color::GREEN)
        .bg(Color::YELLOW)
        .left_text("Override");

    let mut buffer = Buffer::new(80, 24);
    let area = Rect::new(0, 0, 80, 24);

    let style = Style {
        visual: VisualStyle {
            color: Color::RED,
            background: Color::BLUE,
            ..VisualStyle::default()
        },
        ..Default::default()
    };

    let mut ctx = RenderContext::with_style(&mut buffer, area, &style);
    bar.render(&mut ctx);

    // 인라인 스타일이 CSS를 오버라이드해야 함
    let cell = buffer.get(0, 23).unwrap();
    assert_eq!(cell.fg, Some(Color::GREEN));
    assert_eq!(cell.bg, Some(Color::YELLOW));
}

// =============================================================================
// Meta Tests
// =============================================================================

#[test]
fn test_statusbar_meta() {
    let bar = StatusBar::new()
        .element_id("statusbar-id")
        .class("footer")
        .class("dark");

    let meta = bar.meta();
    assert_eq!(meta.widget_type, "StatusBar");
    assert_eq!(meta.id, Some("statusbar-id".to_string()));
    assert!(meta.classes.contains("footer"));
    assert!(meta.classes.contains("dark"));
}

// =============================================================================
// Complex Layout Tests
// =============================================================================

#[test]
fn test_statusbar_complex_layout() {
    let mut buffer = Buffer::new(80, 24);
    let area = Rect::new(0, 0, 80, 24);
    let mut ctx = RenderContext::new(&mut buffer, area);

    let bar = StatusBar::new()
        .left(StatusSection::new("File.txt").fg(Color::CYAN).bold())
        .center(StatusSection::new("Line 42, Col 10").min_width(20))
        .right(StatusSection::new("UTF-8").fg(Color::GREEN))
        .separator('|')
        .height(2)
        .key("^S", "Save")
        .key("^X", "Exit");

    bar.render(&mut ctx);

    // 모든 요소가 렌더링되어야 함
    assert!(buffer.get(0, 22).is_some()); // 첫 번째 행
    assert!(buffer.get(0, 23).is_some()); // 두 번째 행
}

#[test]
fn test_statusbar_full_builder_chain() {
    let bar = StatusBar::new()
        .header()
        .bg(Color::BLACK)
        .fg(Color::WHITE)
        .separator('|')
        .height(2)
        .left_text("L1")
        .left_text("L2")
        .center_text("C1")
        .center_text("C2")
        .right_text("R1")
        .right_text("R2")
        .key("^S", "Save")
        .key("^O", "Open")
        .key("^X", "Exit")
        .element_id("full-bar")
        .class("status")
        .class("complex");

    // header()는 상단 위치를 설정해야 함
    let mut buffer = Buffer::new(80, 24);
    let area = Rect::new(0, 0, 80, 24);
    let mut ctx = RenderContext::new(&mut buffer, area);
    bar.render(&mut ctx);

    // 렌더링 확인
    assert!(buffer.get(0, 0).is_some());
    assert_eq!(View::id(&bar), Some("full-bar"));
    assert!(bar.has_class("status"));
    assert!(bar.has_class("complex"));
}

// =============================================================================
// Clone Tests
// =============================================================================

#[test]
fn test_status_section_clone() {
    let section1 = StatusSection::new("Test")
        .fg(Color::RED)
        .bg(Color::BLUE)
        .bold()
        .min_width(10)
        .priority(5);

    let section2 = section1.clone();

    assert_eq!(section1.content, section2.content);
    assert_eq!(section1.fg, section2.fg);
    assert_eq!(section1.bg, section2.bg);
    assert_eq!(section1.bold, section2.bold);
    assert_eq!(section1.min_width, section2.min_width);
    assert_eq!(section1.priority, section2.priority);
}

#[test]
fn test_key_hint_clone() {
    let hint1 = KeyHint::new("^X", "Exit");
    let hint2 = hint1.clone();

    assert_eq!(hint1.key, hint2.key);
    assert_eq!(hint1.description, hint2.description);
}

// =============================================================================
// Priority: what a narrow bar keeps
// =============================================================================

/// The bar's one row at `width` columns.
fn bar_row(bar: &StatusBar, width: u16) -> String {
    let mut buffer = Buffer::new(width, 1);
    let mut ctx = RenderContext::new(&mut buffer, Rect::new(0, 0, width, 1));
    bar.render(&mut ctx);
    (0..width)
        .map(|x| buffer.get(x, 0).map(|c| c.symbol).unwrap_or(' '))
        .collect()
}

/// file (8 columns with its gap) + encoding (6) + position (13) = 27.
fn editor_bar() -> StatusBar {
    statusbar()
        .left(StatusSection::new("main.rs").priority(2))
        .left(StatusSection::new("utf-8"))
        .right(StatusSection::new("Ln 10, Col 5").priority(1))
}

/// #1643: the right group ends in the last column at every width, one
/// section or several, with or without a separator, with a wide glyph last;
/// the left and center groups do not move
#[test]
fn the_right_group_ends_at_the_last_column() {
    let one = statusbar().right_text("r");
    let several = statusbar().right_text("ab").right_text("cd");
    let separated = several.clone().separator('|');
    let wide = statusbar().right_text("x").right_text("한");
    for (width, bar, want) in [
        (1, &one, "r"),
        (2, &one, " r"),
        (20, &one, "                   r"),
        (5, &several, "ab cd"),
        (6, &several, " ab cd"),
        (12, &several, "       ab cd"),
        (12, &separated, "       ab|cd"),
    ] {
        assert_eq!(bar_row(bar, width), want, "{width} columns");
    }
    // A wide glyph last: its halves sit in the last two columns
    let mut buffer = Buffer::new(8, 1);
    wide.render(&mut RenderContext::new(&mut buffer, Rect::new(0, 0, 8, 1)));
    assert_eq!(buffer.get(6, 0).unwrap().symbol, '한');
    assert!(buffer.get(7, 0).unwrap().is_continuation());
    assert_eq!(buffer.get(4, 0).unwrap().symbol, 'x');
    assert_eq!(buffer.get(5, 0).unwrap().symbol, ' ');

    // In an area at an offset, it ends at the area's last column, not the
    // buffer's
    let mut buffer = Buffer::new(14, 2);
    several.render(&mut RenderContext::new(&mut buffer, Rect::new(2, 1, 10, 1)));
    let text: String = (0..14).map(|x| buffer.get(x, 1).unwrap().symbol).collect();
    assert_eq!(text, "       ab cd  ");

    // The left group keeps its columns beside a right group
    let all = statusbar().left_text("L").center_text("C").right_text("R");
    assert_eq!(bar_row(&all, 11), "L    C    R");
}

/// #1648: the center group is centered by the columns it draws, without a
/// gap after its last section; at an odd leftover the extra column is on
/// the right
#[test]
fn the_center_group_sits_in_the_middle() {
    let one = statusbar().center_text("C");
    let several = statusbar().center_text("ab").center_text("cd");
    let separated = several.clone().separator('|');
    let all = statusbar().left_text("L").center_text("C").right_text("R");
    for (width, bar, want) in [
        (1, &one, "C"),
        (2, &one, "C "),
        (3, &one, " C "),
        (10, &one, "    C     "),
        (11, &one, "     C     "),
        (5, &several, "ab cd"),
        (10, &several, "  ab cd   "),
        (11, &several, "   ab cd   "),
        (11, &separated, "   ab|cd   "),
        (10, &all, "L   C    R"),
        (11, &all, "L    C    R"),
    ] {
        assert_eq!(bar_row(bar, width), want, "{width} columns");
    }

    // A wide glyph: both halves count, and sit in the middle two columns
    let wide = statusbar().center_text("x").center_text("한");
    let mut buffer = Buffer::new(8, 1);
    wide.render(&mut RenderContext::new(&mut buffer, Rect::new(0, 0, 8, 1)));
    let cells: Vec<char> = (0..8).map(|x| buffer.get(x, 0).unwrap().symbol).collect();
    assert_eq!(&cells[..4], [' ', ' ', 'x', ' ']);
    assert_eq!(buffer.get(4, 0).unwrap().symbol, '한');
    assert!(buffer.get(5, 0).unwrap().is_continuation());
    assert_eq!(&cells[6..], [' ', ' ']);

    // In an area at an offset, the middle of the area, not of the buffer
    let mut buffer = Buffer::new(14, 2);
    one.render(&mut RenderContext::new(&mut buffer, Rect::new(3, 1, 11, 1)));
    let text: String = (0..14).map(|x| buffer.get(x, 1).unwrap().symbol).collect();
    assert_eq!(text, "        C     ");
}

/// The center group keeps one gap clear of the left and right groups:
/// a long left group pushes it right, a long right group pushes it left,
/// and where both cannot hold, the left group wins
#[test]
fn the_center_group_keeps_a_gap_beside_the_other_groups() {
    let long_left = statusbar()
        .left_text("abcdef")
        .center_text("C")
        .right_text("R");
    assert_eq!(bar_row(&long_left, 11), "abcdef C  R");
    let long_right = statusbar()
        .left_text("L")
        .center_text("C")
        .right_text("rrrrrr");
    assert_eq!(bar_row(&long_right, 11), "L  C rrrrrr");
    // Exactly enough columns: one gap between every two groups
    let both = statusbar()
        .left_text("abc")
        .center_text("C")
        .right_text("rrrr");
    assert_eq!(bar_row(&both, 10), "abc C rrrr");
    // Too few, with equal priorities: the center keeps the left gap and the
    // right group is drawn over it
    assert_eq!(bar_row(&both, 8), "abc rrrr");
    // No left group: the center may move to the first column
    let no_left = statusbar().center_text("C").right_text("rrrrrrr");
    assert_eq!(bar_row(&no_left, 9), "C rrrrrrr");
}

/// #1649: a bar whose sections fit with one gap between each two keeps
/// them all; one column fewer leaves out the least important one
#[test]
fn a_bar_that_fits_exactly_keeps_every_section() {
    let two = statusbar()
        .left(status_section("ab").priority(1))
        .right_text("cd");
    assert_eq!(bar_row(&two, 5), "ab cd");
    assert_eq!(bar_row(&two, 4), "ab  ");

    // Two sections in one group, with and without a separator
    let one_group = statusbar()
        .left(status_section("ab").priority(1))
        .left_text("cd");
    assert_eq!(bar_row(&one_group, 5), "ab cd");
    assert_eq!(bar_row(&one_group, 4), "ab  ");
    let separated = one_group.clone().separator('|');
    assert_eq!(bar_row(&separated, 5), "ab|cd");
    assert_eq!(bar_row(&separated, 4), "ab  ");

    // All three groups: the later of two equal priorities goes first
    let three = statusbar()
        .left(status_section("a").priority(1))
        .center_text("b")
        .right_text("c");
    assert_eq!(bar_row(&three, 5), "a b c");
    assert_eq!(bar_row(&three, 4), "a b ");
    assert_eq!(bar_row(&three, 2), "a ");

    // The editor bar: 7 + 1 + 5 + 1 + 12 = 26 columns
    assert_eq!(bar_row(&editor_bar(), 26), "main.rs utf-8 Ln 10, Col 5");
    assert_eq!(bar_row(&editor_bar(), 25), "main.rs      Ln 10, Col 5");

    // Wide glyphs count both columns
    let wide = statusbar()
        .left(status_section("한").priority(1))
        .right_text("글");
    let draw = |width: u16| {
        let mut buffer = Buffer::new(width, 1);
        wide.render(&mut RenderContext::new(
            &mut buffer,
            Rect::new(0, 0, width, 1),
        ));
        buffer
    };
    let b = draw(5);
    assert_eq!(b.get(0, 0).unwrap().symbol, '한');
    assert!(b.get(1, 0).unwrap().is_continuation());
    assert_eq!(b.get(2, 0).unwrap().symbol, ' ');
    assert_eq!(b.get(3, 0).unwrap().symbol, '글');
    assert!(b.get(4, 0).unwrap().is_continuation());
    let b = draw(4);
    assert_eq!(b.get(0, 0).unwrap().symbol, '한');
    assert!((2..4).all(|x| b.get(x, 0).unwrap().symbol == ' '));
}

#[test]
fn test_priority_wide_bar_shows_every_section() {
    let row = bar_row(&editor_bar(), 40);
    assert!(row.contains("main.rs") && row.contains("utf-8") && row.contains("Ln 10, Col 5"));
}

#[test]
fn test_priority_narrow_bar_hides_the_least_important_section() {
    // 22 columns: dropping "utf-8" (6) leaves 21, which fits
    let row = bar_row(&editor_bar(), 22);
    assert!(
        !row.contains("utf"),
        "the priority-0 section was kept: {row:?}"
    );
    assert!(row.starts_with("main.rs "), "{row:?}");
    assert!(row.ends_with(" Ln 10, Col 5"), "{row:?}");
}

#[test]
fn test_priority_hides_more_sections_until_the_rest_fit() {
    // 10 columns: only the file name (priority 2) fits
    let row = bar_row(&editor_bar(), 10);
    assert_eq!(row, "main.rs   ");
}

#[test]
fn test_priority_ties_hide_the_later_section_first() {
    let bar = statusbar()
        .left(StatusSection::new("keep").priority(1))
        .left(StatusSection::new("first"))
        .right(StatusSection::new("second"));
    // 5 + 6 + 7 = 18 needed; 12 columns fit "keep" and one more
    let row = bar_row(&bar, 12);
    assert!(row.contains("first"), "{row:?}");
    assert!(!row.contains("second"), "{row:?}");
}

#[test]
fn test_priority_equal_priorities_hide_nothing() {
    // With no priorities set, a narrow bar draws every section as before
    let bar = statusbar()
        .left(StatusSection::new("aaaaaaaaaa"))
        .right(StatusSection::new("bbbbbbbbbb"));
    let row = bar_row(&bar, 15);
    assert!(row.contains("bbbbbbbbbb"), "{row:?}");
    assert!(row.starts_with("aaaa"), "{row:?}");
}

/// A section keeps a wide glyph's colors and bold on its right half: it
/// wrote a continuation with only the background (#1609)
#[test]
fn a_section_styles_both_halves_of_a_wide_glyph() {
    use crate::wide_glyphs::{assert_wide_glyphs_keep_their_style, draw_at_offset, glyph};
    let (fg, bg) = (Color::rgb(1, 2, 3), Color::rgb(4, 5, 6));
    // The right section ends in the area's last column (#1643)
    let bar = StatusBar::new()
        .left(status_section("가나").fg(fg).bg(bg).bold())
        .right(status_section("다").fg(fg).bg(bg));
    let b = draw_at_offset(&bar, 12, 1);
    let glyphs = assert_wide_glyphs_keep_their_style(&b);
    for ch in ['가', '나'] {
        let (_, _, cell) = glyph(&glyphs, ch);
        assert_eq!(
            (cell.fg, cell.bg, cell.modifier),
            (Some(fg), Some(bg), Modifier::BOLD),
            "{ch}"
        );
    }
    let (x, _, cell) = glyph(&glyphs, '다');
    assert_eq!(x, 12);
    assert_eq!((cell.fg, cell.bg), (Some(fg), Some(bg)));
}
