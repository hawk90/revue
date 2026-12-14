//! Layout-related style property structures

use super::types::{
    AlignItems, AlignSelf, Display, FlexDirection, FlexWrap, GridPlacement, GridTemplate,
    JustifyContent, Position,
};

/// Layout-related style properties
///
/// Contains display mode, flexbox, and grid layout properties.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct LayoutStyle {
    /// Display mode (flex, block, grid, none)
    pub display: Display,
    /// Position mode (static, relative, absolute, fixed)
    pub position: Position,
    /// Flex direction (row, column)
    pub flex_direction: FlexDirection,
    /// Main axis alignment
    pub justify_content: JustifyContent,
    /// Cross axis alignment
    pub align_items: AlignItems,
    /// Flex grow factor (distributes remaining space proportionally)
    pub flex_grow: f32,
    /// Flex wrap behavior
    pub flex_wrap: FlexWrap,
    /// Individual item cross-axis alignment
    pub align_self: AlignSelf,
    /// Item order (lower values rendered first)
    pub order: i16,
    /// Gap between flex/grid items
    ///
    /// `None` is "not specified", which is not the same as `Some(0)`. A plain
    /// `u16` could not tell those apart, so a stylesheet saying `gap: 0` read
    /// as saying nothing and the builder's own gap survived. `column_gap` and
    /// `row_gap` were already `Option` and did not have that problem.
    pub gap: Option<u16>,
    /// Column gap for grid
    pub column_gap: Option<u16>,
    /// Row gap for grid
    pub row_gap: Option<u16>,
    /// Grid template columns
    pub grid_template_columns: GridTemplate,
    /// Grid template rows
    pub grid_template_rows: GridTemplate,
    /// Grid column placement
    pub grid_column: GridPlacement,
    /// Grid row placement
    pub grid_row: GridPlacement,
}
