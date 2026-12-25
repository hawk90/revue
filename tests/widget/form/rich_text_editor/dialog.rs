//! Tests for the RichTextEditor link/image dialog, observed through render()

use revue::layout::Rect;
use revue::render::Buffer;
use revue::style::Color;
use revue::widget::{RenderContext, RichTextEditor, View};

#[test]
fn test_render_dialog_none_no_render() {
    let editor = RichTextEditor::new();
    let mut buffer = Buffer::new(80, 24);
    let area = Rect::new(0, 0, 80, 24);
    let mut ctx = RenderContext::new(&mut buffer, area);

    editor.render(&mut ctx);

    // Only the middle of the area, where a dialog would be
    let center_x = 40;
    let center_y = 12;
    let cell = buffer.get(center_x, center_y).unwrap();
    assert_eq!(cell.symbol, ' ');
}

#[test]
fn test_render_dialog_insert_link_shows_dialog() {
    let mut editor = RichTextEditor::new();
    editor.open_link_dialog();
    let mut buffer = Buffer::new(80, 24);
    let area = Rect::new(0, 0, 80, 24);
    let mut ctx = RenderContext::new(&mut buffer, area);

    editor.render(&mut ctx);

    let dialog_width = 40;
    let dialog_height = 7;
    let dialog_x = (80 - dialog_width) / 2;
    let dialog_y = (24 - dialog_height) / 2;

    let cell = buffer.get(dialog_x, dialog_y).unwrap();
    assert_eq!(cell.symbol, '┌');

    let cell = buffer.get(dialog_x + dialog_width - 1, dialog_y).unwrap();
    assert_eq!(cell.symbol, '┐');
}

#[test]
fn test_render_dialog_insert_image_shows_dialog() {
    let mut editor = RichTextEditor::new();
    editor.open_image_dialog();
    let mut buffer = Buffer::new(80, 24);
    let area = Rect::new(0, 0, 80, 24);
    let mut ctx = RenderContext::new(&mut buffer, area);

    editor.render(&mut ctx);

    let dialog_width = 40;
    let dialog_height = 7;
    let dialog_x = (80 - dialog_width) / 2;
    let dialog_y = (24 - dialog_height) / 2;

    let cell = buffer.get(dialog_x, dialog_y + dialog_height - 1).unwrap();
    assert_eq!(cell.symbol, '└');
}

#[test]
fn test_render_dialog_insert_link_title() {
    let mut editor = RichTextEditor::new();
    editor.open_link_dialog();
    let mut buffer = Buffer::new(80, 24);
    let area = Rect::new(0, 0, 80, 24);
    let mut ctx = RenderContext::new(&mut buffer, area);

    editor.render(&mut ctx);

    let dialog_width = 40;
    let dialog_height = 7;
    let dialog_x = (80 - dialog_width) / 2;
    let dialog_y = (24 - dialog_height) / 2;
    let title = "Insert Link";
    let title_x = dialog_x + (dialog_width - title.len() as u16) / 2;

    let cell = buffer.get(title_x, dialog_y + 1).unwrap();
    assert_eq!(cell.symbol, 'I');

    let cell = buffer
        .get(title_x + title.len() as u16 - 1, dialog_y + 1)
        .unwrap();
    assert_eq!(cell.symbol, 'k');
}

#[test]
fn test_render_dialog_insert_image_title() {
    let mut editor = RichTextEditor::new();
    editor.open_image_dialog();
    let mut buffer = Buffer::new(80, 24);
    let area = Rect::new(0, 0, 80, 24);
    let mut ctx = RenderContext::new(&mut buffer, area);

    editor.render(&mut ctx);

    let dialog_width = 40;
    let dialog_height = 7;
    let dialog_x = (80 - dialog_width) / 2;
    let dialog_y = (24 - dialog_height) / 2;
    let title = "Insert Image";
    let title_x = dialog_x + (dialog_width - title.len() as u16) / 2;

    let cell = buffer.get(title_x, dialog_y + 1).unwrap();
    assert_eq!(cell.symbol, 'I');
}

#[test]
fn test_render_dialog_insert_link_field_0_selected() {
    let mut editor = RichTextEditor::new();
    editor.open_link_dialog();
    let mut buffer = Buffer::new(80, 24);
    let area = Rect::new(0, 0, 80, 24);
    let mut ctx = RenderContext::new(&mut buffer, area);

    editor.render(&mut ctx);

    let dialog_width = 40;
    let dialog_height = 7;
    let dialog_x = (80 - dialog_width) / 2;
    let dialog_y = (24 - dialog_height) / 2;

    // The active field shows its background while empty, across its width,
    // so it marks where typing goes (#1077); the other keeps the dialog's
    for x in dialog_x + 8..dialog_x + 8 + 30 {
        assert_eq!(
            buffer.get(x, dialog_y + 3).unwrap().bg,
            Some(Color::rgb(69, 71, 90)),
            "x={x}"
        );
    }
    let cell = buffer.get(dialog_x + 8, dialog_y + 4).unwrap();
    assert_eq!(cell.bg, Some(Color::rgb(49, 50, 68)));
}

#[test]
fn test_render_dialog_insert_link_text_field_label() {
    let mut editor = RichTextEditor::new();
    editor.open_link_dialog();
    let mut buffer = Buffer::new(80, 24);
    let area = Rect::new(0, 0, 80, 24);
    let mut ctx = RenderContext::new(&mut buffer, area);

    editor.render(&mut ctx);

    let dialog_width = 40;
    let dialog_height = 7;
    let dialog_x = (80 - dialog_width) / 2;
    let dialog_y = (24 - dialog_height) / 2;

    let cell = buffer.get(dialog_x + 2, dialog_y + 3).unwrap();
    assert_eq!(cell.symbol, 'T');
}

#[test]
fn test_render_dialog_insert_link_url_field_label() {
    let mut editor = RichTextEditor::new();
    editor.open_link_dialog();
    let mut buffer = Buffer::new(80, 24);
    let area = Rect::new(0, 0, 80, 24);
    let mut ctx = RenderContext::new(&mut buffer, area);

    editor.render(&mut ctx);

    let dialog_width = 40;
    let dialog_height = 7;
    let dialog_x = (80 - dialog_width) / 2;
    let dialog_y = (24 - dialog_height) / 2;

    let cell = buffer.get(dialog_x + 2, dialog_y + 4).unwrap();
    assert_eq!(cell.symbol, 'U');
}

#[test]
fn test_render_dialog_insert_image_alt_field_label() {
    let mut editor = RichTextEditor::new();
    editor.open_image_dialog();
    let mut buffer = Buffer::new(80, 24);
    let area = Rect::new(0, 0, 80, 24);
    let mut ctx = RenderContext::new(&mut buffer, area);

    editor.render(&mut ctx);

    let dialog_width = 40;
    let dialog_height = 7;
    let dialog_x = (80 - dialog_width) / 2;
    let dialog_y = (24 - dialog_height) / 2;

    let cell = buffer.get(dialog_x + 2, dialog_y + 3).unwrap();
    assert_eq!(cell.symbol, 'A');
}

#[test]
fn test_render_dialog_insert_image_src_field_label() {
    let mut editor = RichTextEditor::new();
    editor.open_image_dialog();
    let mut buffer = Buffer::new(80, 24);
    let area = Rect::new(0, 0, 80, 24);
    let mut ctx = RenderContext::new(&mut buffer, area);

    editor.render(&mut ctx);

    let dialog_width = 40;
    let dialog_height = 7;
    let dialog_x = (80 - dialog_width) / 2;
    let dialog_y = (24 - dialog_height) / 2;

    let cell = buffer.get(dialog_x + 2, dialog_y + 4).unwrap();
    assert_eq!(cell.symbol, 'S');
}

#[test]
fn test_render_dialog_small_area_width_limit() {
    let mut editor = RichTextEditor::new();
    editor.open_link_dialog();
    let mut buffer = Buffer::new(50, 24);
    let area = Rect::new(0, 0, 50, 24);
    let mut ctx = RenderContext::new(&mut buffer, area);

    // The dialog takes at most the width minus 4: min(40, 50 - 4) = 40
    editor.render(&mut ctx);

    let dialog_width = 40;
    let dialog_x = (50 - dialog_width) / 2;
    let dialog_y = (24 - 7) / 2;

    let cell = buffer.get(dialog_x, dialog_y).unwrap();
    assert_eq!(cell.symbol, '┌');
}

#[test]
fn test_render_dialog_very_small_area() {
    let mut editor = RichTextEditor::new();
    editor.open_link_dialog();
    let mut buffer = Buffer::new(20, 20);
    let area = Rect::new(0, 0, 20, 20);
    let mut ctx = RenderContext::new(&mut buffer, area);

    editor.render(&mut ctx);

    // The dialog is min(40, 20 - 4) = 16 wide
    let dialog_width = 16;
    let dialog_x = (20 - dialog_width) / 2;
    let dialog_y = (20 - 7) / 2;

    let cell = buffer.get(dialog_x, dialog_y).unwrap();
    assert_eq!(cell.symbol, '┌');
}

#[test]
fn test_render_dialog_minimal_area() {
    let mut editor = RichTextEditor::new();
    editor.open_link_dialog();
    let mut buffer = Buffer::new(44, 10);
    let area = Rect::new(0, 0, 44, 10);
    let mut ctx = RenderContext::new(&mut buffer, area);

    editor.render(&mut ctx);

    let cell = buffer.get(2, 1).unwrap();
    assert_eq!(cell.symbol, '┌');
}

#[test]
fn test_render_dialog_with_content() {
    let mut editor = RichTextEditor::new().content("Test Content");
    let mut buffer = Buffer::new(80, 24);
    let area = Rect::new(0, 0, 80, 24);
    let mut ctx = RenderContext::new(&mut buffer, area);
    editor.open_link_dialog();

    editor.render(&mut ctx);

    let dialog_width = 40;
    let dialog_height = 7;
    let dialog_x = (80 - dialog_width) / 2;
    let dialog_y = (24 - dialog_height) / 2;

    let cell = buffer.get(dialog_x, dialog_y).unwrap();
    assert_eq!(cell.symbol, '┌');
}

#[test]
fn test_render_dialog_background_color() {
    let mut editor = RichTextEditor::new();
    let mut buffer = Buffer::new(80, 24);
    let area = Rect::new(0, 0, 80, 24);
    let mut ctx = RenderContext::new(&mut buffer, area);
    editor.open_link_dialog();

    editor.render(&mut ctx);

    let dialog_width = 40;
    let dialog_height = 7;
    let dialog_x = (80 - dialog_width) / 2;
    let dialog_y = (24 - dialog_height) / 2;

    let cell = buffer.get(dialog_x + 1, dialog_y + 1).unwrap();
    assert_eq!(cell.bg, Some(Color::rgb(49, 50, 68)));
}

#[test]
fn test_render_dialog_foreground_color() {
    let mut editor = RichTextEditor::new();
    let mut buffer = Buffer::new(80, 24);
    let area = Rect::new(0, 0, 80, 24);
    let mut ctx = RenderContext::new(&mut buffer, area);
    editor.open_link_dialog();

    editor.render(&mut ctx);

    let dialog_width = 40;
    let dialog_height = 7;
    let dialog_x = (80 - dialog_width) / 2;
    let dialog_y = (24 - dialog_height) / 2;

    let cell = buffer.get(dialog_x, dialog_y).unwrap();
    assert_eq!(cell.fg, Some(Color::rgb(205, 214, 244)));
}

#[test]
fn test_render_dialog_border_characters() {
    let mut editor = RichTextEditor::new();
    let mut buffer = Buffer::new(80, 24);
    let area = Rect::new(0, 0, 80, 24);
    let mut ctx = RenderContext::new(&mut buffer, area);
    editor.open_link_dialog();

    editor.render(&mut ctx);

    let dialog_width = 40;
    let dialog_height = 7;
    let dialog_x = (80 - dialog_width) / 2;
    let dialog_y = (24 - dialog_height) / 2;

    // Top border
    assert_eq!(buffer.get(dialog_x, dialog_y).unwrap().symbol, '┌');
    assert_eq!(
        buffer
            .get(dialog_x + dialog_width - 1, dialog_y)
            .unwrap()
            .symbol,
        '┐'
    );

    // Bottom border
    assert_eq!(
        buffer
            .get(dialog_x, dialog_y + dialog_height - 1)
            .unwrap()
            .symbol,
        '└'
    );
    assert_eq!(
        buffer
            .get(dialog_x + dialog_width - 1, dialog_y + dialog_height - 1)
            .unwrap()
            .symbol,
        '┘'
    );

    // Side borders
    assert_eq!(buffer.get(dialog_x, dialog_y + 1).unwrap().symbol, '│');
    assert_eq!(
        buffer
            .get(dialog_x + dialog_width - 1, dialog_y + 1)
            .unwrap()
            .symbol,
        '│'
    );
}

#[test]
fn test_render_dialog_horizontal_border() {
    let mut editor = RichTextEditor::new();
    let mut buffer = Buffer::new(80, 24);
    let area = Rect::new(0, 0, 80, 24);
    let mut ctx = RenderContext::new(&mut buffer, area);
    editor.open_link_dialog();

    editor.render(&mut ctx);

    let dialog_width = 40;
    let dialog_height = 7;
    let dialog_x = (80 - dialog_width) / 2;
    let dialog_y = (24 - dialog_height) / 2;

    assert_eq!(buffer.get(dialog_x + 1, dialog_y).unwrap().symbol, '─');
    assert_eq!(
        buffer
            .get(dialog_x + dialog_width - 2, dialog_y)
            .unwrap()
            .symbol,
        '─'
    );
    assert_eq!(
        buffer
            .get(dialog_x + 1, dialog_y + dialog_height - 1)
            .unwrap()
            .symbol,
        '─'
    );
}

// #1077: the dialog's text stays inside its border; an empty field shows

fn screen_1077(editor: &RichTextEditor, w: u16, h: u16) -> Buffer {
    let mut buffer = Buffer::new(w, h);
    let mut ctx = RenderContext::new(&mut buffer, Rect::new(0, 0, w, h));
    editor.render(&mut ctx);
    buffer
}

#[test]
fn dialog_labels_stay_in_the_box() {
    let mut editor = RichTextEditor::new();
    editor.open_link_dialog();
    let buffer = screen_1077(&editor, 8, 9);
    // The box is columns 2 to 5; nothing of it right of column 5
    for y in 1..9 {
        for x in [6u16, 7] {
            assert_eq!(buffer.get(x, y).unwrap().symbol, ' ', "({x},{y})");
        }
    }
}

#[test]
fn dialog_title_keeps_the_border() {
    let mut editor = RichTextEditor::new();
    editor.open_link_dialog();
    let buffer = screen_1077(&editor, 10, 9);
    assert_eq!(buffer.get(2, 2).unwrap().symbol, '│');
}

#[test]
fn empty_active_field_is_shown() {
    let mut editor = RichTextEditor::new();
    editor.open_link_dialog();
    let buffer = screen_1077(&editor, 60, 20);
    assert_eq!(buffer.get(18, 9).unwrap().bg, Some(Color::rgb(69, 71, 90)));
}

/// The image dialog keeps its labels inside a narrow box too (#1077)
#[test]
fn image_dialog_labels_stay_in_the_box() {
    let mut editor = RichTextEditor::new();
    editor.open_image_dialog();
    let buffer = screen_1077(&editor, 8, 9);
    for y in 1..9 {
        for x in [0u16, 1, 6, 7] {
            assert_eq!(buffer.get(x, y).unwrap().symbol, ' ', "({x},{y})");
        }
    }
}
