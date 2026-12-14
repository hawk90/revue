//! Parser tests

use revue::style::{
    parse_css, AlignItems, AlignSelf, AnimationDirection, AnimationFillMode, BorderStyle, Color,
    Display, FlexDirection, FlexWrap, FontWeight, GridTrack, JustifyContent, Overflow, Position,
    Size, Spacing, Style, TextAlign,
};
use revue::testing::MockTime;
use serial_test::serial;
use std::time::Duration;

mod properties;
mod values;

#[test]
fn test_parse_empty() {
    let sheet = parse_css("").unwrap();
    assert!(sheet.rules.is_empty());
    assert!(sheet.variables.is_empty());
}

#[test]
fn test_parse_simple_rule() {
    let css = ".button { color: red; }";
    let sheet = parse_css(css).unwrap();

    assert_eq!(sheet.rules.len(), 1);
    assert_eq!(sheet.rules[0].selector, ".button");
    assert_eq!(sheet.rules[0].declarations.len(), 1);
    assert_eq!(sheet.rules[0].declarations[0].property, "color");
    assert_eq!(sheet.rules[0].declarations[0].value, "red");
}

#[test]
fn test_parse_multiple_declarations() {
    let css = ".box { width: 100; height: 50; padding: 4; }";
    let sheet = parse_css(css).unwrap();

    // In source order
    let pairs: Vec<(&str, &str)> = sheet.rules[0]
        .declarations
        .iter()
        .map(|d| (d.property.as_str(), d.value.as_str()))
        .collect();
    assert_eq!(
        pairs,
        [("width", "100"), ("height", "50"), ("padding", "4")]
    );
}

#[test]
fn test_parse_css_variables() {
    let css = r#"
        :root {
            --primary: #ff0000;
            --spacing: 8;
        }
        .button { color: var(--primary); }
    "#;
    let sheet = parse_css(css).unwrap();

    assert_eq!(
        sheet.variables.get("--primary"),
        Some(&"#ff0000".to_string())
    );
    assert_eq!(sheet.variables.get("--spacing"), Some(&"8".to_string()));
    assert_eq!(sheet.rules.len(), 1);

    assert_eq!(sheet.variable("--primary"), Some("#ff0000"));
    assert_eq!(sheet.variable("--spacing"), Some("8"));
    assert_eq!(sheet.variable("--missing"), None);
}

#[test]
fn test_parse_comments() {
    let css = r#"
        /* This is a comment */
        .box {
            /* Another comment */
            width: 100;
        }
    "#;
    let sheet = parse_css(css).unwrap();
    assert_eq!(sheet.rules.len(), 1);
    assert_eq!(sheet.rules[0].declarations.len(), 1);
}

#[test]
fn test_apply_stylesheet() {
    let css = r#"
        .container {
            display: block;
            flex-direction: column;
            width: 200;
            padding: 10;
        }
    "#;
    let sheet = parse_css(css).unwrap();
    let style = sheet.apply(".container", &Style::default());

    // Every expected value differs from the default
    assert_eq!(style.layout.display, Display::Block);
    assert_eq!(style.layout.flex_direction, FlexDirection::Column);
    assert_eq!(style.sizing.width, Size::Fixed(200));
    assert_eq!(style.spacing.padding, Spacing::all(10));
}

#[test]
fn test_apply_with_variables() {
    let css = r#"
        :root {
            --primary: #ff0000;
        }
        .text { color: var(--primary); }
    "#;
    let sheet = parse_css(css).unwrap();
    let style = sheet.apply(".text", &Style::default());

    assert_eq!(style.visual.color, Color::RED);
}

#[test]
fn test_apply_grid_properties() {
    let css = r#"
        .grid {
            display: grid;
            grid-template-columns: 1fr 2fr;
            grid-template-rows: auto 100px;
        }
    "#;
    let sheet = parse_css(css).unwrap();
    let style = sheet.apply(".grid", &Style::default());

    assert_eq!(style.layout.display, Display::Grid);
    assert_eq!(
        style.layout.grid_template_columns.tracks,
        vec![GridTrack::Fr(1.0), GridTrack::Fr(2.0)]
    );
    assert_eq!(
        style.layout.grid_template_rows.tracks,
        vec![GridTrack::Auto, GridTrack::Fixed(100)]
    );
}

#[test]
fn test_apply_position_properties() {
    let css = r#"
        .modal {
            position: absolute;
            top: 10;
            left: 20;
            z-index: 100;
        }
    "#;
    let sheet = parse_css(css).unwrap();
    let style = sheet.apply(".modal", &Style::default());

    assert_eq!(style.layout.position, Position::Absolute);
    assert_eq!(style.spacing.top, Some(10));
    assert_eq!(style.spacing.left, Some(20));
    assert_eq!(style.visual.z_index, 100);
}

// =====================================================
// @keyframes parsing tests
// =====================================================

#[test]
fn test_parse_keyframes_from_to() {
    let css = r#"
        @keyframes fadeIn {
            from { opacity: 0; }
            to { opacity: 1; }
        }
    "#;
    let sheet = parse_css(css).unwrap();

    assert!(sheet.keyframes.contains_key("fadeIn"));
    let def = sheet.keyframes_definition("fadeIn").unwrap();
    assert_eq!(def.name, "fadeIn");
    assert_eq!(def.keyframes.len(), 2);
    assert_eq!(def.keyframes[0].percent, 0);
    assert_eq!(def.keyframes[0].declarations[0].property, "opacity");
    assert_eq!(def.keyframes[0].declarations[0].value, "0");
    assert_eq!(def.keyframes[1].percent, 100);
    assert_eq!(def.keyframes[1].declarations[0].property, "opacity");
    assert_eq!(def.keyframes[1].declarations[0].value, "1");
}

#[test]
fn test_parse_keyframes_percentages() {
    let css = r#"
        @keyframes slideIn {
            0% { opacity: 0; }
            50% { opacity: 0.5; }
            100% { opacity: 1; }
        }
    "#;
    let sheet = parse_css(css).unwrap();

    let def = sheet.keyframes_definition("slideIn").unwrap();
    assert_eq!(def.keyframes.len(), 3);
    assert_eq!(def.keyframes[0].percent, 0);
    assert_eq!(def.keyframes[1].percent, 50);
    assert_eq!(def.keyframes[2].percent, 100);
}

#[test]
fn test_parse_keyframes_multiple_declarations() {
    let css = r#"
        @keyframes complex {
            from { opacity: 0; x: -20; }
            to { opacity: 1; x: 0; }
        }
    "#;
    let sheet = parse_css(css).unwrap();

    let def = sheet.keyframes_definition("complex").unwrap();
    assert_eq!(def.keyframes[0].declarations.len(), 2);
    assert_eq!(def.keyframes[0].declarations[0].property, "opacity");
    assert_eq!(def.keyframes[0].declarations[1].property, "x");
}

#[test]
fn test_parse_keyframes_empty_body() {
    let css = r#"
        @keyframes empty {
        }
    "#;
    let sheet = parse_css(css).unwrap();

    let def = sheet.keyframes_definition("empty").unwrap();
    assert_eq!(def.keyframes.len(), 0);
}

#[test]
fn test_parse_keyframes_missing_name() {
    let css = "@keyframes { from { opacity: 0; } }";
    let result = parse_css(css);
    assert!(result.is_err());
}

#[test]
fn test_parse_keyframes_with_rules() {
    let css = r#"
        .button { color: red; }

        @keyframes fadeIn {
            from { opacity: 0; }
            to { opacity: 1; }
        }

        .text { color: blue; }
    "#;
    let sheet = parse_css(css).unwrap();

    assert_eq!(sheet.rules.len(), 2);
    assert_eq!(sheet.rules[0].selector, ".button");
    assert_eq!(sheet.rules[1].selector, ".text");
    assert!(sheet.keyframes.contains_key("fadeIn"));
}

#[test]
fn test_parse_multiple_keyframes() {
    let css = r#"
        @keyframes fadeIn {
            from { opacity: 0; }
            to { opacity: 1; }
        }
        @keyframes slideUp {
            from { y: 100; }
            to { y: 0; }
        }
    "#;
    let sheet = parse_css(css).unwrap();

    assert_eq!(sheet.keyframes.len(), 2);
    assert!(sheet.keyframes.contains_key("fadeIn"));
    assert!(sheet.keyframes.contains_key("slideUp"));
}

// =====================================================
// animation shorthand/longhand parsing tests
// =====================================================

#[test]
fn test_animation_shorthand_resolves_to_keyframe_animation() {
    let css = r#"
        @keyframes fadeIn {
            from { opacity: 0; }
            to { opacity: 1; }
        }
        .box {
            animation: fadeIn 0.3s ease-in-out;
        }
    "#;
    let sheet = parse_css(css).unwrap();
    let anim = sheet.animation(".box");

    assert!(anim.is_some());
    let anim = anim.unwrap();
    assert_eq!(anim.name(), "fadeIn");
    assert_eq!(anim.duration, Duration::from_millis(300));
}

#[test]
fn test_animation_shorthand_with_iterations() {
    let css = r#"
        @keyframes pulse {
            from { opacity: 1; }
            to { opacity: 0.5; }
        }
        .pulse {
            animation: pulse 1s ease-in infinite alternate;
        }
    "#;
    let sheet = parse_css(css).unwrap();
    let anim = sheet.animation(".pulse").unwrap();

    assert_eq!(anim.name(), "pulse");
    assert_eq!(anim.duration, Duration::from_secs(1));
    assert_eq!(anim.iterations, 0); // 0 = infinite
    assert_eq!(anim.direction, AnimationDirection::Alternate);
}

#[test]
fn test_animation_longhand_properties() {
    let css = r#"
        @keyframes slideIn {
            0% { x: -100; }
            100% { x: 0; }
        }
        .slide {
            animation-name: slideIn;
            animation-duration: 500ms;
            animation-timing-function: ease-out;
            animation-delay: 100ms;
            animation-iteration-count: 3;
            animation-direction: reverse;
            animation-fill-mode: forwards;
        }
    "#;
    let sheet = parse_css(css).unwrap();
    let anim = sheet.animation(".slide").unwrap();

    assert_eq!(anim.name(), "slideIn");
    assert_eq!(anim.duration, Duration::from_millis(500));
    assert_eq!(anim.delay, Duration::from_millis(100));
    assert_eq!(anim.iterations, 3);
    assert_eq!(anim.direction, AnimationDirection::Reverse);
    assert_eq!(anim.fill_mode, AnimationFillMode::Forwards);
}

#[test]
fn test_animation_nonexistent_keyframes_returns_none() {
    let css = r#"
        .box {
            animation: nonexistent 1s;
        }
    "#;
    let sheet = parse_css(css).unwrap();
    assert!(sheet.animation(".box").is_none());
}

#[test]
fn test_animation_no_animation_property_returns_none() {
    let css = r#"
        @keyframes fadeIn {
            from { opacity: 0; }
            to { opacity: 1; }
        }
        .box { color: red; }
    "#;
    let sheet = parse_css(css).unwrap();
    assert!(sheet.animation(".box").is_none());
}

// =====================================================
// StyleSheet::animation() resolution tests
// =====================================================

/// Serial: reduced motion, a global, would finish the animation at once
#[test]
#[serial]
fn test_stylesheet_animation_builds_keyframes() {
    let css = r#"
        @keyframes fadeSlide {
            0% { opacity: 0; x: -20; }
            50% { opacity: 1; x: 10; }
            100% { opacity: 1; x: 0; }
        }
        .animated {
            animation: fadeSlide 500ms linear;
        }
    "#;
    let sheet = parse_css(css).unwrap();
    let time = MockTime::new();
    let _clock = time.install();
    let mut anim = sheet.animation(".animated").unwrap();

    anim.start();
    // Each property follows its own stops: halfway to 50%, at 50%, at the end
    let mut at = |millis: u64| {
        time.advance_ms(millis);
        (anim.get("opacity"), anim.get("x"))
    };
    assert_eq!(at(0), (0.0, -20.0));
    assert_eq!(at(125), (0.5, -5.0));
    assert_eq!(at(125), (1.0, 10.0));
    assert_eq!(at(250), (1.0, 0.0));
}

#[test]
fn test_stylesheet_animation_fill_mode_both() {
    let css = r#"
        @keyframes grow {
            from { scale: 0; }
            to { scale: 1; }
        }
        .grow {
            animation: grow 1s both;
        }
    "#;
    let sheet = parse_css(css).unwrap();
    let anim = sheet.animation(".grow").unwrap();

    assert_eq!(anim.fill_mode, AnimationFillMode::Both);
}

// =====================================================
// merge() with keyframes tests
// =====================================================

#[test]
fn test_merge_stylesheets_with_keyframes() {
    let css1 = r#"
        @keyframes fadeIn {
            from { opacity: 0; }
            to { opacity: 1; }
        }
    "#;
    let css2 = r#"
        @keyframes slideUp {
            from { y: 100; }
            to { y: 0; }
        }
    "#;
    let mut sheet1 = parse_css(css1).unwrap();
    let sheet2 = parse_css(css2).unwrap();

    sheet1.merge(sheet2);

    assert_eq!(sheet1.keyframes.len(), 2);
    assert!(sheet1.keyframes.contains_key("fadeIn"));
    assert!(sheet1.keyframes.contains_key("slideUp"));
}

#[test]
fn test_keyframes_definition_accessor() {
    let css = r#"
        @keyframes bounce {
            0% { y: 0; }
            50% { y: -20; }
            100% { y: 0; }
        }
    "#;
    let sheet = parse_css(css).unwrap();

    assert!(sheet.keyframes_definition("bounce").is_some());
    assert!(sheet.keyframes_definition("nonexistent").is_none());
}

// =====================================================
// animation shorthand edge cases (#1861)
// =====================================================

#[test]
fn test_animation_shorthand_second_duration_is_delay() {
    let css = r#"
        @keyframes fade { from { opacity: 0; } to { opacity: 1; } }
        .box { animation: fade 2s 250ms; }
    "#;
    let anim = parse_css(css).unwrap().animation(".box").unwrap();
    assert_eq!(anim.duration, Duration::from_secs(2));
    assert_eq!(anim.delay, Duration::from_millis(250));
}

#[test]
fn test_animation_shorthand_first_unknown_token_is_the_name() {
    let css = r#"
        @keyframes fade { from { opacity: 0; } to { opacity: 1; } }
        @keyframes other { from { opacity: 0; } to { opacity: 1; } }
        .box { animation: fade other 1s; }
    "#;
    let anim = parse_css(css).unwrap().animation(".box").unwrap();
    assert_eq!(anim.name(), "fade");
}

#[test]
fn test_animation_shorthand_none_after_name_is_fill_mode() {
    let css = r#"
        @keyframes fade { from { opacity: 0; } to { opacity: 1; } }
        .box { animation: fade 1s none; }
    "#;
    let anim = parse_css(css).unwrap().animation(".box").unwrap();
    assert_eq!(anim.name(), "fade");
    assert_eq!(anim.fill_mode, AnimationFillMode::None);
}

#[test]
fn test_animation_shorthand_none_alone_resolves_nothing() {
    let css = r#"
        @keyframes fade { from { opacity: 0; } to { opacity: 1; } }
        .box { animation: none; }
    "#;
    assert!(parse_css(css).unwrap().animation(".box").is_none());
}

#[test]
fn test_animation_keyframe_values_accept_px_and_percent_and_skip_others() {
    let css = r#"
        @keyframes move {
            from { x: 10px; y: 50%; w: 2.5; c: red; h: px; n: NaN; i: inf; j: 1e400px; k: -infinity%; }
            to { x: 0; }
        }
        .box { animation: move 1s backwards; }
    "#;
    // Not started, fill-mode backwards: get() reads the first keyframe
    let mut anim = parse_css(css).unwrap().animation(".box").unwrap();
    assert_eq!(anim.get("x"), 10.0);
    assert_eq!(anim.get("y"), 0.5);
    assert_eq!(anim.get("w"), 2.5);
    // Values that are not numbers are left out of the keyframe
    assert_eq!(anim.get("c"), 0.0);
    assert_eq!(anim.get("h"), 0.0);
    // So are numbers that are not finite (#1988)
    for property in ["n", "i", "j", "k"] {
        assert_eq!(anim.get(property), 0.0, "{property}");
    }
}

// =====================================================
// apply: values that do not parse, and rarely used properties (#1861)
// =====================================================

fn apply_to(base: &Style, declarations: &str) -> Style {
    let sheet = parse_css(&format!(".x {{ {declarations} }}")).unwrap();
    sheet.apply(".x", base)
}

#[test]
fn test_apply_flex_grow_clamps_negative_and_ignores_garbage() {
    assert_eq!(
        apply_to(&Style::default(), "flex-grow: 2.5;")
            .layout
            .flex_grow,
        2.5
    );
    assert_eq!(
        apply_to(&Style::default(), "flex-grow: -1;")
            .layout
            .flex_grow,
        0.0
    );
    let mut base = Style::default();
    base.layout.flex_grow = 3.0;
    assert_eq!(apply_to(&base, "flex-grow: lots;").layout.flex_grow, 3.0);
}

#[test]
fn test_apply_invalid_order_and_gaps_keep_the_base_value() {
    let mut base = Style::default();
    base.layout.order = 4;
    base.layout.gap = Some(1);
    base.layout.column_gap = Some(2);
    base.layout.row_gap = Some(3);
    let style = apply_to(
        &base,
        "order: first; gap: wide; column-gap: -1; row-gap: 2.5;",
    );
    assert_eq!(style.layout.order, 4);
    assert_eq!(style.layout.gap, Some(1));
    assert_eq!(style.layout.column_gap, Some(2));
    assert_eq!(style.layout.row_gap, Some(3));

    let style = apply_to(&base, "order: -2; gap: 5; column-gap: 6; row-gap: 7;");
    assert_eq!(style.layout.order, -2);
    assert_eq!(style.layout.gap, Some(5));
    assert_eq!(style.layout.column_gap, Some(6));
    assert_eq!(style.layout.row_gap, Some(7));
}

#[test]
fn gaps_take_px_like_every_other_length() {
    let style = apply_to(
        &Style::default(),
        "gap: 2px; column-gap: 1px; row-gap: 3 px;",
    );
    assert_eq!(style.layout.gap, Some(2));
    assert_eq!(style.layout.column_gap, Some(1));
    assert_eq!(style.layout.row_gap, Some(3));

    // A unit other than px is still not a cell count
    let mut base = Style::default();
    base.layout.gap = Some(4);
    let style = apply_to(&base, "gap: 2em; column-gap: px;");
    assert_eq!(style.layout.gap, Some(4));
    assert_eq!(style.layout.column_gap, None);
}

#[test]
fn test_apply_all_four_offsets_and_invalid_offsets() {
    let style = apply_to(
        &Style::default(),
        "top: -1; right: 2px; bottom: 3; left: -4px; z-index: -5;",
    );
    assert_eq!(style.spacing.top, Some(-1));
    assert_eq!(style.spacing.right, Some(2));
    assert_eq!(style.spacing.bottom, Some(3));
    assert_eq!(style.spacing.left, Some(-4));
    assert_eq!(style.visual.z_index, -5);

    let mut base = Style::default();
    base.spacing.top = Some(1);
    base.spacing.right = Some(1);
    base.spacing.bottom = Some(1);
    base.spacing.left = Some(1);
    base.visual.z_index = 9;
    let style = apply_to(
        &base,
        "top: auto; right: 1em; bottom: x; left: 99999; z-index: top;",
    );
    assert_eq!(style.spacing.top, Some(1));
    assert_eq!(style.spacing.right, Some(1));
    assert_eq!(style.spacing.bottom, Some(1));
    assert_eq!(style.spacing.left, Some(1));
    assert_eq!(style.visual.z_index, 9);
}

#[test]
fn test_apply_invalid_side_spacing_keeps_the_base_value() {
    let mut base = Style::default();
    base.spacing.padding = Spacing::all(2);
    base.spacing.margin = Spacing::all(3);
    let style = apply_to(&base, "padding-top: big; margin-left: -1;");
    assert_eq!(style.spacing.padding, Spacing::all(2));
    assert_eq!(style.spacing.margin, Spacing::all(3));
}

#[test]
fn test_apply_width_calc_resolves_against_80_columns() {
    let style = apply_to(
        &Style::default(),
        "width: calc(100% - 2); height: calc(50% + 1px);",
    );
    assert_eq!(style.sizing.width, Size::Fixed(78));
    assert_eq!(style.sizing.height, Size::Fixed(41));
}

#[test]
fn test_apply_visibility_values() {
    for (value, visible) in [
        ("hidden", false),
        ("false", false),
        // Outside a table, collapse means hidden (#1987)
        ("collapse", false),
        ("visible", true),
        ("true", true),
    ] {
        for property in ["visibility", "visible"] {
            let mut base = Style::default();
            base.visual.visible = !visible;
            let style = apply_to(&base, &format!("{property}: {value};"));
            assert_eq!(style.visual.visible, visible, "{property}: {value}");
        }
    }
}

/// An invalid value keeps the earlier one, whichever it was (#1987)
#[test]
fn test_apply_invalid_visibility_keeps_the_earlier_value() {
    for value in ["bogus", "var(--nope)", "", "hidden visible", "0", "1"] {
        for visible in [false, true] {
            let mut base = Style::default();
            base.visual.visible = visible;
            let style = apply_to(&base, &format!("visibility: {value};"));
            assert_eq!(style.visual.visible, visible, "visibility: {value}");
        }
    }
}

#[test]
fn test_apply_text_decoration_values() {
    use revue::style::TextDecoration;
    const NONE: TextDecoration = TextDecoration {
        underline: false,
        line_through: false,
    };
    const UNDER: TextDecoration = TextDecoration {
        underline: true,
        line_through: false,
    };
    const THROUGH: TextDecoration = TextDecoration {
        underline: false,
        line_through: true,
    };
    const BOTH: TextDecoration = TextDecoration {
        underline: true,
        line_through: true,
    };
    // Each over a base it differs from, so one that set nothing fails
    for (value, expected) in [
        ("underline", UNDER),
        ("line-through", THROUGH),
        ("line-through underline", BOTH),
        ("none", NONE),
        // overline and blink are valid lines revue cannot draw: they still
        // replace the earlier lines, as in CSS
        ("overline", NONE),
        ("blink", NONE),
        ("underline overline", UNDER),
    ] {
        for property in ["text-decoration", "text-decoration-line"] {
            for base_decoration in [NONE, BOTH] {
                if base_decoration == expected {
                    continue;
                }
                let mut base = Style::default();
                base.visual.text_decoration = base_decoration;
                let style = apply_to(&base, &format!("{property}: {value};"));
                assert_eq!(
                    style.visual.text_decoration, expected,
                    "{property}: {value}"
                );
            }
        }
    }
    // The shorthand also takes a style, a color and a thickness
    for value in [
        "underline red",
        "wavy underline",
        "underline dotted #fff 1",
        "underline auto",
        "from-font underline",
    ] {
        let style = apply_to(&Style::default(), &format!("text-decoration: {value};"));
        assert_eq!(style.visual.text_decoration, UNDER, "{value}");
    }
    // No line, or `none`: no lines
    for value in ["none red", "red", "wavy"] {
        let mut base = Style::default();
        base.visual.text_decoration = BOTH;
        let style = apply_to(&base, &format!("text-decoration: {value};"));
        assert_eq!(style.visual.text_decoration, NONE, "{value}");
    }
}

/// An invalid value keeps the earlier one (#1987)
#[test]
fn test_apply_invalid_text_decoration_keeps_the_earlier_value() {
    use revue::style::TextDecoration;
    let both = TextDecoration {
        underline: true,
        line_through: true,
    };
    for (property, value) in [
        ("text-decoration", "bogus"),
        ("text-decoration", "underline bogus"),
        ("text-decoration", "none underline"),
        ("text-decoration", "underline none"),
        ("text-decoration", "none none"),
        ("text-decoration-line", ""),
        ("text-decoration", "var(--nope)"),
        ("text-decoration", ""),
        ("text-decoration-line", "underline red"),
        ("text-decoration-line", "wavy"),
        ("text-decoration-line", "bogus"),
    ] {
        let mut base = Style::default();
        base.visual.text_decoration = both;
        let style = apply_to(&base, &format!("{property}: {value};"));
        assert_eq!(style.visual.text_decoration, both, "{property}: {value}");
    }
}

// =====================================================
// :root and @keyframes: malformed input and limits (#1861)
// =====================================================

/// Parse `css`, expecting an error; returns (code, message, offset)
fn parse_err(css: &str) -> (revue::style::ErrorCode, String, usize) {
    match parse_css(css) {
        Ok(_) => panic!("expected an error for {css:?}"),
        Err(e) => (e.code, e.message, e.offset),
    }
}

#[test]
fn test_root_without_brace_is_missing_brace() {
    use revue::style::ErrorCode;
    let (code, message, offset) = parse_err(":root");
    assert_eq!(
        (code, message.as_str(), offset),
        (ErrorCode::MissingBrace, "expected '{' after :root", 5)
    );
    let (code, _, offset) = parse_err(":root --a: 1; }");
    assert_eq!((code, offset), (ErrorCode::MissingBrace, 6));
}

#[test]
fn test_root_unclosed_is_missing_brace() {
    use revue::style::ErrorCode;
    let (code, message, _) = parse_err(":root {");
    assert_eq!(code, ErrorCode::MissingBrace);
    assert_eq!(message, "expected '}' but found end of input");
    // A value running to the end of input leaves the block unclosed too
    let (code, _, _) = parse_err(":root { --a: red");
    assert_eq!(code, ErrorCode::MissingBrace);
}

#[test]
fn test_root_entry_without_dashes_is_invalid_syntax() {
    use revue::style::ErrorCode;
    let (code, message, offset) = parse_err(":root { color: red; }");
    assert_eq!(code, ErrorCode::InvalidSyntax);
    assert!(
        message.starts_with("CSS variables must start with '--'"),
        "{message}"
    );
    assert_eq!(offset, 8);
}

#[test]
fn test_root_variable_without_colon_is_invalid_syntax() {
    use revue::style::ErrorCode;
    let (code, message, offset) = parse_err(":root { --a red; }");
    assert_eq!(
        (code, message.as_str(), offset),
        (
            ErrorCode::InvalidSyntax,
            "expected ':' after variable name",
            12
        )
    );
    // The name runs to the end of input
    let (code, _, offset) = parse_err(":root { --a");
    assert_eq!((code, offset), (ErrorCode::InvalidSyntax, 11));
}

#[test]
fn test_root_variable_space_before_colon_and_no_final_semicolon() {
    let sheet = parse_css(":root { --a : red; --b: blue }").unwrap();
    assert_eq!(sheet.variables.get("--a").map(String::as_str), Some("red"));
    assert_eq!(sheet.variables.get("--b").map(String::as_str), Some("blue"));
}

#[test]
fn test_keyframes_name_without_body_is_missing_brace() {
    use revue::style::ErrorCode;
    // The name runs to the end of input
    let (code, message, offset) = parse_err("@keyframes spin");
    assert_eq!(
        (code, message.as_str(), offset),
        (
            ErrorCode::MissingBrace,
            "expected '{' after @keyframes name",
            15
        )
    );
    let (code, _, offset) = parse_err("@keyframes spin x { }");
    assert_eq!((code, offset), (ErrorCode::MissingBrace, 16));
}

#[test]
fn test_keyframe_selector_without_block() {
    use revue::style::ErrorCode;
    // Selector runs to the end of input
    let (code, message, offset) = parse_err("@keyframes a { from");
    assert_eq!(
        (code, message.as_str(), offset),
        (
            ErrorCode::MissingBrace,
            "expected '{' after keyframe selector",
            19
        )
    );
    // Something other than '{' or ',' after the selector
    let (code, _, offset) = parse_err("@keyframes a { from x { } }");
    assert_eq!((code, offset), (ErrorCode::MissingBrace, 20));
}

#[test]
fn test_keyframe_block_unclosed_is_missing_brace() {
    use revue::style::ErrorCode;
    let (code, message, _) = parse_err("@keyframes a { from { opacity: 1");
    assert_eq!(code, ErrorCode::MissingBrace);
    assert_eq!(message, "expected '}' but found end of input");
}

#[test]
fn test_keyframes_block_limit_is_50() {
    use revue::style::ErrorCode;
    let blocks = |n: usize| {
        (0..n)
            .map(|i| format!("{i}% {{ x: 1; }}"))
            .collect::<String>()
    };
    let sheet = parse_css(&format!("@keyframes a {{ {} }}", blocks(50))).unwrap();
    assert_eq!(sheet.keyframes_definition("a").unwrap().keyframes.len(), 50);

    let (code, message, _) = parse_err(&format!("@keyframes a {{ {} }}", blocks(51)));
    assert_eq!(code, ErrorCode::InvalidValue);
    assert_eq!(
        message,
        "Too many keyframe blocks in @keyframes 'a': 50 (max: 50)"
    );
}

#[test]
fn test_keyframes_selector_list_counts_toward_the_limit() {
    use revue::style::ErrorCode;
    let list = |n: usize| {
        (0..n)
            .map(|i| format!("{i}%"))
            .collect::<Vec<_>>()
            .join(", ")
    };
    let sheet = parse_css(&format!("@keyframes a {{ {} {{ x: 1; }} }}", list(50))).unwrap();
    assert_eq!(sheet.keyframes_definition("a").unwrap().keyframes.len(), 50);

    let (code, message, _) = parse_err(&format!("@keyframes a {{ {} {{ x: 1; }} }}", list(51)));
    assert_eq!(code, ErrorCode::InvalidValue);
    assert_eq!(
        message,
        "Too many keyframe blocks in @keyframes 'a': 51 (max: 50)"
    );
}

#[test]
fn test_keyframes_definition_limit_is_100() {
    use revue::style::ErrorCode;
    let defs = |n: usize| {
        (0..n)
            .map(|i| format!("@keyframes k{i} {{ from {{ x: 0; }} }}\n"))
            .collect::<String>()
    };
    assert_eq!(parse_css(&defs(100)).unwrap().keyframes.len(), 100);

    let (code, message, _) = parse_err(&defs(101));
    assert_eq!(code, ErrorCode::InvalidValue);
    assert_eq!(message, "Too many @keyframes definitions: 100 (max: 100)");
}

// =====================================================
// apply: every keyword wins over an earlier value (#1861)
// =====================================================

/// Applies each `property: value` after an earlier declaration of the same
/// property with a different result, so a keyword that set nothing would
/// leave the earlier value and fail, even when it names the default.
fn check_keywords<T: PartialEq + std::fmt::Debug + Copy>(
    property: &str,
    cases: &[(&str, T)],
    field: impl Fn(&Style) -> T,
) {
    for (value, expected) in cases {
        let (other, _) = cases
            .iter()
            .find(|(_, e)| e != expected)
            .expect("cases need two results");
        let style = apply_to(
            &Style::default(),
            &format!("{property}: {other}; {property}: {value};"),
        );
        assert_eq!(
            field(&style),
            *expected,
            "{property}: {value} after {other}"
        );
    }
}

#[test]
fn test_apply_each_layout_keyword_overrides_an_earlier_value() {
    check_keywords(
        "display",
        &[
            ("flex", Display::Flex),
            ("block", Display::Block),
            ("grid", Display::Grid),
            ("none", Display::None),
        ],
        |s| s.layout.display,
    );
    check_keywords(
        "flex-wrap",
        &[
            ("nowrap", FlexWrap::NoWrap),
            ("wrap", FlexWrap::Wrap),
            ("wrap-reverse", FlexWrap::WrapReverse),
        ],
        |s| s.layout.flex_wrap,
    );
    check_keywords(
        "position",
        &[
            ("static", Position::Static),
            ("relative", Position::Relative),
            ("absolute", Position::Absolute),
            ("fixed", Position::Fixed),
            ("sticky", Position::Sticky),
        ],
        |s| s.layout.position,
    );
    check_keywords(
        "flex-direction",
        &[
            ("row", FlexDirection::Row),
            ("column", FlexDirection::Column),
        ],
        |s| s.layout.flex_direction,
    );
    check_keywords(
        "justify-content",
        &[
            ("start", JustifyContent::Start),
            ("flex-start", JustifyContent::Start),
            ("center", JustifyContent::Center),
            ("end", JustifyContent::End),
            ("flex-end", JustifyContent::End),
            ("space-between", JustifyContent::SpaceBetween),
            ("space-around", JustifyContent::SpaceAround),
        ],
        |s| s.layout.justify_content,
    );
    check_keywords(
        "align-items",
        &[
            ("start", AlignItems::Start),
            ("flex-start", AlignItems::Start),
            ("center", AlignItems::Center),
            ("end", AlignItems::End),
            ("flex-end", AlignItems::End),
            ("stretch", AlignItems::Stretch),
        ],
        |s| s.layout.align_items,
    );
    check_keywords(
        "align-self",
        &[
            ("auto", AlignSelf::Auto),
            ("start", AlignSelf::Start),
            ("flex-start", AlignSelf::Start),
            ("center", AlignSelf::Center),
            ("end", AlignSelf::End),
            ("flex-end", AlignSelf::End),
            ("stretch", AlignSelf::Stretch),
        ],
        |s| s.layout.align_self,
    );
}

#[test]
fn test_apply_each_visual_keyword_overrides_an_earlier_value() {
    let borders = [
        ("none", Some(BorderStyle::None)),
        ("solid", Some(BorderStyle::Solid)),
        ("dashed", Some(BorderStyle::Dashed)),
        ("double", Some(BorderStyle::Double)),
        ("rounded", Some(BorderStyle::Rounded)),
    ];
    check_keywords("border-style", &borders, |s| s.visual.border_style);
    check_keywords("border", &borders, |s| s.visual.border_style);
    check_keywords(
        "text-align",
        &[
            ("left", TextAlign::Left),
            ("start", TextAlign::Left),
            ("center", TextAlign::Center),
            ("right", TextAlign::Right),
            ("end", TextAlign::Right),
        ],
        |s| s.visual.text_align,
    );
    check_keywords(
        "font-weight",
        &[
            ("bold", FontWeight::Bold),
            ("700", FontWeight::Bold),
            ("800", FontWeight::Bold),
            ("900", FontWeight::Bold),
            ("normal", FontWeight::Normal),
            ("400", FontWeight::Normal),
        ],
        |s| s.visual.font_weight,
    );
    for property in ["overflow", "overflow-x", "overflow-y"] {
        check_keywords(
            property,
            &[
                ("visible", Overflow::Visible),
                ("hidden", Overflow::Hidden),
                ("scroll", Overflow::Scroll),
                ("auto", Overflow::Auto),
            ],
            |s| s.visual.overflow,
        );
    }
}

#[test]
fn test_apply_border_color_and_the_border_shorthand_color() {
    let style = apply_to(&Style::default(), "border-color: red;");
    assert_eq!(style.visual.border_color, Color::RED);
    let style = apply_to(&Style::default(), "border: double blue;");
    assert_eq!(style.visual.border_style, Some(BorderStyle::Double));
    assert_eq!(style.visual.border_color, Color::BLUE);

    let mut base = Style::default();
    base.visual.border_color = Color::GREEN;
    assert_eq!(
        apply_to(&base, "border-color: nope;").visual.border_color,
        Color::GREEN
    );
}

#[test]
fn test_apply_each_padding_and_margin_side_sets_only_that_side() {
    for (kind, pick) in [
        (
            "padding",
            (|s: &Style| s.spacing.padding) as fn(&Style) -> Spacing,
        ),
        ("margin", |s: &Style| s.spacing.margin),
    ] {
        for (side, expected) in [
            (
                "top",
                Spacing {
                    top: 3,
                    right: 0,
                    bottom: 0,
                    left: 0,
                },
            ),
            (
                "right",
                Spacing {
                    top: 0,
                    right: 3,
                    bottom: 0,
                    left: 0,
                },
            ),
            (
                "bottom",
                Spacing {
                    top: 0,
                    right: 0,
                    bottom: 3,
                    left: 0,
                },
            ),
            (
                "left",
                Spacing {
                    top: 0,
                    right: 0,
                    bottom: 0,
                    left: 3,
                },
            ),
        ] {
            let style = apply_to(&Style::default(), &format!("{kind}-{side}: 3;"));
            assert_eq!(pick(&style), expected, "{kind}-{side}");
        }
    }
}

#[test]
fn test_animation_shorthand_reads_every_direction_and_fill_mode() {
    let directions = [
        ("normal", AnimationDirection::Normal),
        ("reverse", AnimationDirection::Reverse),
        ("alternate", AnimationDirection::Alternate),
        ("alternate-reverse", AnimationDirection::AlternateReverse),
    ];
    let fills = [
        ("forwards", AnimationFillMode::Forwards),
        ("backwards", AnimationFillMode::Backwards),
        ("both", AnimationFillMode::Both),
        ("none", AnimationFillMode::None),
    ];
    for (direction, expected_direction) in directions {
        for (fill, expected_fill) in fills {
            let css = format!(
                "@keyframes spin {{ from {{ x: 0; }} to {{ x: 1; }} }}
                 .s {{ animation: spin 1s {direction} {fill}; }}"
            );
            let anim = parse_css(&css).unwrap().animation(".s").unwrap();
            assert_eq!(anim.name(), "spin", "{direction} {fill}");
            assert_eq!(anim.direction, expected_direction, "{direction} {fill}");
            assert_eq!(anim.fill_mode, expected_fill, "{direction} {fill}");
        }
    }
}

// =====================================================
// parse: input that ends early (#1861)
// =====================================================

#[test]
fn test_parse_input_that_ends_inside_a_selector_or_after_a_slash_is_an_error() {
    // Each of these reads up to the last byte; none may read past it.
    for css in [
        ".a",
        ".a /",
        ".a { color: red; } /",
        ".a { color: red; } .b",
    ] {
        assert!(parse_css(css).is_err(), "{css:?}");
    }
}

#[test]
fn test_parse_a_semicolon_inside_parentheses_stays_in_the_value() {
    let sheet = parse_css(".a { x: f(a; b); y: 1; }").unwrap();
    let declarations = &sheet.rules[0].declarations;
    assert_eq!(declarations.len(), 2);
    assert_eq!(declarations[0].property, "x");
    assert_eq!(declarations[0].value, "f(a; b)");
    assert_eq!(declarations[1].property, "y");
    assert_eq!(declarations[1].value, "1");
}

// =====================================================
// !important (#1983)
// =====================================================

#[test]
fn test_parse_important_is_taken_off_the_value() {
    for (declaration, value) in [
        ("color: red !important", "red"),
        ("color: red!important", "red"),
        ("color: red ! important", "red"),
        ("color: red !IMPORTANT", "red"),
        ("color: red !Important ", "red"),
        ("color: red /* c */ !important /* d */", "red"),
        ("margin: 1 2 !important", "1 2"),
        // Only a trailing `!important` is the flag
        ("x: a !important b", "a !important b"),
        ("x: !importantly", "!importantly"),
        ("x: important", "important"),
        ("x: \"!important\"", "\"!important\""),
        // Nothing before it: an empty value
        ("x: !important", ""),
    ] {
        let sheet = parse_css(&format!(".a {{ {declaration}; }}")).unwrap();
        let declarations = &sheet.rules[0].declarations;
        assert_eq!(declarations.len(), 1, "{declaration}");
        assert_eq!(declarations[0].value, value, "{declaration}");
    }
}

#[test]
fn test_apply_important_declaration_applies() {
    let style = apply_to(
        &Style::default(),
        "color: red !important; width: 5 !important; display: grid!important;",
    );
    assert_eq!(style.visual.color, Color::RED);
    assert_eq!(style.sizing.width, Size::Fixed(5));
    assert_eq!(style.layout.display, Display::Grid);
    // A value that is only the flag is invalid and keeps the earlier value
    let style = apply_to(&Style::default(), "color: blue; color: !important;");
    assert_eq!(style.visual.color, Color::BLUE);
}

// =====================================================
// Declarations CSS recovers from (#1984)
// =====================================================

/// The (property, value) pairs of the first rule of `css`
fn declarations(css: &str) -> Vec<(String, String)> {
    parse_css(css).unwrap().rules[0]
        .declarations
        .iter()
        .map(|d| (d.property.clone(), d.value.clone()))
        .collect()
}

fn pairs(expected: &[(&str, &str)]) -> Vec<(String, String)> {
    expected
        .iter()
        .map(|(p, v)| (p.to_string(), v.to_string()))
        .collect()
}

#[test]
fn test_parse_empty_and_invalid_declarations_are_skipped_up_to_their_semicolon() {
    for (css, expected) in [
        (
            ".a { width: 1;; color: red }",
            &[("width", "1"), ("color", "red")][..],
        ),
        (".a { ;width: 1 }", &[("width", "1")][..]),
        (".a { ; ; }", &[][..]),
        (".a { color red; width: 5 }", &[("width", "5")][..]),
        (".a { color red }", &[][..]),
        (
            ".a { width: 1; color red; height: 2; }",
            &[("width", "1"), ("height", "2")][..],
        ),
    ] {
        assert_eq!(declarations(css), pairs(expected), "{css}");
    }
}

#[test]
fn test_parse_comment_in_a_property_name_counts_as_a_space() {
    for (css, expected) in [
        (".a { color/*x*/: red }", &[("color", "red")][..]),
        (".a { /*x*/color /*y*/ : red }", &[("color", "red")][..]),
        // A `:` or `;` inside the comment does not end the name
        (".a { color/* a: b; */: red }", &[("color", "red")][..]),
        // Between two letters it splits the name, which is then unknown
        (".a { co/**/lor: red }", &[("co lor", "red")][..]),
    ] {
        assert_eq!(declarations(css), pairs(expected), "{css}");
    }
    let style = apply_to(&Style::default(), "color/*x*/: red;");
    assert_eq!(style.visual.color, Color::RED);
}

#[test]
fn test_parse_stray_close_paren_does_not_swallow_the_rest() {
    let sheet = parse_css(".a { color: red); } .b { color: blue; }").unwrap();
    let selectors: Vec<&str> = sheet.rules.iter().map(|r| r.selector.as_str()).collect();
    assert_eq!(selectors, [".a", ".b"]);
    assert_eq!(sheet.rules[0].declarations[0].value, "red)");
    assert_eq!(sheet.rules[1].declarations[0].value, "blue");
    // Two stray, then a balanced pair: the `;` inside it still stays
    assert_eq!(
        declarations(".a { x: a)) f(b; c); y: 1 }"),
        pairs(&[("x", "a)) f(b; c)"), ("y", "1")])
    );
    let style = parse_css(".a { width: 3); } .b { color: blue; }")
        .unwrap()
        .apply(".b", &Style::default());
    assert_eq!(style.visual.color, Color::BLUE);
}

#[test]
fn test_root_values_skip_comments_and_keep_quotes_and_parentheses() {
    let sheet = parse_css(
        r#":root {
            --c: red /* brand */;
            --d: /* lead */ blue;
            --f: "a;b";
            --g: f(a; b) x;
            --h: rgb(1, 2, 3) !important;
            --i/*x*/: 4;
            --j: 5;;
            ;--k: 6;
        }
        .t { color: var(--c); background: var(--d); }
        .u { color: var(--h); }"#,
    )
    .unwrap();
    let var = |name: &str| sheet.variable(name).map(str::to_string);
    assert_eq!(var("--c").as_deref(), Some("red"));
    assert_eq!(var("--d").as_deref(), Some("blue"));
    assert_eq!(var("--f").as_deref(), Some("\"a;b\""));
    assert_eq!(var("--g").as_deref(), Some("f(a; b) x"));
    assert_eq!(var("--h").as_deref(), Some("rgb(1, 2, 3)"));
    assert_eq!(var("--i").as_deref(), Some("4"));
    assert_eq!(var("--j").as_deref(), Some("5"));
    assert_eq!(var("--k").as_deref(), Some("6"));
    assert_eq!(sheet.variables.len(), 8);
    let style = sheet.apply(".t", &Style::default());
    assert_eq!(style.visual.color, Color::RED);
    assert_eq!(style.visual.background, Color::BLUE);
    let style = sheet.apply(".u", &Style::default());
    assert_eq!(style.visual.color, Color::rgb(1, 2, 3));
}

// =====================================================
// ASCII case-insensitive names and keywords (#1990)
// =====================================================

#[test]
fn test_property_names_are_case_insensitive() {
    let sheet = parse_css(".a { COLOR: red; Width: 5; --Mine: 1; }").unwrap();
    let names: Vec<&str> = sheet.rules[0]
        .declarations
        .iter()
        .map(|d| d.property.as_str())
        .collect();
    // Custom property names stay as written: they are case-sensitive
    assert_eq!(names, ["color", "width", "--Mine"]);
    let style = apply_to(
        &Style::default(),
        "COLOR: red; Background-Color: blue; DISPLAY: grid; Margin-Top: 2;",
    );
    assert_eq!(style.visual.color, Color::RED);
    assert_eq!(style.visual.background, Color::BLUE);
    assert_eq!(style.layout.display, Display::Grid);
    assert_eq!(style.spacing.margin.top, 2);
    // apply_declaration called directly
    let mut style = Style::default();
    revue::style::apply_declaration(&mut style, "COLOR", "red", &Default::default());
    assert_eq!(style.visual.color, Color::RED);
}

#[test]
fn test_keywords_units_and_functions_are_case_insensitive() {
    use revue::style::{GridPlacement, TextDecoration};
    let style = apply_to(
        &Style::default(),
        "display: GRID; position: Absolute; justify-content: SPACE-BETWEEN; \
         border: SOLID Red; text-align: CENTER; font-weight: BOLD; \
         overflow: HIDDEN; visibility: HIDDEN; text-decoration: UNDERLINE Wavy; \
         width: 10PX; height: AUTO; min-width: 50%; max-width: CALC(100% - 2PX); \
         grid-template-columns: 1FR REPEAT(2, 2FR) MINMAX(1PX, AUTO); \
         grid-template-rows: NONE; grid-column: SPAN 2; grid-row: AUTO / 3; \
         padding: 1PX 2Px; color: RGB(1, 2, 3); background: HSLA(120, 100%, 50%, 1);",
    );
    assert_eq!(style.layout.display, Display::Grid);
    assert_eq!(style.layout.position, Position::Absolute);
    assert_eq!(style.layout.justify_content, JustifyContent::SpaceBetween);
    assert_eq!(style.visual.border_style, Some(BorderStyle::Solid));
    assert_eq!(style.visual.border_color, Color::RED);
    assert_eq!(style.visual.text_align, TextAlign::Center);
    assert_eq!(style.visual.font_weight, FontWeight::Bold);
    assert_eq!(style.visual.overflow, Overflow::Hidden);
    assert!(!style.visual.visible);
    assert_eq!(
        style.visual.text_decoration,
        TextDecoration {
            underline: true,
            line_through: false
        }
    );
    assert_eq!(style.sizing.width, Size::Fixed(10));
    assert_eq!(style.sizing.height, Size::Auto);
    assert_eq!(style.sizing.min_width, Size::Percent(50.0));
    assert_eq!(style.sizing.max_width, Size::Fixed(78));
    assert_eq!(
        style.layout.grid_template_columns.tracks,
        [
            GridTrack::Fr(1.0),
            GridTrack::Fr(2.0),
            GridTrack::Fr(2.0),
            GridTrack::Auto
        ]
    );
    assert!(style.layout.grid_template_rows.tracks.is_empty());
    assert_eq!(style.layout.grid_column, GridPlacement::span(2));
    assert_eq!(style.layout.grid_row, GridPlacement::from_to(0, 3));
    assert_eq!(style.spacing.padding, Spacing::new(1, 2, 1, 2));
    assert_eq!(style.visual.color, Color::rgb(1, 2, 3));
    assert_eq!(style.visual.background, Color::GREEN);
}

#[test]
fn test_var_function_name_is_case_insensitive_but_variable_names_are_not() {
    let sheet = parse_css(
        ":root { --Brand: red; --brand: blue; } \
         .a { color: VAR(--Brand); background: Var(--brand); } \
         .b { color: var(--BRAND, #00ff00); }",
    )
    .unwrap();
    let style = sheet.apply(".a", &Style::default());
    assert_eq!(style.visual.color, Color::RED);
    assert_eq!(style.visual.background, Color::BLUE);
    let style = sheet.apply(".b", &Style::default());
    assert_eq!(style.visual.color, Color::GREEN);
}

#[test]
fn test_at_rules_root_and_keyframe_selectors_are_case_insensitive() {
    let sheet = parse_css(
        ":ROOT { --c: red; } \
         @KEYFRAMES Pulse { FROM { opacity: 0; } To { opacity: 1; } }",
    )
    .unwrap();
    assert_eq!(sheet.variable("--c"), Some("red"));
    // The animation name stays as written
    let def = sheet.keyframes_definition("Pulse").unwrap();
    let percents: Vec<u8> = def.keyframes.iter().map(|k| k.percent).collect();
    assert_eq!(percents, [0, 100]);
}

#[test]
fn test_animation_keywords_are_case_insensitive_but_the_name_is_not() {
    let css = "@keyframes Fade { from { opacity: 0; } to { opacity: 1; } } \
               .a { ANIMATION: Fade 2S LINEAR INFINITE ALTERNATE BOTH; } \
               .b { animation-name: Fade; ANIMATION-DURATION: 4S; \
                    Animation-Direction: REVERSE; animation-fill-mode: FORWARDS; \
                    animation-iteration-count: INFINITE; } \
               .c { animation: fade 1s; }";
    let sheet = parse_css(css).unwrap();
    let a = sheet.animation(".a").unwrap();
    assert_eq!(a.name(), "Fade");
    assert_eq!(a.duration, Duration::from_secs(2));
    assert_eq!(a.direction, AnimationDirection::Alternate);
    assert_eq!(a.fill_mode, AnimationFillMode::Both);
    assert_eq!(a.iterations, 0);
    let b = sheet.animation(".b").unwrap();
    assert_eq!(b.duration, Duration::from_secs(4));
    assert_eq!(b.direction, AnimationDirection::Reverse);
    assert_eq!(b.fill_mode, AnimationFillMode::Forwards);
    assert_eq!(b.iterations, 0);
    // `fade` is not `Fade`
    assert!(sheet.animation(".c").is_none());
}

#[test]
fn test_named_colors_fold_ascii_only() {
    let style = apply_to(&Style::default(), "color: KHAKI;");
    assert_eq!(style.visual.color, Color::rgb(240, 230, 140));
    // A Kelvin sign is not a K
    let style = apply_to(&Style::default(), "color: blue; color: \u{212A}haki;");
    assert_eq!(style.visual.color, Color::BLUE);
}
