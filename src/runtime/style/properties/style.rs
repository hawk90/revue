//! Main Style struct and inheritance implementation

use super::{
    layout::LayoutStyle, sizing::SizingStyle, spacing::SpacingStyle, types::*, visual::VisualStyle,
};

/// Style properties for a widget
///
/// Contains all CSS-like properties that can be applied to a widget.
/// Properties are organized into logical groups:
/// - `layout`: Display mode, flexbox, and grid properties
/// - `spacing`: Padding, margin, and position offsets
/// - `sizing`: Width, height, and min/max constraints
/// - `visual`: Colors, border, opacity, and visibility
///
/// Accessor methods read a property without naming its group
/// (e.g., `style.display()` for `style.layout.display`).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Style {
    /// Layout properties (display, flex, grid)
    pub layout: LayoutStyle,
    /// Spacing properties (padding, margin, offsets)
    pub spacing: SpacingStyle,
    /// Sizing properties (width, height, min/max)
    pub sizing: SizingStyle,
    /// Visual properties (colors, border, opacity)
    pub visual: VisualStyle,
}

// Backward-compatible field accessors
impl Style {
    // Layout accessors
    /// Display mode (flex, block, grid, none) - non-inherited
    pub fn display(&self) -> Display {
        self.layout.display
    }
    /// Position mode (static, relative, absolute, fixed, sticky) - non-inherited
    pub fn position(&self) -> Position {
        self.layout.position
    }
    /// Flex direction (row, column) - non-inherited
    pub fn flex_direction(&self) -> FlexDirection {
        self.layout.flex_direction
    }
    /// Main axis alignment - non-inherited
    pub fn justify_content(&self) -> JustifyContent {
        self.layout.justify_content
    }
    /// Cross axis alignment - non-inherited
    pub fn align_items(&self) -> AlignItems {
        self.layout.align_items
    }
    /// Gap between flex/grid items - non-inherited
    ///
    /// `None` is "not specified"; `Some(0)` is a stylesheet asking for no gap.
    pub fn gap(&self) -> Option<u16> {
        self.layout.gap
    }
    /// Gap between columns; overrides `gap` - non-inherited
    pub fn column_gap(&self) -> Option<u16> {
        self.layout.column_gap
    }
    /// Gap between rows; overrides `gap` - non-inherited
    pub fn row_gap(&self) -> Option<u16> {
        self.layout.row_gap
    }
    /// Grid template columns - non-inherited
    pub fn grid_template_columns(&self) -> &GridTemplate {
        &self.layout.grid_template_columns
    }
    /// Grid template rows - non-inherited
    pub fn grid_template_rows(&self) -> &GridTemplate {
        &self.layout.grid_template_rows
    }
    /// Grid column placement - non-inherited
    pub fn grid_column(&self) -> GridPlacement {
        self.layout.grid_column
    }
    /// Grid row placement - non-inherited
    pub fn grid_row(&self) -> GridPlacement {
        self.layout.grid_row
    }
    /// Flex wrap behavior - non-inherited
    pub fn flex_wrap(&self) -> FlexWrap {
        self.layout.flex_wrap
    }
    /// Individual cross-axis alignment (layout does not use it) - non-inherited
    pub fn align_self(&self) -> AlignSelf {
        self.layout.align_self
    }
    /// Item order (layout does not use it) - non-inherited
    pub fn order(&self) -> i16 {
        self.layout.order
    }

    // Spacing accessors
    /// Inner padding - non-inherited
    pub fn padding(&self) -> Spacing {
        self.spacing.padding
    }
    /// Outer margin - non-inherited
    pub fn margin(&self) -> Spacing {
        self.spacing.margin
    }
    /// Top offset - non-inherited
    pub fn top(&self) -> Option<i16> {
        self.spacing.top
    }
    /// Right offset - non-inherited
    pub fn right(&self) -> Option<i16> {
        self.spacing.right
    }
    /// Bottom offset - non-inherited
    pub fn bottom(&self) -> Option<i16> {
        self.spacing.bottom
    }
    /// Left offset - non-inherited
    pub fn left(&self) -> Option<i16> {
        self.spacing.left
    }

    // Sizing accessors
    /// Width constraint - non-inherited
    pub fn width(&self) -> Size {
        self.sizing.width
    }
    /// Height constraint - non-inherited
    pub fn height(&self) -> Size {
        self.sizing.height
    }
    /// Minimum width - non-inherited
    pub fn min_width(&self) -> Size {
        self.sizing.min_width
    }
    /// Maximum width - non-inherited
    pub fn max_width(&self) -> Size {
        self.sizing.max_width
    }
    /// Minimum height - non-inherited
    pub fn min_height(&self) -> Size {
        self.sizing.min_height
    }
    /// Maximum height - non-inherited
    pub fn max_height(&self) -> Size {
        self.sizing.max_height
    }

    // Visual accessors
    /// Border style - non-inherited
    pub fn border_style(&self) -> Option<BorderStyle> {
        self.visual.border_style
    }
    /// Border color - non-inherited
    pub fn border_color(&self) -> Color {
        self.visual.border_color
    }
    /// Text/foreground color - INHERITED
    pub fn color(&self) -> Color {
        self.visual.color
    }
    /// Background color - non-inherited
    pub fn background(&self) -> Color {
        self.visual.background
    }
    /// Opacity (0.0 to 1.0) - INHERITED
    pub fn opacity(&self) -> f32 {
        self.visual.opacity
    }
    /// Visibility flag - INHERITED
    pub fn visible(&self) -> bool {
        self.visual.visible
    }
    /// Z-index for stacking order (painting does not use it) - non-inherited
    pub fn z_index(&self) -> i16 {
        self.visual.z_index
    }
    /// Text alignment - INHERITED
    pub fn text_align(&self) -> TextAlign {
        self.visual.text_align
    }
    /// Font weight - INHERITED
    pub fn font_weight(&self) -> FontWeight {
        self.visual.font_weight
    }
    /// Text decoration - non-inherited
    pub fn text_decoration(&self) -> TextDecoration {
        self.visual.text_decoration
    }
    /// Overflow behavior - non-inherited
    pub fn overflow(&self) -> Overflow {
        self.visual.overflow
    }
}

impl Style {
    /// Inherit inheritable properties from parent style
    ///
    /// CSS Inherited Properties:
    /// - `color` - text color
    /// - `opacity` - visual opacity
    /// - `visible` - visibility
    /// - `text-align` - text alignment
    /// - `font-weight` - font weight
    ///
    /// Non-inherited properties are reset to their defaults.
    pub fn inherit(parent: &Style) -> Self {
        Self {
            layout: LayoutStyle::default(),
            spacing: SpacingStyle::default(),
            sizing: SizingStyle::default(),
            visual: VisualStyle {
                // Inherited properties from parent
                color: parent.visual.color,
                opacity: parent.visual.opacity,
                visible: parent.visual.visible,
                text_align: parent.visual.text_align,
                font_weight: parent.visual.font_weight,
                ..VisualStyle::default()
            },
        }
    }

    /// Inherit from parent, then apply own rules
    ///
    /// This is the main method for computing inherited styles:
    /// 1. Start with inherited values from parent
    /// 2. Apply this style's explicitly set values
    ///
    /// A value counts as set when it differs from the default. So a child
    /// that sets an inherited property back to its default (`opacity: 1`
    /// under a parent at 0.5) still takes the parent's value.
    pub fn with_inheritance(&self, parent: &Style) -> Self {
        let unset = Self::default();
        let mut result = Self::inherit(parent);

        // Each property this style sets (one that differs from its default)
        // replaces the inherited or default value. The pattern names every
        // field, so a field added to a group and not listed here fails to
        // compile.
        macro_rules! take_set {
            ($group:ident: $Group:ident { $($field:ident),+ $(,)? }) => {
                let $Group { $($field: _),+ } = &unset.$group;
                $(take_if_set(
                    &mut result.$group.$field,
                    &self.$group.$field,
                    &unset.$group.$field,
                );)+
            };
        }
        take_set!(layout: LayoutStyle {
            display,
            position,
            flex_direction,
            justify_content,
            align_items,
            flex_grow,
            flex_wrap,
            align_self,
            order,
            gap,
            column_gap,
            row_gap,
            grid_template_columns,
            grid_template_rows,
            grid_column,
            grid_row,
        });
        take_set!(spacing: SpacingStyle {
            top,
            right,
            bottom,
            left,
            padding,
            margin,
        });
        take_set!(sizing: SizingStyle {
            width,
            height,
            min_width,
            min_height,
            max_width,
            max_height,
        });
        take_set!(visual: VisualStyle {
            border_style,
            border_color,
            color,
            background,
            opacity,
            visible,
            z_index,
            text_align,
            font_weight,
            text_decoration,
            overflow,
        });

        result
    }
}

/// Replace `result` with `own` when `own` is set: when it differs from
/// `unset`, the property's default
fn take_if_set<T: PartialEq + Clone>(result: &mut T, own: &T, unset: &T) {
    if own != unset {
        result.clone_from(own);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every accessor returns its own field: each field holds a value no
    /// other field of the same type holds, so an accessor that read a
    /// neighbor (top for bottom, columns for rows) fails.
    /// Inheritance is tested in tests/runtime/style/{properties,computed}.rs.
    #[test]
    fn each_accessor_reads_its_own_field() {
        let mut style = Style::default();
        style.layout.display = Display::Grid;
        style.layout.position = Position::Absolute;
        style.layout.flex_direction = FlexDirection::Column;
        style.layout.justify_content = JustifyContent::SpaceBetween;
        style.layout.align_items = AlignItems::End;
        style.layout.gap = Some(1);
        style.layout.column_gap = Some(2);
        style.layout.row_gap = Some(3);
        let columns = GridTemplate::fr(&[1.0, 2.0]);
        let rows = GridTemplate::fr(&[3.0]);
        style.layout.grid_template_columns = columns.clone();
        style.layout.grid_template_rows = rows.clone();
        style.layout.grid_column = GridPlacement::span(2);
        style.layout.grid_row = GridPlacement::line(4);
        style.layout.flex_wrap = FlexWrap::WrapReverse;
        style.layout.align_self = AlignSelf::Center;
        style.layout.order = -3;
        style.spacing.padding = Spacing::all(4);
        style.spacing.margin = Spacing::all(5);
        style.spacing.top = Some(6);
        style.spacing.right = Some(7);
        style.spacing.bottom = Some(8);
        style.spacing.left = Some(9);
        style.sizing.width = Size::Fixed(10);
        style.sizing.height = Size::Fixed(11);
        style.sizing.min_width = Size::Fixed(12);
        style.sizing.max_width = Size::Fixed(13);
        style.sizing.min_height = Size::Fixed(14);
        style.sizing.max_height = Size::Fixed(15);
        style.visual.border_style = Some(BorderStyle::Double);
        style.visual.border_color = Color::RED;
        style.visual.color = Color::GREEN;
        style.visual.background = Color::BLUE;
        style.visual.opacity = 0.5;
        style.visual.visible = false;
        style.visual.z_index = -7;
        style.visual.text_align = TextAlign::Right;
        style.visual.font_weight = FontWeight::Bold;
        style.visual.text_decoration = TextDecoration {
            underline: true,
            line_through: false,
        };
        style.visual.overflow = Overflow::Scroll;

        assert_eq!(style.display(), Display::Grid);
        assert_eq!(style.position(), Position::Absolute);
        assert_eq!(style.flex_direction(), FlexDirection::Column);
        assert_eq!(style.justify_content(), JustifyContent::SpaceBetween);
        assert_eq!(style.align_items(), AlignItems::End);
        assert_eq!(style.gap(), Some(1));
        assert_eq!(style.column_gap(), Some(2));
        assert_eq!(style.row_gap(), Some(3));
        assert_eq!(style.grid_template_columns(), &columns);
        assert_eq!(style.grid_template_rows(), &rows);
        assert_eq!(style.grid_column(), GridPlacement::span(2));
        assert_eq!(style.grid_row(), GridPlacement::line(4));
        assert_eq!(style.flex_wrap(), FlexWrap::WrapReverse);
        assert_eq!(style.align_self(), AlignSelf::Center);
        assert_eq!(style.order(), -3);
        assert_eq!(style.padding(), Spacing::all(4));
        assert_eq!(style.margin(), Spacing::all(5));
        assert_eq!(style.top(), Some(6));
        assert_eq!(style.right(), Some(7));
        assert_eq!(style.bottom(), Some(8));
        assert_eq!(style.left(), Some(9));
        assert_eq!(style.width(), Size::Fixed(10));
        assert_eq!(style.height(), Size::Fixed(11));
        assert_eq!(style.min_width(), Size::Fixed(12));
        assert_eq!(style.max_width(), Size::Fixed(13));
        assert_eq!(style.min_height(), Size::Fixed(14));
        assert_eq!(style.max_height(), Size::Fixed(15));
        assert_eq!(style.border_style(), Some(BorderStyle::Double));
        assert_eq!(style.border_color(), Color::RED);
        assert_eq!(style.color(), Color::GREEN);
        assert_eq!(style.background(), Color::BLUE);
        assert_eq!(style.opacity(), 0.5);
        assert!(!style.visible());
        assert_eq!(style.z_index(), -7);
        assert_eq!(style.text_align(), TextAlign::Right);
        assert_eq!(style.font_weight(), FontWeight::Bold);
        assert_eq!(
            style.text_decoration(),
            TextDecoration {
                underline: true,
                line_through: false,
            }
        );
        assert_eq!(style.overflow(), Overflow::Scroll);
    }
}
