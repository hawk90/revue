//! MenuBar and ContextMenu on the screen: placement, the stylesheet, item
//! states, clipping, and keys that only an open menu takes

use std::cell::RefCell;
use std::rc::Rc;

use revue::event::Key;
use revue::layout::Rect;
use revue::render::Buffer;
use revue::style::{Color, Style, VisualStyle};
use revue::widget::theme::{DARK_BG, LIGHT_GRAY};
use revue::widget::traits::{RenderContext, View, DISABLED_FG};
use revue::widget::{ContextMenu, Menu, MenuBar, MenuItem};

use super::{render, row};
use crate::traits::placement::{assert_same_when_offset, assert_zero_areas_draw_nothing};

const SELECTED_BG: Color = Color::rgb(60, 100, 180);

/// A menu built on demand, so the placement checks (which need `Clone`) can
/// take MenuBar and ContextMenu, whose items hold boxed callbacks
#[derive(Clone)]
struct Built(fn() -> Box<dyn View>);

impl View for Built {
    fn render(&self, ctx: &mut RenderContext) {
        (self.0)().render(ctx)
    }
    fn measure(&self, max_width: u16, max_height: u16) -> Option<(u16, u16)> {
        (self.0)().measure(max_width, max_height)
    }
    fn fills(&self) -> revue::widget::Fill {
        (self.0)().fills()
    }
}

fn file_edit() -> MenuBar {
    MenuBar::new()
        .menu(
            Menu::new("File")
                .item(MenuItem::new("New").shortcut("Ctrl+N"))
                .separator()
                .item(MenuItem::new("Quit").disabled(true)),
        )
        .menu(
            Menu::new("편집")
                .item(MenuItem::new("Wrap").checked(true))
                .item(MenuItem::new("More").submenu(vec![MenuItem::new("x")])),
        )
}

#[test]
fn test_menu_zero_areas_and_offset() {
    let menus: [fn() -> Box<dyn View>; 4] = [
        || Box::new(file_edit()),
        || {
            let mut bar = file_edit();
            bar.open_menu(1);
            Box::new(bar)
        },
        || {
            let mut m = ContextMenu::new()
                .item(MenuItem::new("Cut"))
                .item(MenuItem::new("붙여넣기"));
            m.show(2, 1);
            Box::new(m)
        },
        // Shown past the area: moved inside it
        || {
            let mut m = ContextMenu::new().item(MenuItem::new("Cut"));
            m.show(40, 40);
            Box::new(m)
        },
    ];
    for make in menus {
        assert_zero_areas_draw_nothing(&Built(make));
        assert_same_when_offset(Built(make), 16, 8);
    }
}

fn styled(view: &dyn View, width: u16, height: u16) -> Buffer {
    let style = Style {
        visual: VisualStyle {
            color: Color::GREEN,
            ..VisualStyle::default()
        },
        ..Default::default()
    };
    let mut buffer = Buffer::new(width, height);
    let mut ctx = RenderContext::with_style(&mut buffer, Rect::new(0, 0, width, height), &style);
    view.render(&mut ctx);
    buffer
}

#[test]
fn test_menu_bar_dropdown_takes_the_stylesheet_color() {
    let mut bar = file_edit();
    bar.open_menu(0);
    bar.next_item(); // skips the separator to the disabled "Quit"
    let b = styled(&bar, 30, 6);
    let fg = |x: u16, y: u16| b.get(x, y).unwrap().fg;
    // Unselected title, frame, separator joints and the plain "New" row
    assert_eq!(fg(6, 0), Some(Color::GREEN));
    assert_eq!(fg(0, 1), Some(Color::GREEN));
    assert_eq!(fg(0, 3), Some(Color::GREEN));
    assert_eq!(fg(2, 2), Some(Color::GREEN));
    // The selected title keeps its highlight; disabled, shortcut and
    // separator line keep their own colors
    assert_eq!(fg(1, 0), Some(Color::WHITE));
    assert_eq!(fg(2, 4), Some(DISABLED_FG));
    assert_eq!(b.get(2, 4).unwrap().bg, Some(SELECTED_BG));
    assert_eq!(fg(7, 2), Some(LIGHT_GRAY));
    assert_eq!(fg(3, 3), Some(DISABLED_FG));

    // A builder color outranks the stylesheet
    let b = styled(&file_edit().fg(Color::YELLOW), 30, 1);
    assert_eq!(b.get(6, 0).unwrap().fg, Some(Color::YELLOW));
}

#[test]
fn test_context_menu_takes_the_stylesheet_color() {
    let mut m = ContextMenu::new()
        .item(MenuItem::new("Cut"))
        .item(MenuItem::new("Copy"));
    m.show(0, 0);
    let b = styled(&m, 10, 5);
    // Frame and the unselected row take the stylesheet; the selected keeps
    // its highlight
    assert_eq!(b.get(0, 0).unwrap().fg, Some(Color::GREEN));
    assert_eq!(b.get(2, 2).unwrap().fg, Some(Color::GREEN));
    assert_eq!(b.get(2, 1).unwrap().fg, Some(Color::WHITE));
    assert_eq!(b.get(2, 1).unwrap().bg, Some(SELECTED_BG));
    assert_eq!(b.get(2, 2).unwrap().bg, Some(DARK_BG));
}

/// Each cell's background as a letter: `c` for `css`, `s` for the selected
/// highlight, `.` for none, `?` for anything else
fn bg_map(buffer: &Buffer, css: Color) -> Vec<String> {
    (0..buffer.height())
        .map(|y| {
            (0..buffer.width())
                .map(|x| match buffer.get(x, y).unwrap().bg {
                    Some(c) if c == css => 'c',
                    Some(SELECTED_BG) => 's',
                    None => '.',
                    Some(_) => '?',
                })
                .collect()
        })
        .collect()
}

/// `view` drawn over a stylesheet that sets only the background
fn on_background(view: &dyn View, bg: Color, width: u16, height: u16) -> Buffer {
    let style = Style {
        visual: VisualStyle {
            background: bg,
            ..VisualStyle::default()
        },
        ..Default::default()
    };
    let mut buffer = Buffer::new(width, height);
    let mut ctx = RenderContext::with_style(&mut buffer, Rect::new(0, 0, width, height), &style);
    view.render(&mut ctx);
    buffer
}

#[test]
fn test_menu_bar_and_dropdown_take_the_stylesheet_background() {
    // The bar, the unselected title, the dropdown's frame and its plain rows
    // take the stylesheet's background; the selected title and row keep the
    // highlight (#1636)
    let open = || {
        let mut bar = file_edit();
        bar.open_menu(0);
        bar
    };
    let want = [
        "sssssscccccccccccccc",
        "ccccccccccccccc.....",
        "csssssssssssssc.....",
        "ccccccccccccccc.....",
        "ccccccccccccccc.....",
        "ccccccccccccccc.....",
    ];
    let b = on_background(&open(), Color::GREEN, 20, 6);
    assert_eq!(row(&b, 0), " File  편집         ");
    assert_eq!(row(&b, 5), "└─────────────┘     ");
    assert_eq!(bg_map(&b, Color::GREEN), want);
    // A background set on the bar wins over the stylesheet, and with
    // neither the bar keeps its own
    let b = on_background(&open().bg(Color::YELLOW), Color::GREEN, 20, 6);
    assert_eq!(bg_map(&b, Color::YELLOW), want);
    assert_eq!(bg_map(&render(&open(), 20, 6), DARK_BG), want);
}

#[test]
fn test_context_menu_takes_the_stylesheet_background() {
    let mut m = ContextMenu::new()
        .item(MenuItem::new("Cut"))
        .item(MenuItem::new("Copy"));
    m.show(1, 0);
    let want = [
        ".cccccccc...",
        ".cssssssc...",
        ".cccccccc...",
        ".cccccccc...",
    ];
    let b = on_background(&m, Color::GREEN, 12, 4);
    assert_eq!(row(&b, 2), " │ Copy │   ");
    assert_eq!(bg_map(&b, Color::GREEN), want);
    assert_eq!(bg_map(&render(&m, 12, 4), DARK_BG), want);
}

#[test]
fn test_menu_bar_item_states_on_screen() {
    let mut bar = MenuBar::new().menu(
        Menu::new("View")
            .item(MenuItem::new("A long label here"))
            .item(MenuItem::new("Wrap").checked(true))
            .item(MenuItem::new("Ruler").checked(false))
            .item(MenuItem::new("Off").disabled(true))
            .item(MenuItem::new("More").submenu(vec![MenuItem::new("x")]))
            .item(MenuItem::new("Go").shortcut("F5")),
    );
    bar.open_menu(0);
    let b = render(&bar, 24, 9);
    // 23 columns: the long label, the check mark's two columns (#884),
    // padding and borders
    assert_eq!(row(&b, 1), format!("┌{}┐ ", "─".repeat(21)));
    assert_eq!(row(&b, 3), format!("│ ✓ Wrap{}│ ", " ".repeat(14)));
    assert_eq!(row(&b, 4), format!("│   Ruler{}│ ", " ".repeat(13)));
    assert_eq!(row(&b, 6), format!("│ More{}▶│ ", " ".repeat(15)));
    assert_eq!(row(&b, 7), format!("│ Go{}F5 │ ", " ".repeat(15)));
    assert_eq!(row(&b, 8), format!("└{}┘ ", "─".repeat(21)));
    // The disabled row is dim, the shortcut has its own color
    assert_eq!(b.get(2, 5).unwrap().fg, Some(DISABLED_FG));
    assert_eq!(b.get(19, 7).unwrap().fg, Some(LIGHT_GRAY));
    // The first row is selected across the inside of the box
    assert_eq!(b.get(1, 2).unwrap().bg, Some(SELECTED_BG));
    assert_eq!(b.get(21, 2).unwrap().bg, Some(SELECTED_BG));
    assert_eq!(b.get(22, 2).unwrap().bg, Some(DARK_BG));
}

#[test]
fn test_menu_bar_dropdown_sits_under_its_title() {
    // " 파일 " is 6 columns and " Edit " 6: the third menu starts at 12
    let mut bar = MenuBar::new()
        .menu(Menu::new("파일"))
        .menu(Menu::new("Edit"))
        .menu(Menu::new("Go").item(MenuItem::new("Up")));
    bar.open_menu(2);
    let b = render(&bar, 24, 4);
    assert_eq!(row(&b, 0).trim_end(), " 파일  Edit  Go");
    assert_eq!(row(&b, 1), format!("{}┌────┐      ", " ".repeat(12)));
    assert_eq!(row(&b, 2), format!("{}│ Up │      ", " ".repeat(12)));
    assert_eq!(b.get(13, 0).unwrap().bg, Some(SELECTED_BG));
    assert_eq!(b.get(11, 0).unwrap().bg, Some(DARK_BG));
}

#[test]
fn test_menu_bar_dropdown_clipped_to_the_area() {
    // Taller and wider than the area: the box ends at the bottom row with
    // as many items as fit, and is narrowed to the area, moved left from
    // under its title to fit, as ContextMenu does (#1050)
    let mut bar = MenuBar::new().menu(Menu::new("A")).menu(
        Menu::new("B").items(
            (0..20)
                .map(|i| MenuItem::new(format!("Item {i}")))
                .collect(),
        ),
    );
    bar.open_menu(1);
    let b = render(&bar, 9, 5);
    assert_eq!(row(&b, 1), "┌───────┐");
    assert_eq!(row(&b, 2), "│ Item  │");
    assert_eq!(row(&b, 3), "│ Item  │");
    assert_eq!(row(&b, 4), "└───────┘");
}

#[test]
fn test_menu_bar_open_empty_menu_draws_no_dropdown() {
    let mut bar = MenuBar::new().menu(Menu::new("A"));
    bar.open_menu(0);
    assert!(bar.is_open());
    let b = render(&bar, 6, 3);
    assert_eq!(row(&b, 1), "      ");
    assert_eq!(row(&b, 2), "      ");
    // One row: no room for the dropdown
    let mut bar = MenuBar::new().menu(Menu::new("A").item(MenuItem::new("a")));
    bar.open_menu(0);
    assert_eq!(row(&render(&bar, 6, 1), 0), " A    ");
}

#[test]
fn test_context_menu_kept_inside_the_area() {
    let make = |x, y| {
        let mut m = ContextMenu::new()
            .item(MenuItem::new("Cut"))
            .item(MenuItem::new("Copy"));
        m.show(x, y);
        m
    };
    // 8x4 box: inside at (3, 2), moved to the corner from past the edge
    let b = render(&make(3, 2), 12, 7);
    assert_eq!(row(&b, 2), "   ┌──────┐ ");
    assert_eq!(row(&b, 5), "   └──────┘ ");
    let b = render(&make(200, 200), 12, 7);
    assert_eq!(row(&b, 3), "    ┌──────┐");
    assert_eq!(row(&b, 6), "    └──────┘");
    // Wider than the area: narrowed to it from the left edge, keeping its
    // right border; the labels are cut inside it
    let b = render(&make(5, 0), 6, 4);
    assert_eq!(row(&b, 0), "┌────┐");
    assert_eq!(row(&b, 1), "│ Cu │");
}

#[test]
fn test_context_menu_hidden_after_choosing_draws_nothing() {
    let log = Rc::new(RefCell::new(Vec::new()));
    let l = log.clone();
    let mut m = ContextMenu::new()
        .item(MenuItem::new("Cut"))
        .item(MenuItem::new("Copy").on_select(move || l.borrow_mut().push("copy")));
    m.show(0, 0);
    assert!(m.handle_key(&Key::Char('j')));
    assert!(m.handle_key(&Key::Char(' ')));
    assert_eq!(*log.borrow(), ["copy"]);
    assert!(!m.is_visible());
    assert!((0..4).all(|y| row(&render(&m, 10, 4), y).trim().is_empty()));
    // Hidden: keys pass through
    assert!(!m.handle_key(&Key::Enter));
    assert!(!m.handle_key(&Key::Escape));
    // Shown again: the selection starts over
    m.show(0, 0);
    assert_eq!(render(&m, 10, 4).get(2, 1).unwrap().bg, Some(SELECTED_BG));
}

#[test]
fn test_menu_bar_item_keys_only_when_open() {
    let mut bar = file_edit();
    for key in [
        Key::Up,
        Key::Down,
        Key::Char('j'),
        Key::Char('k'),
        Key::Escape,
    ] {
        assert!(!bar.handle_key(&key), "{key:?}");
        assert!(!bar.is_open());
    }
    // Left and Right move between titles even when closed
    assert!(bar.handle_key(&Key::Right));
    let b = render(&bar, 16, 1);
    assert_eq!(b.get(7, 0).unwrap().bg, Some(SELECTED_BG));
    assert_eq!(b.get(1, 0).unwrap().bg, Some(DARK_BG));
    // Moving while open opens the next menu at its first item
    assert!(bar.handle_key(&Key::Enter));
    assert!(bar.handle_key(&Key::Down));
    assert!(bar.handle_key(&Key::Left));
    assert!(bar.is_open());
    let b = render(&bar, 16, 6);
    assert_eq!(b.get(2, 2).unwrap().bg, Some(SELECTED_BG));
}

#[test]
fn test_menu_bar_disabled_item_is_not_chosen() {
    let log = Rc::new(RefCell::new(Vec::new()));
    let l = log.clone();
    let mut bar = MenuBar::new().menu(
        Menu::new("A").item(
            MenuItem::new("Off")
                .disabled(true)
                .on_select(move || l.borrow_mut().push("off")),
        ),
    );
    bar.open_menu(0);
    assert!(!bar.handle_key(&Key::Enter));
    assert!(!bar.execute_selected());
    assert!(bar.is_open());
    assert!(log.borrow().is_empty());
}

#[test]
fn test_menu_bar_separators_skipped_both_ways() {
    let mut bar = MenuBar::new().menu(
        Menu::new("A")
            .item(MenuItem::new("a"))
            .separator()
            .separator()
            .item(MenuItem::new("b")),
    );
    bar.open_menu(0);
    let selected_row = |bar: &MenuBar| {
        let b = render(bar, 10, 7);
        (2..6).find(|&y| b.get(2, y).unwrap().bg == Some(SELECTED_BG))
    };
    bar.next_item();
    assert_eq!(selected_row(&bar), Some(5));
    bar.next_item();
    assert_eq!(selected_row(&bar), Some(2));
    bar.prev_item();
    assert_eq!(selected_row(&bar), Some(5));
    bar.prev_item();
    assert_eq!(selected_row(&bar), Some(2));
}

#[test]
fn test_menu_bar_execute_after_close_does_nothing() {
    let log = Rc::new(RefCell::new(Vec::new()));
    let l = log.clone();
    let mut bar = MenuBar::new()
        .menu(Menu::new("A").item(MenuItem::new("a").on_select(move || l.borrow_mut().push("a"))));
    bar.open_menu(0);
    bar.close();
    // Closing drops the selected item, so nothing is left to run
    assert!(!bar.execute_selected());
    assert!(log.borrow().is_empty());
}

#[test]
fn test_menu_bar_separator_only_menu_takes_the_fallback_width() {
    // Separators have no width of their own; with nothing else the
    // dropdown falls back to 10 columns
    let mut bar = MenuBar::new().menu(Menu::new("A").separator());
    bar.open_menu(0);
    let b = render(&bar, 14, 4);
    assert_eq!(row(&b, 1), format!("┌{}┐    ", "─".repeat(8)));
    assert_eq!(row(&b, 2), format!("├{}┤    ", "─".repeat(8)));
}

// A dropdown cut to one or two columns has no column inside its border
// (#1050)

#[test]
fn test_menu_bar_one_column_area_draws() {
    let mut bar = MenuBar::new().menu(Menu::new("F").item(MenuItem::new("Undo")));
    bar.open_menu(0);
    let buffer = render(&bar, 1, 4);
    assert_eq!(buffer.get(0, 1).unwrap().symbol, '┌');
}

#[test]
fn test_menu_bar_two_column_dropdown_keeps_its_border() {
    let mut bar = MenuBar::new()
        .menu(Menu::new("F").item(MenuItem::new("More").submenu(vec![MenuItem::new("A")])));
    bar.open_menu(0);
    let buffer = render(&bar, 2, 4);
    assert_eq!(row(&buffer, 2), "││");
}

// ── #1050 and #1051: one list for both menus ────────────────────────────

#[test]
fn test_menu_bar_cut_dropdown_keeps_the_shortcut_inside() {
    // The "Edit" dropdown needs 20 columns: in a 10-column bar it is
    // narrowed to the bar and moved to its left edge, and the shortcut stays
    // inside the border, cut, with the label left out before it
    let mut bar = MenuBar::new()
        .menu(Menu::new("File"))
        .menu(Menu::new("Edit").item(MenuItem::new("Undo").shortcut("Ctrl+Shift+Z")));
    bar.open_menu(1);
    let b = render(&bar, 10, 4);
    assert_eq!(row(&b, 1), "┌────────┐");
    assert_eq!(row(&b, 2), "│ Ctrl+S │");
    assert_eq!(row(&b, 3), "└────────┘");
}

#[test]
fn test_menu_bar_open_skips_a_leading_separator() {
    let mut bar = MenuBar::new().menu(Menu::new("F").separator().item(MenuItem::new("A")));
    bar.open_menu(0);
    let b = render(&bar, 10, 5);
    // Row 2 is the separator, row 3 the item: the item is selected
    assert_eq!(b.get(2, 3).unwrap().bg, Some(SELECTED_BG));
    assert!(bar.handle_key(&Key::Enter));
    // A menu of separators only has nothing selected, and Enter does nothing
    let mut bar = MenuBar::new().menu(Menu::new("F").separator().separator());
    bar.open_menu(0);
    bar.handle_key(&Key::Down);
    let b = render(&bar, 12, 5);
    assert!((0..12).all(|x| (2..4).all(|y| b.get(x, y).unwrap().bg != Some(SELECTED_BG))));
    assert!(!bar.handle_key(&Key::Enter));
}

#[test]
fn test_menu_bar_checked_items_get_room_for_the_mark() {
    // Moved from #884: "✓ Wr" before, the label cut by the mark's columns
    let mut bar = MenuBar::new().menu(Menu::new("V").item(MenuItem::new("Wrap").checked(true)));
    bar.open_menu(0);
    let b = render(&bar, 12, 4);
    assert_eq!(row(&b, 2), "│ ✓ Wrap │  ");
}

#[test]
fn test_context_menu_draws_separators_and_skips_them() {
    let mut m = ContextMenu::new()
        .item(MenuItem::new("Cut"))
        .item(MenuItem::separator())
        .item(MenuItem::new("Paste"));
    m.show(0, 0);
    m.handle_key(&Key::Down);
    let buffer = render(&m, 12, 6);
    assert_eq!(row(&buffer, 2), "├───────┤   ");
    // Down went past the separator to "Paste"
    assert_eq!(buffer.get(2, 3).unwrap().bg, Some(SELECTED_BG));
    // A leading separator is skipped when the menu opens
    let mut m = ContextMenu::new()
        .item(MenuItem::separator())
        .item(MenuItem::new("A"));
    m.show(0, 0);
    assert_eq!(render(&m, 12, 6).get(2, 2).unwrap().bg, Some(SELECTED_BG));
}

#[test]
fn test_context_menu_draws_item_state() {
    let mut m = ContextMenu::new()
        .item(MenuItem::new("Cut").shortcut("Ctrl+X"))
        .item(MenuItem::new("Off").disabled(true))
        .item(MenuItem::new("Wrap").checked(true))
        .item(MenuItem::new("More").submenu(vec![MenuItem::new("x")]));
    m.show(0, 0);
    let buffer = render(&m, 20, 6);
    // "Cut", two columns and "Ctrl+X", plus the check mark's two columns:
    // 17 wide
    assert_eq!(row(&buffer, 1), "│ Cut    Ctrl+X │   ");
    assert_eq!(buffer.get(2, 2).unwrap().fg, Some(DISABLED_FG));
    assert_eq!(row(&buffer, 3), "│ ✓ Wrap        │   ");
    assert_eq!(row(&buffer, 4), "│ More         ▶│   ");
    assert_eq!(buffer.get(9, 1).unwrap().fg, Some(LIGHT_GRAY));
}

#[test]
fn test_context_menu_disabled_item_is_not_chosen() {
    let mut m = ContextMenu::new()
        .item(MenuItem::new("Off").disabled(true))
        .item(MenuItem::new("On"));
    m.show(0, 0);
    // As MenuBar does: false, and the menu stays open
    assert!(!m.handle_key(&Key::Enter));
    assert!(m.is_visible());
}

/// A title 65535 columns wide does not overflow (a panic in debug) and is
/// not measured as 1: the next title is not drawn over it, and its
/// dropdown, past the right edge, is not drawn; in an area at an offset
/// (#1607)
#[test]
fn test_menu_bar_title_as_wide_as_u16_max() {
    let mut bar = MenuBar::new()
        .menu(Menu::new("g".repeat(65_535)))
        .menu(Menu::new("B").item(MenuItem::new("Up")));
    bar.open_menu(1);
    let mut buffer = Buffer::new(14, 4);
    bar.render(&mut RenderContext::new(&mut buffer, Rect::new(2, 1, 10, 3)));
    let row = |y| -> String { (0..14).map(|x| buffer.get(x, y).unwrap().symbol).collect() };
    assert_eq!(row(0), " ".repeat(14));
    assert_eq!(row(1), format!("   {}  ", "g".repeat(9)));
    assert_eq!(row(2), " ".repeat(14));
    assert_eq!(row(3), " ".repeat(14));
    for x in 2..12 {
        assert_eq!(buffer.get(x, 1).unwrap().bg, Some(DARK_BG), "{x}");
    }
}
