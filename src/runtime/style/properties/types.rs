//! CSS property type definitions
//!
//! This module contains all enums, structs, and type aliases for CSS properties.

/// Display mode for layout
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Display {
    /// Flexbox layout (default)
    #[default]
    Flex,
    /// Block layout
    Block,
    /// CSS Grid layout
    Grid,
    /// Hidden - element takes no space
    None,
}

/// Position mode for layout. Only
/// [`LayoutEngine`](crate::layout::LayoutEngine) reads it, and nothing is painted
/// from its result, so it does not move a widget on screen.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Position {
    /// Static positioning (default, normal flow)
    #[default]
    Static,
    /// Relative to normal position
    Relative,
    /// Positioned relative to the parent, whether or not the parent is positioned
    Absolute,
    /// Positioned relative to viewport
    Fixed,
    /// Laid out like `Relative`: the box does not stick when content scrolls
    Sticky,
}

/// Grid track sizing
#[derive(Debug, Clone, Default, PartialEq)]
pub enum GridTrack {
    /// Fixed size in cells
    Fixed(u16),
    /// Fractional unit (fr)
    Fr(f32),
    /// Automatic sizing; content is not measured, so it counts as `1fr`
    #[default]
    Auto,
    /// Minimum content; content is not measured, so it counts as `1fr`
    MinContent,
    /// Maximum content; content is not measured, so it counts as `1fr`
    MaxContent,
}

/// Grid template (columns or rows)
#[derive(Debug, Clone, Default, PartialEq)]
pub struct GridTemplate {
    /// Track definitions
    pub tracks: Vec<GridTrack>,
}

impl GridTemplate {
    /// Create a new grid template
    pub fn new(tracks: Vec<GridTrack>) -> Self {
        Self { tracks }
    }

    /// Create a template with repeated tracks
    pub fn repeat(count: usize, track: GridTrack) -> Self {
        Self {
            tracks: vec![track; count],
        }
    }

    /// Create from fr values
    pub fn fr(values: &[f32]) -> Self {
        Self {
            tracks: values.iter().map(|&v| GridTrack::Fr(v)).collect(),
        }
    }

    /// Create from fixed values
    pub fn fixed(values: &[u16]) -> Self {
        Self {
            tracks: values.iter().map(|&v| GridTrack::Fixed(v)).collect(),
        }
    }
}

/// Grid placement for a single axis
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct GridPlacement {
    /// Start line (1-based, 0 = auto)
    pub start: i16,
    /// End line (1-based, 0 = auto); a negative value spans that many tracks
    pub end: i16,
}

impl GridPlacement {
    /// Create auto placement
    pub fn auto() -> Self {
        Self { start: 0, end: 0 }
    }

    /// Place at a specific line
    pub fn line(line: i16) -> Self {
        Self {
            start: line,
            end: 0,
        }
    }

    /// Span a number of tracks; a count below 1 is auto placement
    pub fn span(count: i16) -> Self {
        Self {
            start: 0,
            end: -count.max(0),
        } // Negative end means span
    }

    /// Place from start to end line
    pub fn from_to(start: i16, end: i16) -> Self {
        Self { start, end }
    }
}

/// Flex direction for flexbox layout
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum FlexDirection {
    /// Horizontal layout (default)
    #[default]
    Row,
    /// Vertical layout
    Column,
}

/// Main axis alignment for flexbox
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum JustifyContent {
    /// Align to start (default)
    #[default]
    Start,
    /// Center alignment
    Center,
    /// Align to end
    End,
    /// Space between items
    SpaceBetween,
    /// Space around items
    SpaceAround,
}

/// Overflow behavior. Containers act on `Hidden` only; the other values
/// behave like `Visible`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Overflow {
    /// Content is visible outside the box (default)
    #[default]
    Visible,
    /// Content is clipped to the box
    Hidden,
    /// Content is scrollable if it overflows
    Scroll,
    /// Scroll only when needed
    Auto,
}

/// Cross axis alignment for flexbox
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum AlignItems {
    /// Align to start (default)
    #[default]
    Start,
    /// Center alignment
    Center,
    /// Align to end
    End,
    /// Stretch to fill
    Stretch,
}

/// Flex wrap behavior
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum FlexWrap {
    /// No wrapping (default)
    #[default]
    NoWrap,
    /// Wrap to next line
    Wrap,
    /// Wrap in reverse direction
    WrapReverse,
}

/// Individual item cross-axis alignment. Parsed, but layout does not use it.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum AlignSelf {
    /// The parent's align-items (default)
    #[default]
    Auto,
    /// Align to start
    Start,
    /// Center alignment
    Center,
    /// Align to end
    End,
    /// Stretch to fill
    Stretch,
}

/// Text alignment
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum TextAlign {
    /// Left-aligned (default)
    #[default]
    Left,
    /// Centered
    Center,
    /// Right-aligned
    Right,
}

/// Text decoration flags
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct TextDecoration {
    /// Underline text
    pub underline: bool,
    /// Strikethrough text
    pub line_through: bool,
}

/// Font weight
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum FontWeight {
    /// Normal weight (default)
    #[default]
    Normal,
    /// Bold weight
    Bold,
}
/// Spacing values for padding and margin
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Spacing {
    /// Top spacing
    pub top: u16,
    /// Right spacing
    pub right: u16,
    /// Bottom spacing
    pub bottom: u16,
    /// Left spacing
    pub left: u16,
}

impl Spacing {
    /// Create spacing with same value on all sides
    pub fn all(value: u16) -> Self {
        Self {
            top: value,
            right: value,
            bottom: value,
            left: value,
        }
    }

    /// Create spacing with vertical (top/bottom) values only
    pub fn vertical(value: u16) -> Self {
        Self {
            top: value,
            right: 0,
            bottom: value,
            left: 0,
        }
    }

    /// Create spacing with horizontal (left/right) values only
    pub fn horizontal(value: u16) -> Self {
        Self {
            top: 0,
            right: value,
            bottom: 0,
            left: value,
        }
    }

    /// Create spacing with individual values
    pub fn new(top: u16, right: u16, bottom: u16, left: u16) -> Self {
        Self {
            top,
            right,
            bottom,
            left,
        }
    }
}

/// CSS calc() expression for computed sizes
///
/// Represents a CSS `calc()` expression that can mix fixed and percentage values.
/// Use `resolve(parent_size)` to compute the final value.
///
/// # Example
///
/// ```rust
/// use revue::style::CalcExpr;
///
/// let expr = CalcExpr::Sub(
///     Box::new(CalcExpr::Percent(100.0)),
///     Box::new(CalcExpr::Fixed(20)),
/// );
/// assert_eq!(expr.resolve(80), 60); // 100% of 80 - 20 = 60
/// assert_eq!(expr.resolve(10), 0); // never below zero
/// ```
#[derive(Debug, Clone, PartialEq)]
pub enum CalcExpr {
    /// Fixed value in cells
    Fixed(u16),
    /// Percentage of parent
    Percent(f32),
    /// Addition
    Add(Box<CalcExpr>, Box<CalcExpr>),
    /// Subtraction
    Sub(Box<CalcExpr>, Box<CalcExpr>),
    /// Multiplication by scalar
    Mul(Box<CalcExpr>, f32),
    /// Division by scalar
    Div(Box<CalcExpr>, f32),
}

impl CalcExpr {
    /// Resolve the calc expression against a parent size to get a concrete value
    pub fn resolve(&self, parent_size: u16) -> u16 {
        let result = self.resolve_f32(parent_size);
        result.round().max(0.0) as u16
    }

    /// Resolve to a `Size` value given a parent size
    pub fn to_size(&self, parent_size: u16) -> Size {
        Size::Fixed(self.resolve(parent_size))
    }

    fn resolve_f32(&self, parent_size: u16) -> f32 {
        match self {
            CalcExpr::Fixed(v) => *v as f32,
            CalcExpr::Percent(p) => (*p / 100.0) * parent_size as f32,
            CalcExpr::Add(a, b) => a.resolve_f32(parent_size) + b.resolve_f32(parent_size),
            CalcExpr::Sub(a, b) => a.resolve_f32(parent_size) - b.resolve_f32(parent_size),
            CalcExpr::Mul(a, f) => a.resolve_f32(parent_size) * f,
            CalcExpr::Div(a, f) => {
                if *f == 0.0 {
                    0.0
                } else {
                    a.resolve_f32(parent_size) / f
                }
            }
        }
    }
}

/// Size constraint for width/height
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub enum Size {
    /// Automatic sizing (default)
    #[default]
    Auto,
    /// Fixed size in cells
    Fixed(u16),
    /// Percentage of parent
    Percent(f32),
}

/// Border style options
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum BorderStyle {
    /// No border (default)
    #[default]
    None,
    /// Solid line border
    Solid,
    /// Dashed line border
    Dashed,
    /// Double line border
    Double,
    /// Rounded corner border
    Rounded,
}

/// RGBA color value with alpha channel
///
/// Alpha channel: 0 = fully transparent, 255 = fully opaque.
/// Default color has alpha=0 to indicate "unset" state.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Color {
    /// Red component (0-255)
    pub r: u8,
    /// Green component (0-255)
    pub g: u8,
    /// Blue component (0-255)
    pub b: u8,
    /// Alpha component (0=transparent, 255=opaque)
    pub a: u8,
}

impl Default for Color {
    /// Default color is transparent black (unset state)
    fn default() -> Self {
        Self {
            r: 0,
            g: 0,
            b: 0,
            a: 0,
        }
    }
}

/// CSS property enum for dynamic property handling
#[derive(Debug, Clone)]
pub enum Property {
    /// Display property value
    Display(Display),
    /// Flex direction property value
    FlexDirection(FlexDirection),
    /// Padding property value
    Padding(Spacing),
    /// Margin property value
    Margin(Spacing),
    /// Color property value
    Color(Color),
    /// Background property value
    Background(Color),
    /// Border style property value
    BorderStyle(BorderStyle),
    /// Border color property value
    BorderColor(Color),
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_type_defaults_to_its_documented_value() {
        assert_eq!(Display::default(), Display::Flex);
        assert_eq!(Position::default(), Position::Static);
        assert_eq!(GridTrack::default(), GridTrack::Auto);
        assert!(GridTemplate::default().tracks.is_empty());
        assert_eq!(GridPlacement::default(), GridPlacement { start: 0, end: 0 });
        assert_eq!(FlexDirection::default(), FlexDirection::Row);
        assert_eq!(JustifyContent::default(), JustifyContent::Start);
        assert_eq!(AlignItems::default(), AlignItems::Start);
        assert_eq!(Spacing::default(), Spacing::new(0, 0, 0, 0));
        assert_eq!(Size::default(), Size::Auto);
        assert_eq!(BorderStyle::default(), BorderStyle::None);
        // Transparent black: the "unset" color
        assert_eq!(
            Color::default(),
            Color {
                r: 0,
                g: 0,
                b: 0,
                a: 0
            }
        );
    }

    #[test]
    fn grid_template_constructors_build_their_tracks() {
        assert_eq!(
            GridTemplate::repeat(3, GridTrack::Fixed(10)).tracks,
            vec![GridTrack::Fixed(10); 3]
        );
        assert!(GridTemplate::repeat(0, GridTrack::Auto).tracks.is_empty());
        assert_eq!(
            GridTemplate::fr(&[1.0, 2.0, 1.5]).tracks,
            vec![GridTrack::Fr(1.0), GridTrack::Fr(2.0), GridTrack::Fr(1.5)]
        );
        assert_eq!(
            GridTemplate::fixed(&[10, 20, 30]).tracks,
            vec![
                GridTrack::Fixed(10),
                GridTrack::Fixed(20),
                GridTrack::Fixed(30)
            ]
        );
    }

    #[test]
    fn grid_placement_constructors() {
        assert_eq!(GridPlacement::auto(), GridPlacement { start: 0, end: 0 });
        assert_eq!(GridPlacement::line(5), GridPlacement { start: 5, end: 0 });
        // A negative end means a span
        assert_eq!(GridPlacement::span(3), GridPlacement { start: 0, end: -3 });
        assert_eq!(
            GridPlacement::span(i16::MAX),
            GridPlacement {
                start: 0,
                end: -i16::MAX
            }
        );
        // A span below 1 is none: the item takes one track, as with auto (#1986)
        for count in [0, -1, -3, i16::MIN] {
            assert_eq!(GridPlacement::span(count), GridPlacement::auto(), "{count}");
        }
        assert_eq!(
            GridPlacement::from_to(2, 5),
            GridPlacement { start: 2, end: 5 }
        );
    }

    /// `all`, `vertical` and `horizontal` are property-tested in
    /// tests/runtime/style/properties/spacing.rs
    #[test]
    fn spacing_new_takes_top_right_bottom_left() {
        let spacing = Spacing::new(10, 20, 30, 40);
        assert_eq!(
            (spacing.top, spacing.right, spacing.bottom, spacing.left),
            (10, 20, 30, 40)
        );
    }
}
