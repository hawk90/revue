//! Layout-related style property structures

use super::types::{
    AlignItems, AlignSelf, Display, FlexDirection, FlexWrap, GridPlacement, GridTemplate,
    JustifyContent, Position,
};

/// Layout-related style properties
///
/// Contains display mode, flexbox, and grid layout properties. When painting,
/// revue's containers read `display: none`, the gaps and `flex_wrap`; the other
/// properties only reach [`LayoutEngine`](crate::layout::LayoutEngine), and
/// nothing is painted from its result.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct LayoutStyle {
    /// Display mode (flex, block, grid, none)
    pub display: Display,
    /// Position mode (static, relative, absolute, fixed, sticky)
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
    /// Individual item cross-axis alignment (parsed, but layout does not use it)
    pub align_self: AlignSelf,
    /// Item order (parsed, but layout does not use it)
    pub order: i16,
    /// Gap between flex/grid items
    ///
    /// `None` is "not specified", which leaves the builder's own gap; `Some(0)`
    /// is a stylesheet asking for no gap.
    pub gap: Option<u16>,
    /// Gap between columns; overrides `gap`
    pub column_gap: Option<u16>,
    /// Gap between rows; overrides `gap`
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
