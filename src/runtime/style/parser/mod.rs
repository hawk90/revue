//! CSS parser for TUI styling

mod animation;
mod apply;
mod parse;
mod types;
mod value_parsers;
mod vars;

pub use apply::apply_declaration;
pub use parse::parse;
pub use types::{Declaration, KeyframeBlock, KeyframesDefinition, Rule, StyleSheet};
#[allow(unused_imports)]
pub use value_parsers::{
    parse_calc, parse_color, parse_grid_placement, parse_grid_template, parse_signed_length,
    parse_size, parse_spacing,
};

#[cfg(test)]
mod value_parser_tests;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::style::{BorderStyle, Color, Spacing, Style, TextDecoration};

    // Parsing, keywords, colors and grid templates are tested in
    // tests/runtime/style/parser/; these cover shorthands, text-decoration
    // and var() substitution.

    #[test]
    fn test_border_shorthand_style_only() {
        let css = ".box { border: solid; }";
        let sheet = parse(css).unwrap();
        let style = sheet.apply(".box", &Style::default());
        assert_eq!(style.visual.border_style, Some(BorderStyle::Solid));
    }

    #[test]
    fn test_border_shorthand_style_and_color() {
        let css = ".box { border: dashed red; }";
        let sheet = parse(css).unwrap();
        let style = sheet.apply(".box", &Style::default());
        assert_eq!(style.visual.border_style, Some(BorderStyle::Dashed));
        assert_eq!(style.visual.border_color, Color::RED);
    }

    #[test]
    fn test_border_shorthand_color_and_style() {
        let css = ".box { border: #00ff00 solid; }";
        let sheet = parse(css).unwrap();
        let style = sheet.apply(".box", &Style::default());
        assert_eq!(style.visual.border_style, Some(BorderStyle::Solid));
        assert_eq!(style.visual.border_color, Color::GREEN);
    }

    #[test]
    fn test_flex_shorthand() {
        let css = ".item { flex: 2; } .rest { flex: 3 1 auto; }";
        let sheet = parse(css).unwrap();
        let style = sheet.apply(".item", &Style::default());
        assert_eq!(style.layout.flex_grow, 2.0);
        // Only the first value, the grow factor, is read
        let style = sheet.apply(".rest", &Style::default());
        assert_eq!(style.layout.flex_grow, 3.0);
    }

    #[test]
    fn test_apply_text_decoration_underline() {
        let css = ".underlined { text-decoration: underline; }";
        let sheet = parse(css).unwrap();
        let style = sheet.apply(".underlined", &Style::default());
        assert!(style.visual.text_decoration.underline);
        assert!(!style.visual.text_decoration.line_through);
    }

    #[test]
    fn test_apply_text_decoration_line_through() {
        let css = ".struck { text-decoration: line-through; }";
        let sheet = parse(css).unwrap();
        let style = sheet.apply(".struck", &Style::default());
        assert!(!style.visual.text_decoration.underline);
        assert!(style.visual.text_decoration.line_through);
    }

    #[test]
    fn test_apply_text_decoration_combined() {
        let css = ".both { text-decoration: underline line-through; }";
        let sheet = parse(css).unwrap();
        let style = sheet.apply(".both", &Style::default());
        assert!(style.visual.text_decoration.underline);
        assert!(style.visual.text_decoration.line_through);
    }

    #[test]
    fn test_apply_text_decoration_none() {
        let css = ".plain { text-decoration: none; }";
        let sheet = parse(css).unwrap();
        // Over a base with both lines, so a `none` that did nothing would fail
        let mut base = Style::default();
        base.visual.text_decoration = TextDecoration {
            underline: true,
            line_through: true,
        };
        let style = sheet.apply(".plain", &base);
        assert_eq!(style.visual.text_decoration, TextDecoration::default());
    }

    #[test]
    fn test_var_with_fallback() {
        let css = ".text { color: var(--missing, #00ff00); }";
        let sheet = parse(css).unwrap();
        let style = sheet.apply(".text", &Style::default());
        assert_eq!(style.visual.color, Color::GREEN);
    }

    #[test]
    fn test_var_with_fallback_uses_defined() {
        let css = r#"
        :root { --primary: #ff0000; }
        .text { color: var(--primary, blue); }
        "#;
        let sheet = parse(css).unwrap();
        let style = sheet.apply(".text", &Style::default());
        assert_eq!(style.visual.color, Color::RED);
    }

    #[test]
    fn test_var_inside_border_shorthand() {
        let css = r#"
        :root { --accent: #ff0000; }
        .box { border: rounded var(--accent); }
        "#;
        let sheet = parse(css).unwrap();
        let style = sheet.apply(".box", &Style::default());
        assert_eq!(style.visual.border_style, Some(BorderStyle::Rounded));
        assert_eq!(style.visual.border_color, Color::RED);
    }

    #[test]
    fn test_var_inside_margin_shorthand() {
        let css = r#"
        :root { --y: 1; --x: 3; }
        .box { margin: var(--y) var(--x); }
        "#;
        let sheet = parse(css).unwrap();
        let style = sheet.apply(".box", &Style::default());
        let m = style.spacing.margin;
        assert_eq!((m.top, m.right, m.bottom, m.left), (1, 3, 1, 3));
    }

    #[test]
    fn test_var_fallback_inside_shorthand() {
        let css = ".box { border: solid var(--missing, #00ff00); }";
        let sheet = parse(css).unwrap();
        let style = sheet.apply(".box", &Style::default());
        assert_eq!(style.visual.border_style, Some(BorderStyle::Solid));
        assert_eq!(style.visual.border_color, Color::GREEN);
    }

    #[test]
    fn test_var_fallback_with_a_function_and_commas() {
        let css = ".box { border: solid var(--missing, rgb(0,255,0)); }";
        let sheet = parse(css).unwrap();
        let style = sheet.apply(".box", &Style::default());
        assert_eq!(style.visual.border_color, Color::GREEN);
    }

    #[test]
    fn test_var_whose_value_is_a_var() {
        let css = r#"
        :root { --base: #ff0000; --accent: var(--base); }
        .text { color: var(--accent); }
        "#;
        let sheet = parse(css).unwrap();
        let style = sheet.apply(".text", &Style::default());
        assert_eq!(style.visual.color, Color::RED);
    }

    #[test]
    fn test_var_fallback_that_is_a_var() {
        let css = r#"
        :root { --base: #ff0000; }
        .text { color: var(--missing, var(--base)); }
        "#;
        let sheet = parse(css).unwrap();
        let style = sheet.apply(".text", &Style::default());
        assert_eq!(style.visual.color, Color::RED);
    }

    /// An undefined variable with no fallback leaves the value unparsable,
    /// as before: the declaration does nothing.
    #[test]
    fn test_undefined_var_without_fallback_changes_nothing() {
        let css = ".text { color: var(--missing); margin: 1 var(--missing); }";
        let sheet = parse(css).unwrap();
        let style = sheet.apply(".text", &Style::default());
        assert_eq!(style.visual.color, Style::default().visual.color);
        assert_eq!(style.spacing.margin, Spacing::default());
    }

    #[test]
    fn test_var_cycle_terminates() {
        let css = r#"
        :root { --a: var(--b); --b: var(--a); }
        .text { color: var(--a); }
        "#;
        let sheet = parse(css).unwrap();
        let style = sheet.apply(".text", &Style::default());
        assert_eq!(style.visual.color, Style::default().visual.color);
    }

    /// A variable in a cycle, or one whose value uses an undefined variable
    /// with no fallback, is invalid, and `var()` takes its fallback (CSS
    /// Variables 1, sections 2.3 and 3; #1985)
    #[test]
    fn test_var_fallback_for_an_invalid_variable() {
        for root in [
            // A two-variable cycle, and a variable that refers to itself
            "--a: var(--b); --b: var(--a);",
            "--a: var(--a);",
            // A cycle through a fallback is still a cycle
            "--a: var(--b); --b: var(--a, blue);",
            "--a: var(--b, blue); --b: var(--a);",
            // An undefined variable with no fallback, alone and among others
            "--a: var(--nope);",
            "--a: 1 var(--nope);",
            "--a: var(--b); --b: var(--nope);",
            // Its fallback is invalid too
            "--a: var(--nope, var(--nope2));",
        ] {
            let css = format!(
                ":root {{ {root} }} .t {{ color: var(--a, red); }} .u {{ color: var(--b, red); }}"
            );
            let sheet = parse(&css).unwrap();
            let style = sheet.apply(".t", &Style::default());
            assert_eq!(style.visual.color, Color::RED, "{root}");
            if root.contains("--b:") {
                let style = sheet.apply(".u", &Style::default());
                assert_eq!(style.visual.color, Color::RED, "{root} (--b)");
            }
        }
    }

    /// A variable that only refers to an invalid one, through a fallback it
    /// takes, is valid: it is not part of the cycle
    #[test]
    fn test_var_outside_a_cycle_uses_its_fallback() {
        let css = r#"
        :root { --a: var(--b); --b: var(--a); --c: var(--a, #00ff00); }
        .t { color: var(--c, red); }
        "#;
        let sheet = parse(css).unwrap();
        let style = sheet.apply(".t", &Style::default());
        assert_eq!(style.visual.color, Color::GREEN);
    }

    #[test]
    fn test_var_fallback_named_color() {
        let css = ".text { color: var(--undefined, orange); }";
        let sheet = parse(css).unwrap();
        let style = sheet.apply(".text", &Style::default());
        assert_eq!(style.visual.color, Color::rgb(255, 165, 0));
    }
}
