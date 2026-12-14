//! Tests for the CSS value parsers: sizes, grid templates and placements,
//! and spacing shorthands. Colors are tested through `apply` in
//! tests/runtime/style/parser/values.rs

use super::*;
use crate::style::{GridTrack, Size, Style};

#[test]
fn test_parse_size() {
    assert_eq!(parse_size("auto"), Some(Size::Auto));
    assert_eq!(parse_size("100"), Some(Size::Fixed(100)));
    assert_eq!(parse_size("100px"), Some(Size::Fixed(100)));
    assert_eq!(parse_size("50%"), Some(Size::Percent(50.0)));
}

#[test]
fn test_parse_grid_template() {
    assert_eq!(
        parse_grid_template("1fr 2fr 1fr").unwrap().tracks,
        vec![GridTrack::Fr(1.0), GridTrack::Fr(2.0), GridTrack::Fr(1.0)]
    );
}

#[test]
fn test_parse_grid_template_mixed() {
    assert_eq!(
        parse_grid_template("100px auto 1fr").unwrap().tracks,
        vec![GridTrack::Fixed(100), GridTrack::Auto, GridTrack::Fr(1.0)]
    );
}

#[test]
fn test_parse_grid_placement_line() {
    let placement = parse_grid_placement("2").unwrap();
    assert_eq!(placement.start, 2);
    assert_eq!(placement.end, 0);
}

#[test]
fn test_parse_grid_placement_span() {
    let placement = parse_grid_placement("span 3").unwrap();
    assert_eq!(placement.start, 0);
    assert_eq!(placement.end, -3);
}

#[test]
fn test_parse_grid_placement_range() {
    let placement = parse_grid_placement("1 / 4").unwrap();
    assert_eq!(placement.start, 1);
    assert_eq!(placement.end, 4);
}

#[test]
fn test_parse_grid_template_repeat() {
    assert_eq!(
        parse_grid_template("repeat(3, 1fr)").unwrap().tracks,
        vec![GridTrack::Fr(1.0); 3]
    );
}

#[test]
fn test_parse_grid_template_repeat_fixed() {
    assert_eq!(
        parse_grid_template("repeat(2, 100px)").unwrap().tracks,
        vec![GridTrack::Fixed(100); 2]
    );
}

#[test]
fn test_parse_grid_template_minmax() {
    // minmax(min, max) becomes its max track (#1942)
    assert_eq!(
        parse_grid_template("minmax(100px, 2fr)").unwrap().tracks,
        vec![GridTrack::Fr(2.0)]
    );
    assert_eq!(
        parse_grid_template("minmax(1fr, 30px)").unwrap().tracks,
        vec![GridTrack::Fixed(30)]
    );
}

#[test]
fn test_parse_grid_template_repeat_with_minmax() {
    assert_eq!(
        parse_grid_template("repeat(2, minmax(50px, 3fr))")
            .unwrap()
            .tracks,
        vec![GridTrack::Fr(3.0); 2]
    );
}

#[test]
fn test_parse_grid_template_complex() {
    assert_eq!(
        parse_grid_template("100px repeat(2, 1fr) auto")
            .unwrap()
            .tracks,
        vec![
            GridTrack::Fixed(100),
            GridTrack::Fr(1.0),
            GridTrack::Fr(1.0),
            GridTrack::Auto
        ]
    );
}

#[test]
fn test_parse_grid_template_whitespace() {
    assert_eq!(
        parse_grid_template("  1fr   2fr   ").unwrap().tracks,
        vec![GridTrack::Fr(1.0), GridTrack::Fr(2.0)]
    );
}

#[test]
fn test_parse_repeat_function_invalid() {
    // Test that invalid repeat() returns None through parse_grid_template
    assert!(parse_grid_template("repeat(abc, 1fr)").is_none());
}

#[test]
fn test_parse_minmax_function_invalid() {
    // Test that invalid minmax() is handled
    assert!(parse_grid_template("minmax(100px)").is_none()); // Missing second arg
}

#[test]
fn test_parse_spacing_one_value() {
    // padding: 10px -> all sides
    let spacing = parse_spacing("10px").unwrap();
    assert_eq!(spacing.top, 10);
    assert_eq!(spacing.right, 10);
    assert_eq!(spacing.bottom, 10);
    assert_eq!(spacing.left, 10);
}

#[test]
fn test_parse_spacing_one_value_no_unit() {
    // padding: 10 -> all sides
    let spacing = parse_spacing("10").unwrap();
    assert_eq!(spacing.top, 10);
    assert_eq!(spacing.right, 10);
    assert_eq!(spacing.bottom, 10);
    assert_eq!(spacing.left, 10);
}

#[test]
fn test_parse_spacing_two_values() {
    // padding: 10px 20px -> top/bottom: 10, left/right: 20
    let spacing = parse_spacing("10px 20px").unwrap();
    assert_eq!(spacing.top, 10);
    assert_eq!(spacing.right, 20);
    assert_eq!(spacing.bottom, 10);
    assert_eq!(spacing.left, 20);
}

#[test]
fn test_parse_spacing_three_values() {
    // padding: 10px 20px 5px -> top: 10, left/right: 20, bottom: 5
    let spacing = parse_spacing("10px 20px 5px").unwrap();
    assert_eq!(spacing.top, 10);
    assert_eq!(spacing.right, 20);
    assert_eq!(spacing.bottom, 5);
    assert_eq!(spacing.left, 20);
}

#[test]
fn test_parse_spacing_four_values() {
    // padding: 10px 20px 15px 25px
    let spacing = parse_spacing("10px 20px 15px 25px").unwrap();
    assert_eq!(spacing.top, 10);
    assert_eq!(spacing.right, 20);
    assert_eq!(spacing.bottom, 15);
    assert_eq!(spacing.left, 25);
}

#[test]
fn test_parse_spacing_with_extra_whitespace() {
    // Extra whitespace should be handled correctly
    let spacing = parse_spacing("  10px   20px  ").unwrap();
    assert_eq!(spacing.top, 10);
    assert_eq!(spacing.right, 20);
    assert_eq!(spacing.bottom, 10);
    assert_eq!(spacing.left, 20);
}

#[test]
fn test_parse_spacing_invalid() {
    // Empty string
    assert!(parse_spacing("").is_none());

    // Too many values (5+)
    assert!(parse_spacing("10 20 30 40 50").is_none());
}

#[test]
fn test_apply_padding_shorthand() {
    // Test that shorthand padding works through CSS parser
    let css = r#"
        .box {
            padding: 10px 20px;
        }
    "#;
    let sheet = parse(css).unwrap();
    let style = sheet.apply(".box", &Style::default());

    assert_eq!(style.spacing.padding.top, 10);
    assert_eq!(style.spacing.padding.right, 20);
    assert_eq!(style.spacing.padding.bottom, 10);
    assert_eq!(style.spacing.padding.left, 20);
}

#[test]
fn test_apply_margin_shorthand() {
    // Test that shorthand margin works through CSS parser
    let css = r#"
        .box {
            margin: 5 10 15 20;
        }
    "#;
    let sheet = parse(css).unwrap();
    let style = sheet.apply(".box", &Style::default());

    assert_eq!(style.spacing.margin.top, 5);
    assert_eq!(style.spacing.margin.right, 10);
    assert_eq!(style.spacing.margin.bottom, 15);
    assert_eq!(style.spacing.margin.left, 20);
}

#[test]
fn test_apply_padding_three_values() {
    let css = r#"
        .box {
            padding: 10 20 5;
        }
    "#;
    let sheet = parse(css).unwrap();
    let style = sheet.apply(".box", &Style::default());

    assert_eq!(style.spacing.padding.top, 10);
    assert_eq!(style.spacing.padding.right, 20);
    assert_eq!(style.spacing.padding.bottom, 5);
    assert_eq!(style.spacing.padding.left, 20);
}
