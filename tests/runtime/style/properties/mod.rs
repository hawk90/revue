//! Properties tests

mod spacing;

use revue::style::{Color, Display, FlexDirection, FontWeight, Size, Spacing, Style, TextAlign};

#[test]
fn test_style_default() {
    let style = Style::default();
    assert_eq!(style.layout.display, Display::Flex);
    assert_eq!(style.layout.flex_direction, FlexDirection::Row);
    assert_eq!(style.visual.opacity, 1.0);
    assert!(style.visual.visible);
    assert_eq!(style.sizing.width, Size::Auto);
    assert_eq!(Size::default(), Size::Auto);
}

#[test]
fn test_style_inherit() {
    let mut parent = Style::default();
    parent.visual.color = Color::RED;
    parent.visual.opacity = 0.8;
    parent.visual.visible = false;
    parent.visual.text_align = TextAlign::Center;
    parent.visual.font_weight = FontWeight::Bold;
    parent.visual.background = Color::BLUE;
    parent.spacing.padding = Spacing::all(10);
    parent.layout.display = Display::Grid;
    parent.sizing.width = Size::Fixed(4);

    let inherited = Style::inherit(&parent);

    assert_eq!(inherited.visual.color, Color::RED);
    assert_eq!(inherited.visual.opacity, 0.8);
    assert!(!inherited.visual.visible);
    assert_eq!(inherited.visual.text_align, TextAlign::Center);
    assert_eq!(inherited.visual.font_weight, FontWeight::Bold);

    assert_eq!(inherited.visual.background, Color::default());
    assert_eq!(inherited.spacing.padding, Spacing::default());
    assert_eq!(inherited.layout.display, Display::Flex);
    assert_eq!(inherited.sizing.width, Size::Auto);
}

#[test]
fn test_style_with_inheritance() {
    let mut parent = Style::default();
    parent.visual.color = Color::RED;
    parent.visual.opacity = 0.8;

    let mut child = Style::default();
    child.visual.color = Color::GREEN;
    child.spacing.padding = Spacing::all(5);

    let result = child.with_inheritance(&parent);

    assert_eq!(result.visual.color, Color::GREEN);
    assert_eq!(result.visual.opacity, 0.8);
    assert_eq!(result.spacing.padding, Spacing::all(5));
}

#[test]
fn test_style_inherit_chain() {
    let mut grandparent = Style::default();
    grandparent.visual.color = Color::RED;

    let parent = Style::inherit(&grandparent);
    assert_eq!(parent.visual.color, Color::RED);

    let child = Style::inherit(&parent);
    assert_eq!(child.visual.color, Color::RED);
}

// =============================================================================
// with_inheritance: every field the child sets wins over the parent (#1861)
// =============================================================================

#[test]
fn test_with_inheritance_keeps_each_field_the_child_sets() {
    use revue::style::{
        AlignItems, BorderStyle, GridPlacement, GridTemplate, GridTrack, JustifyContent, Position,
    };

    let mut parent = Style::default();
    parent.visual.color = Color::RED;
    parent.visual.opacity = 0.5;
    parent.visual.visible = false;

    let mut child = Style::default();
    child.layout.display = Display::Grid;
    child.layout.position = Position::Absolute;
    child.layout.flex_direction = FlexDirection::Column;
    child.layout.justify_content = JustifyContent::SpaceBetween;
    child.layout.align_items = AlignItems::Center;
    child.layout.gap = Some(1);
    child.layout.column_gap = Some(2);
    child.layout.row_gap = Some(3);
    child.layout.grid_template_columns = GridTemplate::new(vec![GridTrack::Fr(1.0)]);
    child.layout.grid_template_rows = GridTemplate::new(vec![GridTrack::Fixed(4)]);
    child.layout.grid_column = GridPlacement::line(2);
    child.layout.grid_row = GridPlacement::span(3);
    child.spacing.top = Some(5);
    child.spacing.right = Some(6);
    child.spacing.bottom = Some(7);
    child.spacing.left = Some(8);
    child.spacing.margin = Spacing::all(9);
    child.sizing.width = Size::Fixed(10);
    child.sizing.height = Size::Fixed(11);
    child.sizing.min_width = Size::Fixed(12);
    child.sizing.min_height = Size::Fixed(13);
    child.sizing.max_width = Size::Fixed(14);
    child.sizing.max_height = Size::Fixed(15);
    child.visual.border_style = Some(BorderStyle::Double);
    child.visual.border_color = Color::BLUE;
    child.visual.background = Color::YELLOW;
    child.visual.opacity = 0.25;
    child.visual.z_index = -2;

    let result = child.with_inheritance(&parent);
    assert_eq!(result.layout.display, Display::Grid);
    assert_eq!(result.layout.position, Position::Absolute);
    assert_eq!(result.layout.flex_direction, FlexDirection::Column);
    assert_eq!(result.layout.justify_content, JustifyContent::SpaceBetween);
    assert_eq!(result.layout.align_items, AlignItems::Center);
    assert_eq!(result.layout.gap, Some(1));
    assert_eq!(result.layout.column_gap, Some(2));
    assert_eq!(result.layout.row_gap, Some(3));
    assert_eq!(
        result.layout.grid_template_columns.tracks,
        vec![GridTrack::Fr(1.0)]
    );
    assert_eq!(
        result.layout.grid_template_rows.tracks,
        vec![GridTrack::Fixed(4)]
    );
    assert_eq!(result.layout.grid_column, GridPlacement::line(2));
    assert_eq!(result.layout.grid_row, GridPlacement::span(3));
    assert_eq!(result.spacing.top, Some(5));
    assert_eq!(result.spacing.right, Some(6));
    assert_eq!(result.spacing.bottom, Some(7));
    assert_eq!(result.spacing.left, Some(8));
    assert_eq!(result.spacing.margin, Spacing::all(9));
    assert_eq!(result.sizing.width, Size::Fixed(10));
    assert_eq!(result.sizing.height, Size::Fixed(11));
    assert_eq!(result.sizing.min_width, Size::Fixed(12));
    assert_eq!(result.sizing.min_height, Size::Fixed(13));
    assert_eq!(result.sizing.max_width, Size::Fixed(14));
    assert_eq!(result.sizing.max_height, Size::Fixed(15));
    assert_eq!(result.visual.border_style, Some(BorderStyle::Double));
    assert_eq!(result.visual.border_color, Color::BLUE);
    assert_eq!(result.visual.background, Color::YELLOW);
    assert_eq!(result.visual.opacity, 0.25);
    // Inherited from the parent: the child left it at the default
    assert_eq!(result.visual.color, Color::RED);
    assert!(!result.visual.visible);
    assert_eq!(result.visual.z_index, -2);
}

#[test]
fn test_with_inheritance_child_can_hide_a_visible_parent() {
    let mut child = Style::default();
    child.visual.visible = false;
    assert!(!child.with_inheritance(&Style::default()).visual.visible);
}

// =============================================================================
// Color::is_default and apply_opacity (#1861)
// =============================================================================

#[test]
fn test_color_is_default_only_for_all_zero() {
    assert!(Color::default().is_default());
    assert!(!Color::rgba(1, 0, 0, 0).is_default());
    assert!(!Color::rgba(0, 1, 0, 0).is_default());
    assert!(!Color::rgba(0, 0, 1, 0).is_default());
    assert!(!Color::rgba(0, 0, 0, 1).is_default());
}

#[test]
fn test_apply_opacity_hides_below_half_and_dims_below_one() {
    use revue::render::Modifier;
    use revue::style::apply_opacity;

    for opacity in [-1.0, 0.0, 0.49] {
        let mut m = Modifier::empty();
        assert!(!apply_opacity(opacity, &mut m), "{opacity}");
        assert_eq!(m, Modifier::empty(), "{opacity}");
    }
    for opacity in [0.5, 0.99] {
        let mut m = Modifier::BOLD;
        assert!(apply_opacity(opacity, &mut m), "{opacity}");
        assert_eq!(m, Modifier::BOLD | Modifier::DIM, "{opacity}");
    }
    for opacity in [1.0, 2.0] {
        let mut m = Modifier::empty();
        assert!(apply_opacity(opacity, &mut m), "{opacity}");
        assert_eq!(m, Modifier::empty(), "{opacity}");
    }
}
