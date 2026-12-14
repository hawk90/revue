//! CSS property application functions

use super::vars::substitute_vars;
use crate::style::parser::parse_spacing;
use crate::style::parser::value_parsers::{
    parse_calc, parse_color, parse_grid_placement, parse_grid_template, parse_length, parse_number,
    parse_signed_length, parse_size,
};
use crate::style::Style;
use crate::style::{
    AlignItems, AlignSelf, BorderStyle, Display, FlexDirection, FlexWrap, FontWeight,
    JustifyContent, Overflow, Position, TextAlign, TextDecoration,
};
use std::borrow::Cow;
use std::collections::HashMap;

/// Apply a declaration to a style
pub fn apply_declaration(
    style: &mut Style,
    property: &str,
    value: &str,
    vars: &HashMap<String, String>,
) {
    // Variables first, so a shorthand parses the substituted tokens.
    let value = substitute_vars(value, vars);
    // Property names and everything these properties take - keywords,
    // units, function names, hex digits, color names - are ASCII
    // case-insensitive, as in CSS (#1990). (Variable names are not: they
    // are substituted already.)
    let property = ascii_lowercase(property);
    let property = property.as_ref();
    let value = ascii_lowercase(value.as_ref());
    let value = value.as_ref();

    // Try each category of properties
    if apply_display_layout(style, property, value) {
        return;
    }
    if apply_grid_properties(style, property, value) {
        return;
    }
    if apply_position_offsets(style, property, value) {
        return;
    }
    if apply_sizing(style, property, value) {
        return;
    }
    apply_visual(style, property, value);
}

/// `s` in ASCII lowercase, borrowed when it already is
fn ascii_lowercase(s: &str) -> Cow<'_, str> {
    if s.bytes().any(|b| b.is_ascii_uppercase()) {
        Cow::Owned(s.to_ascii_lowercase())
    } else {
        Cow::Borrowed(s)
    }
}

/// The keyword values of each property, with the CSS aliases that mean the same
const DISPLAY: &[(&str, Display)] = &[
    ("flex", Display::Flex),
    ("block", Display::Block),
    ("grid", Display::Grid),
    ("none", Display::None),
];
const POSITION: &[(&str, Position)] = &[
    ("static", Position::Static),
    ("relative", Position::Relative),
    ("absolute", Position::Absolute),
    ("fixed", Position::Fixed),
    ("sticky", Position::Sticky),
];
const FLEX_DIRECTION: &[(&str, FlexDirection)] = &[
    ("row", FlexDirection::Row),
    ("column", FlexDirection::Column),
];
const JUSTIFY_CONTENT: &[(&str, JustifyContent)] = &[
    ("start", JustifyContent::Start),
    ("flex-start", JustifyContent::Start),
    ("center", JustifyContent::Center),
    ("end", JustifyContent::End),
    ("flex-end", JustifyContent::End),
    ("space-between", JustifyContent::SpaceBetween),
    ("space-around", JustifyContent::SpaceAround),
];
const ALIGN_ITEMS: &[(&str, AlignItems)] = &[
    ("start", AlignItems::Start),
    ("flex-start", AlignItems::Start),
    ("center", AlignItems::Center),
    ("end", AlignItems::End),
    ("flex-end", AlignItems::End),
    ("stretch", AlignItems::Stretch),
];
const ALIGN_SELF: &[(&str, AlignSelf)] = &[
    ("auto", AlignSelf::Auto),
    ("start", AlignSelf::Start),
    ("flex-start", AlignSelf::Start),
    ("center", AlignSelf::Center),
    ("end", AlignSelf::End),
    ("flex-end", AlignSelf::End),
    ("stretch", AlignSelf::Stretch),
];
const FLEX_WRAP: &[(&str, FlexWrap)] = &[
    ("nowrap", FlexWrap::NoWrap),
    ("wrap", FlexWrap::Wrap),
    ("wrap-reverse", FlexWrap::WrapReverse),
];
const BORDER_STYLE: &[(&str, BorderStyle)] = &[
    ("none", BorderStyle::None),
    ("solid", BorderStyle::Solid),
    ("dashed", BorderStyle::Dashed),
    ("double", BorderStyle::Double),
    ("rounded", BorderStyle::Rounded),
];
const TEXT_ALIGN: &[(&str, TextAlign)] = &[
    ("left", TextAlign::Left),
    ("start", TextAlign::Left),
    ("center", TextAlign::Center),
    ("right", TextAlign::Right),
    ("end", TextAlign::Right),
];
const FONT_WEIGHT: &[(&str, FontWeight)] = &[
    ("bold", FontWeight::Bold),
    ("700", FontWeight::Bold),
    ("800", FontWeight::Bold),
    ("900", FontWeight::Bold),
    ("normal", FontWeight::Normal),
    ("400", FontWeight::Normal),
];
/// `visible` and `visibility`; outside a table `collapse` is `hidden`
const VISIBILITY: &[(&str, bool)] = &[
    ("visible", true),
    ("true", true),
    ("hidden", false),
    ("false", false),
    ("collapse", false),
];
const OVERFLOW: &[(&str, Overflow)] = &[
    ("visible", Overflow::Visible),
    ("hidden", Overflow::Hidden),
    ("scroll", Overflow::Scroll),
    ("auto", Overflow::Auto),
];

/// The value `keyword` names in `table`
fn keyword<T: Copy>(table: &[(&str, T)], keyword: &str) -> Option<T> {
    table
        .iter()
        .find(|(name, _)| *name == keyword)
        .map(|&(_, value)| value)
}

/// Store `value` in `field` when there is one; a value that does not parse
/// leaves the field as it was
fn set<T>(field: &mut T, value: Option<T>) {
    if let Some(value) = value {
        *field = value;
    }
}

/// Apply display and flexbox layout properties; false when `property` is
/// not one of them
fn apply_display_layout(style: &mut Style, property: &str, value: &str) -> bool {
    let layout = &mut style.layout;
    match property {
        "display" => set(&mut layout.display, keyword(DISPLAY, value)),
        "position" => set(&mut layout.position, keyword(POSITION, value)),
        "flex-direction" => set(&mut layout.flex_direction, keyword(FLEX_DIRECTION, value)),
        "justify-content" => set(&mut layout.justify_content, keyword(JUSTIFY_CONTENT, value)),
        "align-items" => set(&mut layout.align_items, keyword(ALIGN_ITEMS, value)),
        "align-self" => set(&mut layout.align_self, keyword(ALIGN_SELF, value)),
        "flex-wrap" => set(&mut layout.flex_wrap, keyword(FLEX_WRAP, value)),
        "flex-grow" => set(&mut layout.flex_grow, parse_flex_grow(value)),
        // Shorthand: only its first value, the grow factor, is read
        "flex" => set(
            &mut layout.flex_grow,
            parse_flex_grow(value.split_whitespace().next().unwrap_or("0")),
        ),
        "order" => set(&mut layout.order, value.parse().ok()),
        "gap" => set(&mut layout.gap, parse_length(value).map(Some)),
        "column-gap" => set(&mut layout.column_gap, parse_length(value).map(Some)),
        "row-gap" => set(&mut layout.row_gap, parse_length(value).map(Some)),
        _ => return false,
    }
    true
}

/// A flex grow factor: a number, never below 0
fn parse_flex_grow(value: &str) -> Option<f32> {
    parse_number(value).map(|v| v.max(0.0))
}

/// Apply CSS Grid properties; false when `property` is not one of them
fn apply_grid_properties(style: &mut Style, property: &str, value: &str) -> bool {
    let layout = &mut style.layout;
    match property {
        "grid-template-columns" => set(
            &mut layout.grid_template_columns,
            parse_grid_template(value),
        ),
        "grid-template-rows" => set(&mut layout.grid_template_rows, parse_grid_template(value)),
        "grid-column" => set(&mut layout.grid_column, parse_grid_placement(value)),
        "grid-row" => set(&mut layout.grid_row, parse_grid_placement(value)),
        _ => return false,
    }
    true
}

/// Apply position offset properties (top, right, bottom, left, z-index);
/// false when `property` is not one of them
fn apply_position_offsets(style: &mut Style, property: &str, value: &str) -> bool {
    let spacing = &mut style.spacing;
    let offset = match property {
        "top" => &mut spacing.top,
        "right" => &mut spacing.right,
        "bottom" => &mut spacing.bottom,
        "left" => &mut spacing.left,
        "z-index" => {
            set(&mut style.visual.z_index, value.parse().ok());
            return true;
        }
        _ => return false,
    };
    set(offset, parse_signed_length(value).map(Some));
    true
}

/// Parse a size value, resolving calc() expressions immediately to a fixed value.
///
/// If the value starts with "calc(", it is parsed as a calc expression and
/// resolved against a default parent size of 80 (standard terminal width).
/// Otherwise it is read by `parse_size`. `None` when it is neither.
fn parse_size_or_calc(value: &str) -> Option<crate::style::Size> {
    if value.trim().starts_with("calc(") {
        // Resolve immediately with a default parent size of 80 columns
        return parse_calc(value).map(|expr| expr.to_size(80));
    }
    parse_size(value)
}

/// Apply sizing properties (width, height, padding, margin); false when
/// `property` is not one of them
fn apply_sizing(style: &mut Style, property: &str, value: &str) -> bool {
    let sizing = &mut style.sizing;
    match property {
        "padding" => set(&mut style.spacing.padding, parse_spacing(value)),
        "margin" => set(&mut style.spacing.margin, parse_spacing(value)),
        "padding-top" | "padding-right" | "padding-bottom" | "padding-left" | "margin-top"
        | "margin-right" | "margin-bottom" | "margin-left" => {
            let (box_side, side) = property.split_once('-').unwrap_or_default();
            let spacing = if box_side == "padding" {
                &mut style.spacing.padding
            } else {
                &mut style.spacing.margin
            };
            let edge = match side {
                "top" => &mut spacing.top,
                "right" => &mut spacing.right,
                "bottom" => &mut spacing.bottom,
                _ => &mut spacing.left,
            };
            set(edge, parse_length(value));
        }
        "width" => set(&mut sizing.width, parse_size_or_calc(value)),
        "height" => set(&mut sizing.height, parse_size_or_calc(value)),
        "min-width" => set(&mut sizing.min_width, parse_size_or_calc(value)),
        "max-width" => set(&mut sizing.max_width, parse_size_or_calc(value)),
        "min-height" => set(&mut sizing.min_height, parse_size_or_calc(value)),
        "max-height" => set(&mut sizing.max_height, parse_size_or_calc(value)),
        _ => return false,
    }
    true
}

/// Apply visual properties (colors, border, opacity, visibility); an unknown
/// property is ignored
fn apply_visual(style: &mut Style, property: &str, value: &str) {
    let visual = &mut style.visual;
    match property {
        "border-style" => set(
            &mut visual.border_style,
            keyword(BORDER_STYLE, value).map(Some),
        ),
        // Shorthand: a border style and a color, in any order
        "border" => {
            for part in value.split_whitespace() {
                match keyword(BORDER_STYLE, part) {
                    Some(border) => visual.border_style = Some(border),
                    None => set(&mut visual.border_color, parse_color(part)),
                }
            }
        }
        "border-color" => set(&mut visual.border_color, parse_color(value)),
        "color" => set(&mut visual.color, parse_color(value)),
        "background" | "background-color" => set(&mut visual.background, parse_color(value)),
        "opacity" => set(
            &mut visual.opacity,
            parse_number(value).map(|v| v.clamp(0.0, 1.0)),
        ),
        "visible" | "visibility" => set(&mut visual.visible, keyword(VISIBILITY, value)),
        "text-align" => set(&mut visual.text_align, keyword(TEXT_ALIGN, value)),
        "font-weight" => set(&mut visual.font_weight, keyword(FONT_WEIGHT, value)),
        "text-decoration" => set(
            &mut visual.text_decoration,
            parse_text_decoration(value, true),
        ),
        "text-decoration-line" => set(
            &mut visual.text_decoration,
            parse_text_decoration(value, false),
        ),
        "overflow" | "overflow-x" | "overflow-y" => {
            set(&mut visual.overflow, keyword(OVERFLOW, value));
        }
        _ => {} // Unknown property, ignore
    }
}

/// A `text-decoration-line`: `none`, or `underline`, `line-through`,
/// `overline` and `blink` in any order (the last two are valid but not
/// drawn). With `shorthand`, the `text-decoration` shorthand, which also
/// takes a style, a color and a thickness (read and ignored). `None` when
/// any part is none of these, or `none` comes with a line, so an invalid
/// value keeps the earlier one, as in CSS (#1987).
fn parse_text_decoration(value: &str, shorthand: bool) -> Option<TextDecoration> {
    let mut decoration = TextDecoration::default();
    let (mut lines, mut none, mut other) = (false, false, false);
    for part in value.split_whitespace() {
        match part {
            "underline" => decoration.underline = true,
            "line-through" => decoration.line_through = true,
            "overline" | "blink" => {}
            "none" if !none => {
                none = true;
                continue;
            }
            "solid" | "double" | "dotted" | "dashed" | "wavy" | "auto" | "from-font"
                if shorthand =>
            {
                other = true;
                continue;
            }
            _ if shorthand && (parse_color(part).is_some() || parse_length(part).is_some()) => {
                other = true;
                continue;
            }
            _ => return None,
        }
        lines = true;
    }
    // `none` with a line is invalid; a shorthand without a line sets none
    match (lines, none) {
        (true, true) => None,
        (false, false) if !other => None,
        _ => Some(decoration),
    }
}
