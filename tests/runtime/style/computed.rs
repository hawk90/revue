//! Computed style tests

use revue::style::{Color, ComputedStyle, Style};

#[test]
fn test_computed_style_new() {
    let computed = ComputedStyle::new();
    let _ = computed.style.color();
}

#[test]
fn test_computed_style_default() {
    let computed = ComputedStyle::default();
    let _ = computed.style.color();
}

#[test]
fn test_computed_style_compute_no_parent() {
    let style = Style::default();
    let computed = ComputedStyle::compute(style, None);
    let _ = computed.style.color();
}

#[test]
fn test_computed_style_compute_with_parent() {
    let mut parent_style = Style::default();
    parent_style.visual.color = Color::RED;
    let parent = ComputedStyle {
        style: parent_style,
    };

    let child_style = Style::default();
    let computed = ComputedStyle::compute(child_style, Some(&parent));

    assert_eq!(computed.style.color(), Color::RED);
}

#[test]
fn test_computed_style_compute_child_overrides_parent() {
    let mut parent_style = Style::default();
    parent_style.visual.color = Color::RED;
    let parent = ComputedStyle {
        style: parent_style,
    };

    let mut child_style = Style::default();
    child_style.visual.color = Color::BLUE;
    let computed = ComputedStyle::compute(child_style, Some(&parent));

    assert_eq!(computed.style.color(), Color::BLUE);
}

#[test]
fn test_computed_style_clone() {
    let computed = ComputedStyle::new();
    let cloned = computed.clone();
    let _ = cloned.style.color();
}

#[test]
fn test_computed_style_debug() {
    let computed = ComputedStyle::new();
    let debug = format!("{:?}", computed);
    assert!(debug.contains("ComputedStyle"));
}

#[test]
fn test_computed_style_inheritance_chain() {
    let mut grandparent_style = Style::default();
    grandparent_style.visual.color = Color::RED;
    let grandparent = ComputedStyle {
        style: grandparent_style,
    };

    let parent_style = Style::default();
    let parent = ComputedStyle::compute(parent_style, Some(&grandparent));

    let child_style = Style::default();
    let child = ComputedStyle::compute(child_style, Some(&parent));

    assert_eq!(child.style.color(), Color::RED);
}

/// A style with every field away from its default. The struct literals name
/// every field, so a new field fails to compile here until it is added.
fn every_field_set() -> Style {
    use revue::style::{
        AlignItems, AlignSelf, BorderStyle, Display, FlexDirection, FlexWrap, FontWeight,
        GridPlacement, GridTemplate, GridTrack, JustifyContent, LayoutStyle, Overflow, Position,
        Size, SizingStyle, Spacing, SpacingStyle, TextAlign, TextDecoration, VisualStyle,
    };
    Style {
        layout: LayoutStyle {
            display: Display::Grid,
            position: Position::Absolute,
            flex_direction: FlexDirection::Column,
            justify_content: JustifyContent::Center,
            align_items: AlignItems::End,
            flex_grow: 2.0,
            flex_wrap: FlexWrap::Wrap,
            align_self: AlignSelf::Center,
            order: 3,
            gap: Some(1),
            column_gap: Some(2),
            row_gap: Some(3),
            grid_template_columns: GridTemplate::new(vec![GridTrack::Fixed(4)]),
            grid_template_rows: GridTemplate::new(vec![GridTrack::Fr(1.0)]),
            grid_column: GridPlacement::line(2),
            grid_row: GridPlacement::span(2),
        },
        spacing: SpacingStyle {
            padding: Spacing::all(1),
            margin: Spacing::all(2),
            top: Some(1),
            right: Some(2),
            bottom: Some(3),
            left: Some(4),
        },
        sizing: SizingStyle {
            width: Size::Fixed(10),
            height: Size::Fixed(5),
            min_width: Size::Fixed(1),
            max_width: Size::Fixed(20),
            min_height: Size::Fixed(2),
            max_height: Size::Percent(50.0),
        },
        visual: VisualStyle {
            border_style: Some(BorderStyle::Rounded),
            border_color: Color::BLUE,
            color: Color::GREEN,
            background: Color::RED,
            opacity: 0.5,
            visible: false,
            z_index: 7,
            text_align: TextAlign::Right,
            font_weight: FontWeight::Bold,
            text_decoration: TextDecoration {
                underline: true,
                line_through: true,
            },
            overflow: Overflow::Hidden,
        },
    }
}

#[test]
fn every_field_the_child_sets_survives_inheritance() {
    let child = every_field_set();
    assert_eq!(child.with_inheritance(&Style::default()), child);
    // Over a parent that sets everything too, the child still wins
    let mut parent = every_field_set();
    parent.visual.text_align = revue::style::TextAlign::Center;
    parent.visual.color = Color::WHITE;
    assert_eq!(child.with_inheritance(&parent), child);
    let parent = ComputedStyle { style: parent };
    assert_eq!(
        ComputedStyle::compute(child.clone(), Some(&parent)).style,
        child
    );
}

#[test]
fn a_child_that_sets_nothing_takes_only_the_inherited_fields() {
    let parent = every_field_set();
    let got = Style::default().with_inheritance(&parent);
    let mut want = Style::default();
    want.visual.color = parent.visual.color;
    want.visual.opacity = parent.visual.opacity;
    want.visual.visible = parent.visual.visible;
    want.visual.text_align = parent.visual.text_align;
    want.visual.font_weight = parent.visual.font_weight;
    assert_eq!(got, want);
}
