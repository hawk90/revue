//! Declarative UI macros

/// Create a vertical stack with children
///
/// # Examples
///
/// ```
/// use revue::prelude::*;
/// use revue::vstack;
///
/// let view = vstack![
///     Text::heading("Title"),
///     Text::new("Content"),
/// ];
/// assert_eq!(view.len(), 2);
///
/// // With gap
/// let view = vstack![gap: 2;
///     Text::new("Line 1"),
///     Text::new("Line 2"),
/// ];
/// # let mut buffer = revue::render::Buffer::new(6, 4);
/// # view.render(&mut RenderContext::new(&mut buffer, Rect::new(0, 0, 6, 4)));
/// # assert_eq!(buffer.get(5, 0).map(|c| c.symbol), Some('1'));
/// # assert_eq!(buffer.get(5, 3).map(|c| c.symbol), Some('2'));
/// ```
#[macro_export]
macro_rules! vstack {
    // With gap
    (gap: $gap:expr; $($child:expr),* $(,)?) => {{
        $crate::widget::vstack()
            .gap($gap)
            $(.child($child))*
    }};
    // Without gap
    ($($child:expr),* $(,)?) => {{
        $crate::widget::vstack()
            $(.child($child))*
    }};
}

/// Create a horizontal stack with children
///
/// # Examples
///
/// ```
/// use revue::prelude::*;
/// use revue::hstack;
///
/// let view = hstack![
///     Text::new("Left"),
///     Text::new("Right"),
/// ];
/// assert_eq!(view.len(), 2);
///
/// // With gap
/// let view = hstack![gap: 1;
///     Text::new("A"),
///     Text::new("B"),
/// ];
/// # let mut buffer = revue::render::Buffer::new(3, 1);
/// # view.render(&mut RenderContext::new(&mut buffer, Rect::new(0, 0, 3, 1)));
/// # assert_eq!(buffer.get(0, 0).map(|c| c.symbol), Some('A'));
/// # assert_eq!(buffer.get(2, 0).map(|c| c.symbol), Some('B'));
/// ```
#[macro_export]
macro_rules! hstack {
    // With gap
    (gap: $gap:expr; $($child:expr),* $(,)?) => {{
        $crate::widget::hstack()
            .gap($gap)
            $(.child($child))*
    }};
    // Without gap
    ($($child:expr),* $(,)?) => {{
        $crate::widget::hstack()
            $(.child($child))*
    }};
}

/// Create a border with a child
///
/// # Examples
///
/// ```
/// use revue::prelude::*;
/// use revue::bordered;
///
/// let view = bordered![
///     Text::new("Content")
/// ];
///
/// // With title
/// let view = bordered!["My Panel";
///     Text::new("Content")
/// ];
///
/// // With type and title
/// let view = bordered![rounded, "Card Title";
///     Text::new("Card content")
/// ];
/// # let mut buffer = revue::render::Buffer::new(20, 3);
/// # view.render(&mut RenderContext::new(&mut buffer, Rect::new(0, 0, 20, 3)));
/// # assert_eq!(buffer.get(0, 0).map(|c| c.symbol), Some('╭'));
/// # assert_eq!(buffer.get(1, 1).map(|c| c.symbol), Some('C'));
/// ```
#[macro_export]
macro_rules! bordered {
    // Border type + title + child
    ($border_type:ident, $title:expr; $child:expr) => {{
        $crate::widget::Border::$border_type()
            .title($title)
            .child($child)
    }};
    // Title + child
    ($title:expr; $child:expr) => {{
        $crate::widget::Border::single().title($title).child($child)
    }};
    // Just child
    ($child:expr) => {{
        $crate::widget::Border::single().child($child)
    }};
}

/// Create text with common styling
///
/// # Examples
///
/// ```
/// use revue::prelude::*;
/// use revue::text;
///
/// let t = text!("Hello");
/// let t = text!("Error!", red); // red, green, yellow, cyan: lowercase shorthands
/// let t = text!("Note", BLUE); // any other name is a `Color` constant
/// let t = text!("Success", GREEN, bold); // with a modifier, always a `Color` constant
/// # assert_eq!(t.content(), "Success");
/// ```
#[macro_export]
macro_rules! text {
    // Color name: a lowercase name or a `Color` constant
    (@color white) => { $crate::style::Color::WHITE };
    (@color black) => { $crate::style::Color::BLACK };
    (@color red) => { $crate::style::Color::RED };
    (@color green) => { $crate::style::Color::GREEN };
    (@color blue) => { $crate::style::Color::BLUE };
    (@color cyan) => { $crate::style::Color::CYAN };
    (@color yellow) => { $crate::style::Color::YELLOW };
    (@color magenta) => { $crate::style::Color::MAGENTA };
    (@color transparent) => { $crate::style::Color::TRANSPARENT };
    (@color $color:ident) => { $crate::style::Color::$color };
    // Text with color and modifiers
    ($content:expr, $color:ident, bold) => {{
        $crate::widget::Text::new($content)
            .fg($crate::text!(@color $color))
            .bold()
    }};
    ($content:expr, $color:ident, italic) => {{
        $crate::widget::Text::new($content)
            .fg($crate::text!(@color $color))
            .italic()
    }};
    // Text with color
    ($content:expr, red) => {{
        $crate::widget::Text::error($content)
    }};
    ($content:expr, green) => {{
        $crate::widget::Text::success($content)
    }};
    ($content:expr, yellow) => {{
        $crate::widget::Text::warning($content)
    }};
    ($content:expr, cyan) => {{
        $crate::widget::Text::info($content)
    }};
    ($content:expr, $color:ident) => {{
        $crate::widget::Text::new($content).fg($crate::text!(@color $color))
    }};
    // Plain text
    ($content:expr) => {{
        $crate::widget::Text::new($content)
    }};
}

/// Build a complete UI layout declaratively
///
/// # Examples
///
/// ```
/// use revue::prelude::*;
/// use revue::{bordered, ui};
///
/// // Each child is one token tree: wrap an expression in parentheses.
/// // A nested stack is a child expression too.
/// let ui = ui! {
///     vstack(gap: 1) {
///         (Text::heading("Dashboard"))
///         (ui! {
///             hstack {
///                 (bordered!["Stats"; Text::new("100")])
///                 (bordered!["Users"; Text::new("42")])
///             }
///         })
///         (Text::muted("Press 'q' to quit"))
///     }
/// };
/// assert_eq!(ui.len(), 3);
/// ```
#[macro_export]
macro_rules! ui {
    // VStack with options
    (vstack(gap: $gap:expr) { $($child:tt)* }) => {{
        $crate::ui!(@children ($crate::widget::vstack().gap($gap)) $($child)*)
    }};
    // VStack without options
    (vstack { $($child:tt)* }) => {{
        $crate::ui!(@children ($crate::widget::vstack()) $($child)*)
    }};
    // HStack with options
    (hstack(gap: $gap:expr) { $($child:tt)* }) => {{
        $crate::ui!(@children ($crate::widget::hstack().gap($gap)) $($child)*)
    }};
    // HStack without options
    (hstack { $($child:tt)* }) => {{
        $crate::ui!(@children ($crate::widget::hstack()) $($child)*)
    }};
    // Children, one at a time: each is added to the container `$parent`
    (@children ($parent:expr)) => {
        $parent
    };
    // A nested container: `vstack { .. }`, `hstack(gap: 1) { .. }`
    (@children ($parent:expr) vstack $(($($opt:tt)*))? { $($inner:tt)* } $($rest:tt)*) => {
        $crate::ui!(@children
            ($parent.child($crate::ui!(vstack $(($($opt)*))? { $($inner)* })))
            $($rest)*)
    };
    (@children ($parent:expr) hstack $(($($opt:tt)*))? { $($inner:tt)* } $($rest:tt)*) => {
        $crate::ui!(@children
            ($parent.child($crate::ui!(hstack $(($($opt)*))? { $($inner)* })))
            $($rest)*)
    };
    // A path call: `Text::new("a")`, then any method calls
    (@children ($parent:expr) $head:ident $(:: $seg:ident)+ ($($args:tt)*) $($rest:tt)*) => {
        $crate::ui!(@chain ($parent) ($head $(:: $seg)+ ($($args)*)) $($rest)*)
    };
    (@children ($parent:expr) :: $head:ident $(:: $seg:ident)* ($($args:tt)*) $($rest:tt)*) => {
        $crate::ui!(@chain ($parent) (:: $head $(:: $seg)* ($($args)*)) $($rest)*)
    };
    // A macro call: `bordered!["Stats"; Text::new("100")]`, then any method calls
    (@children ($parent:expr) $name:ident ! $args:tt $($rest:tt)*) => {
        $crate::ui!(@chain ($parent) ($name ! $args) $($rest)*)
    };
    // One token tree: `(any_expression)`, a variable, a literal
    (@children ($parent:expr) $child:tt $($rest:tt)*) => {
        $crate::ui!(@children ($parent.child($crate::ui!(@child $child))) $($rest)*)
    };
    // Method calls after a path or macro call child
    (@chain ($parent:expr) ($($expr:tt)*) . $method:ident ($($args:tt)*) $($rest:tt)*) => {
        $crate::ui!(@chain ($parent) ($($expr)* . $method ($($args)*)) $($rest)*)
    };
    (@chain ($parent:expr) ($($expr:tt)*) $($rest:tt)*) => {
        $crate::ui!(@children ($parent.child($($expr)*)) $($rest)*)
    };
    // Child processing - recursive ui! call
    (@child vstack $($rest:tt)*) => {{
        $crate::ui!(vstack $($rest)*)
    }};
    (@child hstack $($rest:tt)*) => {{
        $crate::ui!(hstack $($rest)*)
    }};
    // Child processing - direct expression
    (@child $expr:expr) => {{
        $expr
    }};
}
