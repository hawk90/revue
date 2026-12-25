//! Layout widgets - Container and positioning components
//!
//! This module provides widgets for arranging and positioning other widgets.
//! Includes flexbox stacks, CSS Grid, split panes, scrolling, and more.
//!
//! # Widget Categories
//!
//! ## Basic Layout
//!
//! | Widget | Description | Constructor |
//! |--------|-------------|-------------|
//! | [`Stack`] | Vertical/horizontal stack | [`vstack()`][vstack], [`hstack()`][hstack] |
//! | [`Border`] | Bordered container | [`border()`] |
//! | [`Card`] | Content card with header/footer | [`card()`] |
//!
//! ## Advanced Layout
//!
//! | Widget | Description | Constructor |
//! |--------|-------------|-------------|
//! | [`Grid`] | CSS Grid layout | [`grid()`] |
//! | [`Splitter`] | Split panes resized with the keyboard | [`splitter()`] |
//! | [`HSplit`], [`VSplit`] | Two panes at a set ratio | [`hsplit()`][hsplit], [`vsplit()`][vsplit] |
//! | [`SplitView`] | Resizable panes holding widgets | [`split_view()`] |
//! | [`TabView`] | Tab bar and the selected tab's widget | [`tab_view()`] |
//! | [`Dock`] | IDE-style areas: left, right, top, bottom, center | [`dock()`] |
//! | [`ScrollView`] | Scrollable container | [`scroll_view()`] |
//! | [`Scrollbar`] | A scrollbar on its own, for a view the app scrolls | [`scrollbar()`] |
//! | [`Layers`] | Z-index layering | [`layers()`] |
//! | [`Positioned`] | Absolute positioning | [`positioned()`] |
//!
//! ## Navigation
//!
//! | Widget | Description | Constructor |
//! |--------|-------------|-------------|
//! | [`Tabs`] | Tab container | [`tabs()`] |
//! | [`Accordion`] | Collapsible sections | [`accordion()`] |
//! | [`Collapsible`] | Single expandable section | [`collapsible()`] |
//! | [`Sidebar`] | Vertical navigation | [`sidebar()`] |
//!
//! ## Special
//!
//! | Widget | Description | Constructor |
//! |--------|-------------|-------------|
//! | [`Resizable`] | Resizable container | [`resizable()`] |
//! | [`Screen`] | Screen/page widget | [`screen()`] |
//!
//! # Quick Start
//!
//! ## Vertical Stack
//!
//! ```rust
//! use revue::prelude::*;
//!
//! let ui = vstack()
//!     .gap(1)
//!     .child(Text::new("Title"))
//!     .child(Text::new("Content"))
//!     .child(Text::new("Footer"));
//! # let mut buffer = revue::render::Buffer::new(10, 5);
//! # ui.render(&mut RenderContext::new(&mut buffer, Rect::new(0, 0, 10, 5)));
//! # assert_eq!(buffer.get(0, 2).map(|c| c.symbol), Some('C'));
//! # assert_eq!(buffer.get(0, 4).map(|c| c.symbol), Some('F'));
//! ```
//!
//! ## Horizontal Stack
//!
//! ```rust
//! use revue::prelude::*;
//!
//! let ui = hstack()
//!     .gap(2)
//!     .child(Text::new("Left"))
//!     .child(Text::new("Center"))
//!     .child(Text::new("Right"));
//! # let mut buffer = revue::render::Buffer::new(19, 1);
//! # ui.render(&mut RenderContext::new(&mut buffer, Rect::new(0, 0, 19, 1)));
//! # assert_eq!(buffer.get(6, 0).map(|c| c.symbol), Some('C'));
//! # assert_eq!(buffer.get(14, 0).map(|c| c.symbol), Some('R'));
//! ```
//!
//! ## CSS Grid
//!
//! ```rust
//! use revue::prelude::*;
//! use revue::widget::{grid, grid_item, TrackSize};
//!
//! // Columns 1fr 2fr 1fr; a one-row header and footer around a 1fr body.
//! // Lines count from 1, as in CSS.
//! let ui = grid()
//!     .columns(vec![TrackSize::Fr(1.0), TrackSize::Fr(2.0), TrackSize::Fr(1.0)])
//!     .rows(vec![TrackSize::Fixed(1), TrackSize::Fr(1.0), TrackSize::Fixed(1)])
//!     .item(grid_item(Text::new("Header")).row(1).col(1))
//!     .item(grid_item(Text::new("Content")).row(2).col(1).col_span(3))
//!     .item(grid_item(Text::new("Footer")).row(3).col(1));
//! # let mut buffer = revue::render::Buffer::new(24, 6);
//! # ui.render(&mut RenderContext::new(&mut buffer, Rect::new(0, 0, 24, 6)));
//! # let row = |y| (0..24).map(|x| buffer.get(x, y).unwrap().symbol).collect::<String>();
//! # assert_eq!(row(0), format!("{:24}", "Header"));
//! # assert_eq!(row(1), format!("{:24}", "Content"), "Content spans the 3 columns");
//! # assert_eq!(row(5), format!("{:24}", "Footer"));
//! ```
//!
//! ## Split Panes
//!
//! ```rust
//! use revue::prelude::*;
//! use revue::widget::{pane, split_view, SplitState};
//!
//! // The app keeps the state: the sizes the user drags to live there
//! let state = SplitState::new();
//! let ui = split_view(&state)
//!     .pane(pane("left").ratio(0.3), Text::new("Left Panel"))
//!     .pane(pane("right").ratio(0.7), Text::new("Right Panel"));
//! # let mut buffer = revue::render::Buffer::new(40, 1);
//! # ui.render(&mut RenderContext::new(&mut buffer, Rect::new(0, 0, 40, 1)));
//! # let row: String = (0..40).map(|x| buffer.get(x, 0).unwrap().symbol).collect();
//! # assert!(row.starts_with("Left Panel"));
//! # assert!(row.contains("Right Panel"));
//! ```
//!
//! ## Scroll View
//!
//! ```rust
//! use revue::prelude::*;
//!
//! // A ScrollView draws the window and the scrollbar; the content is
//! // rendered once into a buffer as tall as the content
//! let content = (0..100).fold(vstack(), |s, i| s.child(Text::new(format!("Line {}", i))));
//! let view = scroll_view().content_height(100).scroll_offset(10);
//!
//! let mut content_buffer = view.create_content_buffer(20);
//! content.render(&mut RenderContext::new(&mut content_buffer, Rect::new(0, 0, 20, 100)));
//!
//! let mut screen = revue::render::Buffer::new(20, 10);
//! view.render_content(&mut RenderContext::new(&mut screen, Rect::new(0, 0, 20, 10)), &content_buffer);
//! # let row: String = (0..7).map(|x| screen.get(x, 0).unwrap().symbol).collect();
//! # assert_eq!(row, "Line 10");
//! ```
//!
//! ## Tabs
//!
//! ```rust
//! use revue::prelude::*;
//! use revue::widget::{tab_view, TabState};
//!
//! // The app keeps which tab is selected
//! let state = TabState::new();
//! let ui = tab_view(&state)
//!     .tab("Tab 1", Text::new("Content 1"))
//!     .tab("Tab 2", Text::new("Content 2"))
//!     .tab("Tab 3", Text::new("Content 3"));
//! # let mut buffer = revue::render::Buffer::new(30, 4);
//! # ui.render(&mut RenderContext::new(&mut buffer, Rect::new(0, 0, 30, 4)));
//! # let text: String = (0..4).flat_map(|y| (0..30).map(move |x| (x, y)))
//! #     .map(|(x, y)| buffer.get(x, y).unwrap().symbol).collect();
//! # assert!(text.contains("Content 1") && !text.contains("Content 2"));
//! ```
//!
//! [vstack]: crate::widget::vstack
//! [hstack]: crate::widget::hstack
//! [hsplit]: crate::widget::hsplit
//! [vsplit]: crate::widget::vsplit

pub mod accordion;
pub mod border;
pub mod card;
pub mod collapsible;
pub(crate) mod constraints;
pub mod dock;
pub mod grid;
pub mod layer;
pub mod positioned;
pub mod resizable;
pub mod screen;
pub mod scroll;
pub mod scroll_bar;
pub mod sidebar;
pub mod split_view;
pub mod splitter;
pub mod stack;
pub mod tab_view;
pub mod tabs;

// Re-exports for convenience
pub use accordion::{accordion, section, Accordion, AccordionSection};
pub use border::{border, draw_border, Border, BorderType};
pub use card::{card, Card, CardVariant};
pub use collapsible::{collapsible, Collapsible};
#[allow(unused_imports)]
pub use dock::{dock, Dock, DockPosition, DockState};
pub use grid::{
    grid, grid_item, grid_template, Grid, GridAlign, GridItem, GridPlacement, TrackSize,
};
pub use layer::{layers, Layers};
pub use positioned::{positioned, Anchor, Positioned};
pub use resizable::{resizable, Resizable, ResizeDirection, ResizeHandle, ResizeStyle};
#[allow(deprecated)] // kept re-exported until 4.0 so users see the warning
pub use screen::ScreenTransition;
pub use screen::{screen, screen_stack, Screen, ScreenStack};
pub use scroll::{scroll_view, ScrollView};
pub use scroll_bar::{scrollbar, Scrollbar};
pub use sidebar::{
    sidebar, sidebar_item, sidebar_section, sidebar_section_titled, CollapseMode, FlattenedItem,
    Sidebar, SidebarItem, SidebarSection,
};
pub use split_view::{split_view, SplitState, SplitView};
pub use splitter::{
    hsplit, pane, splitter, vsplit, HSplit, Pane, SplitOrientation, Splitter, SplitterStyle, VSplit,
};
pub use stack::{hstack, vstack, Direction, Stack};
pub use tab_view::{tab_view, TabBar, TabState, TabView};
pub use tabs::{tabs, Tab, Tabs};
