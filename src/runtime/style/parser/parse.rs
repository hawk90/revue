//! CSS parser for TUI styling

use crate::constants::MAX_CSS_FILE_SIZE;
use crate::style::{Declaration, ErrorCode, ParseError, Rule, StyleSheet};

/// Create a ParseError at the given position
fn make_error(css: &str, pos: usize, message: &str, code: ErrorCode) -> ParseError {
    ParseError::at_offset(message, css, pos).with_code(code)
}

/// Create a ParseError for missing brace
/// A limit was passed: "Too many {what}: {count} (max: {max})", then `advice`
fn limit_error(
    css: &str,
    pos: usize,
    what: &str,
    count: usize,
    max: usize,
    advice: &str,
) -> ParseError {
    make_error(
        css,
        pos,
        &format!("Too many {what}: {count} (max: {max}){advice}"),
        ErrorCode::InvalidValue,
    )
}

/// Appended to the errors for limits a stylesheet can stay under by
/// simplifying it
const SIMPLIFY: &str = ". Consider simplifying your styles.";

fn missing_brace_error(css: &str, pos: usize, expected: char) -> ParseError {
    make_error(
        css,
        pos,
        &format!("expected '{}' but found end of input", expected),
        ErrorCode::MissingBrace,
    )
}

/// Maximum allowed CSS size to prevent memory exhaustion
const MAX_CSS_SIZE: usize = MAX_CSS_FILE_SIZE as usize;
/// Maximum number of rules to prevent excessive memory usage
const MAX_RULES: usize = 10_000;
/// Maximum number of total declarations across all rules
const MAX_DECLARATIONS: usize = 10_000; // Lowered for testing
/// Maximum number of @keyframes definitions
const MAX_KEYFRAMES: usize = 100;
/// Maximum number of keyframe blocks per @keyframes
const MAX_KEYFRAME_BLOCKS: usize = 50;

pub fn parse(css: &str) -> Result<StyleSheet, ParseError> {
    // Check CSS size limit before parsing
    if css.len() > MAX_CSS_SIZE {
        return Err(make_error(
            css,
            css.len().min(css.len()),
            &format!(
                "CSS input too large: {} bytes (max: {} bytes). Consider splitting into multiple files.",
                css.len(),
                MAX_CSS_SIZE
            ),
            ErrorCode::InvalidValue,
        ));
    }

    let mut sheet = StyleSheet::new();
    let bytes = css.as_bytes();
    let mut pos = 0;
    let mut total_declarations = 0;

    while pos < bytes.len() {
        // Check rule limit
        if sheet.rules.len() >= MAX_RULES {
            return Err(limit_error(
                css,
                pos,
                "CSS rules",
                sheet.rules.len(),
                MAX_RULES,
                SIMPLIFY,
            ));
        }
        // Skip whitespace and comments
        pos = skip_whitespace_and_comments_bytes(bytes, pos);
        if pos >= bytes.len() {
            break;
        }

        // Check for CSS variable definition (in :root)
        if bytes[pos..].starts_with(b":root") {
            pos = parse_root_variables_str(css, pos, &mut sheet)?;
            continue;
        }

        // Check for @keyframes definition
        if bytes[pos..].starts_with(b"@keyframes") {
            if sheet.keyframes.len() >= MAX_KEYFRAMES {
                return Err(limit_error(
                    css,
                    pos,
                    "@keyframes definitions",
                    sheet.keyframes.len(),
                    MAX_KEYFRAMES,
                    "",
                ));
            }
            pos = parse_keyframes_block(css, pos, &mut sheet)?;
            continue;
        }

        let (rule, new_pos) = parse_rule(css, pos, &mut total_declarations)?;
        pos = new_pos;
        sheet.rules.push(rule);
    }

    Ok(sheet)
}

/// Parse one rule, `selector { declarations }`, starting at `pos`; adds its
/// declarations to `total_declarations` and fails past the limit
fn parse_rule(
    css: &str,
    mut pos: usize,
    total_declarations: &mut usize,
) -> Result<(Rule, usize), ParseError> {
    let bytes = css.as_bytes();
    // Parse selector
    let (selector, new_pos) = parse_selector_str(css, pos)?;
    pos = new_pos;
    // An invalid selector never matches (the cascade skips a selector it
    // cannot parse), so its rule is dropped, as in CSS (#1637)
    #[cfg(debug_assertions)]
    if let Err(e) = crate::runtime::dom::parse_selectors(&selector) {
        eprintln!(
            "[revue css] warning: invalid selector '{selector}' ({}); its rule never applies",
            e.message
        );
    }

    // Skip whitespace and comments
    pos = skip_whitespace_and_comments_bytes(bytes, pos);

    // Expect '{'
    if pos >= bytes.len() || bytes[pos] != b'{' {
        return Err(make_error(
            css,
            pos,
            &format!(
                "expected '{{' after selector '{}', found '{}'",
                selector,
                if pos < bytes.len() {
                    bytes[pos] as char
                } else {
                    ' '
                }
            ),
            ErrorCode::MissingBrace,
        ));
    }
    pos += 1;

    // Parse declarations
    let (declarations, new_pos) = parse_declarations_str(css, pos)?;
    pos = new_pos;

    // Check total declaration limit
    *total_declarations += declarations.len();
    if *total_declarations > MAX_DECLARATIONS {
        return Err(limit_error(
            css,
            pos,
            "CSS declarations",
            *total_declarations,
            MAX_DECLARATIONS,
            SIMPLIFY,
        ));
    }

    // Expect '}'
    if pos >= bytes.len() || bytes[pos] != b'}' {
        return Err(missing_brace_error(css, pos, '}'));
    }
    pos += 1;

    Ok((
        Rule {
            selector,
            declarations,
        },
        pos,
    ))
}

/// Skip ASCII whitespace using byte slice (no allocation)
#[inline]
fn skip_whitespace_bytes(bytes: &[u8], mut pos: usize) -> usize {
    while pos < bytes.len() && bytes[pos].is_ascii_whitespace() {
        pos += 1;
    }
    pos
}

/// Skip whitespace and block comments using byte slice (no allocation)
///
/// A comment of any length is skipped: the scan is linear, and the input is
/// already capped at `MAX_CSS_FILE_SIZE`. An unterminated comment runs to the
/// end of the input.
fn skip_whitespace_and_comments_bytes(bytes: &[u8], mut pos: usize) -> usize {
    loop {
        pos = skip_whitespace_bytes(bytes, pos);
        // Check for block comment start (/*)
        if pos + 1 < bytes.len() && bytes[pos] == b'/' && bytes[pos + 1] == b'*' {
            // Skip block comment
            pos += 2;
            let mut closed = false;

            // Look for comment end (*/)
            while pos + 1 < bytes.len() {
                if bytes[pos] == b'*' && bytes[pos + 1] == b'/' {
                    pos += 2; // Skip the closing */
                    closed = true;
                    break;
                }
                pos += 1;
            }

            // If we reached the end without finding closing */, skip to end
            if !closed {
                #[cfg(debug_assertions)]
                eprintln!("[revue css] warning: unterminated comment in CSS");
                return bytes.len();
            }
        } else {
            break;
        }
    }
    pos
}

/// Parse :root variables block using zero-copy str slicing
fn parse_root_variables_str(
    css: &str,
    mut pos: usize,
    sheet: &mut StyleSheet,
) -> Result<usize, ParseError> {
    let bytes = css.as_bytes();

    // Skip ":root"
    pos += 5;
    pos = skip_whitespace_bytes(bytes, pos);

    // Expect '{'
    if pos >= bytes.len() || bytes[pos] != b'{' {
        return Err(make_error(
            css,
            pos,
            "expected '{' after :root",
            ErrorCode::MissingBrace,
        ));
    }
    pos += 1;

    // Parse variable declarations
    loop {
        pos = skip_whitespace_and_comments_bytes(bytes, pos);

        if pos >= bytes.len() {
            return Err(missing_brace_error(css, pos, '}'));
        }

        if bytes[pos] == b'}' {
            pos += 1;
            break;
        }

        // Variable name starts with --
        if !bytes[pos..].starts_with(b"--") {
            return Err(make_error(
                css,
                pos,
                "CSS variables must start with '--' (e.g., --primary-color)",
                ErrorCode::InvalidSyntax,
            )
            .suggest("use '--variable-name: value;' format"));
        }

        // Read variable name (ASCII only, safe to use byte indexing)
        let start = pos;
        while pos < bytes.len() && bytes[pos] != b':' && !bytes[pos].is_ascii_whitespace() {
            pos += 1;
        }
        let name = css[start..pos].to_string();

        pos = skip_whitespace_bytes(bytes, pos);

        // Expect ':'
        if pos >= bytes.len() || bytes[pos] != b':' {
            return Err(make_error(
                css,
                pos,
                "expected ':' after variable name",
                ErrorCode::InvalidSyntax,
            )
            .suggest("format: --variable-name: value;"));
        }
        pos += 1;

        pos = skip_whitespace_bytes(bytes, pos);

        // Read value until ';' or '}'
        let start = pos;
        while pos < bytes.len() && bytes[pos] != b';' && bytes[pos] != b'}' {
            pos += 1;
        }
        let value = css[start..pos].trim().to_string();

        sheet.variables.insert(name, value);

        if pos < bytes.len() && bytes[pos] == b';' {
            pos += 1;
        }
    }

    Ok(pos)
}

/// Parse a selector up to its `{`, dropping any `/* ... */` comments in it
fn parse_selector_str(css: &str, mut pos: usize) -> Result<(String, usize), ParseError> {
    let bytes = css.as_bytes();
    let mut selector = String::new();
    let mut start = pos;
    while pos < bytes.len() && bytes[pos] != b'{' {
        if bytes[pos..].starts_with(b"/*") {
            selector.push_str(&css[start..pos]);
            pos = match css[pos + 2..].find("*/") {
                Some(end) => pos + 2 + end + 2,
                None => bytes.len(),
            };
            start = pos;
        } else {
            pos += 1;
        }
    }
    selector.push_str(&css[start..pos]);
    Ok((selector.trim().to_string(), pos))
}

/// Parse declarations block using zero-copy str slicing
fn parse_declarations_str(
    css: &str,
    mut pos: usize,
) -> Result<(Vec<Declaration>, usize), ParseError> {
    let bytes = css.as_bytes();
    let mut declarations = Vec::new();

    loop {
        pos = skip_whitespace_and_comments_bytes(bytes, pos);

        if pos >= bytes.len() || bytes[pos] == b'}' {
            break;
        }

        // Read property name
        let start = pos;
        while pos < bytes.len() && bytes[pos] != b':' && bytes[pos] != b'}' {
            pos += 1;
        }
        let property = css[start..pos].trim().to_string();

        if pos >= bytes.len() || bytes[pos] == b'}' {
            break;
        }

        // Skip ':'
        pos += 1;
        pos = skip_whitespace_bytes(bytes, pos);

        // Read value until ';' or '}'. A comment counts for a space, as in CSS,
        // and nothing inside one ends the value.
        let mut value = String::new();
        let mut start = pos;
        let mut paren_depth: i32 = 0;
        let mut quote = None;
        while pos < bytes.len() {
            match (quote, bytes[pos]) {
                // A string ends at its quote, or at the line end if it is broken
                (Some(open), c) if c == open || c == b'\n' => quote = None,
                (Some(_), _) => {}
                (None, c @ (b'"' | b'\'')) => quote = Some(c),
                (None, b'/') if bytes.get(pos + 1) == Some(&b'*') => {
                    value.push_str(&css[start..pos]);
                    value.push(' ');
                    pos = css[pos + 2..]
                        .find("*/")
                        .map_or(bytes.len(), |end| pos + 2 + end + 2);
                    start = pos;
                    continue;
                }
                (None, b'(') => paren_depth += 1,
                (None, b')') => paren_depth = paren_depth.saturating_sub(1),
                (None, b';' | b'}') if paren_depth == 0 => break,
                _ => {}
            }
            pos += 1;
        }
        value.push_str(&css[start..pos]);
        let value = value.trim().to_string();

        if !property.is_empty() {
            declarations.push(Declaration { property, value });
        }

        if pos < bytes.len() && bytes[pos] == b';' {
            pos += 1;
        }
    }

    Ok((declarations, pos))
}

/// Parse a @keyframes block
fn parse_keyframes_block(
    css: &str,
    mut pos: usize,
    sheet: &mut StyleSheet,
) -> Result<usize, ParseError> {
    let bytes = css.as_bytes();

    // Skip "@keyframes"
    pos += 10;
    pos = skip_whitespace_bytes(bytes, pos);

    // Parse animation name
    let name_start = pos;
    while pos < bytes.len() && !bytes[pos].is_ascii_whitespace() && bytes[pos] != b'{' {
        pos += 1;
    }

    let name = css[name_start..pos].trim().to_string();
    if name.is_empty() {
        return Err(make_error(
            css,
            name_start,
            "expected name after @keyframes",
            ErrorCode::InvalidSyntax,
        ));
    }

    pos = skip_whitespace_bytes(bytes, pos);

    // Expect outer '{'
    if pos >= bytes.len() || bytes[pos] != b'{' {
        return Err(make_error(
            css,
            pos,
            "expected '{' after @keyframes name",
            ErrorCode::MissingBrace,
        ));
    }
    pos += 1;

    let mut keyframe_blocks = Vec::new();

    // Parse keyframe blocks
    loop {
        pos = skip_whitespace_and_comments_bytes(bytes, pos);

        if pos >= bytes.len() {
            return Err(missing_brace_error(css, pos, '}'));
        }

        if bytes[pos] == b'}' {
            pos += 1;
            break;
        }

        if keyframe_blocks.len() >= MAX_KEYFRAME_BLOCKS {
            return Err(limit_error(
                css,
                pos,
                &format!("keyframe blocks in @keyframes '{name}'"),
                keyframe_blocks.len(),
                MAX_KEYFRAME_BLOCKS,
                "",
            ));
        }

        let (percents, new_pos) = parse_keyframe_selectors(css, pos)?;
        pos = new_pos;
        if keyframe_blocks.len() + percents.len() > MAX_KEYFRAME_BLOCKS {
            return Err(limit_error(
                css,
                pos,
                &format!("keyframe blocks in @keyframes '{name}'"),
                keyframe_blocks.len() + percents.len(),
                MAX_KEYFRAME_BLOCKS,
                "",
            ));
        }

        // Expect '{'
        if pos >= bytes.len() || bytes[pos] != b'{' {
            return Err(make_error(
                css,
                pos,
                "expected '{' after keyframe selector",
                ErrorCode::MissingBrace,
            ));
        }
        pos += 1;

        // Parse declarations
        let (declarations, new_pos) = parse_declarations_str(css, pos)?;
        pos = new_pos;

        // Expect '}'
        if pos >= bytes.len() || bytes[pos] != b'}' {
            return Err(missing_brace_error(css, pos, '}'));
        }
        pos += 1;

        for percent in percents {
            keyframe_blocks.push(crate::style::KeyframeBlock {
                percent,
                declarations: declarations.clone(),
            });
        }
    }

    sheet.keyframes.insert(
        name.clone(),
        crate::style::KeyframesDefinition {
            name,
            keyframes: keyframe_blocks,
        },
    );

    Ok(pos)
}

/// Parse the selectors of one keyframe block (`from`, `to`, `N%`), one or a
/// comma-separated list; returns their percents and the position after them
fn parse_keyframe_selectors(css: &str, mut pos: usize) -> Result<(Vec<u8>, usize), ParseError> {
    let bytes = css.as_bytes();
    let mut percents = Vec::new();
    loop {
        let (percent, new_pos) = parse_keyframe_selector(css, pos)?;
        percents.push(percent);
        pos = skip_whitespace_and_comments_bytes(bytes, new_pos);
        if pos >= bytes.len() || bytes[pos] != b',' {
            return Ok((percents, pos));
        }
        pos = skip_whitespace_and_comments_bytes(bytes, pos + 1);
    }
}

/// Parse a keyframe selector: `from` → 0, `to` → 100, `50%` → 50
fn parse_keyframe_selector(css: &str, mut pos: usize) -> Result<(u8, usize), ParseError> {
    let bytes = css.as_bytes();
    let start = pos;

    while pos < bytes.len()
        && !bytes[pos].is_ascii_whitespace()
        && bytes[pos] != b'{'
        && bytes[pos] != b','
    {
        pos += 1;
    }

    let selector = css[start..pos].trim();
    let percent = match selector {
        "from" => 0,
        "to" => 100,
        s if s.ends_with('%') => {
            let num_str = &s[..s.len() - 1];
            num_str
                .parse::<u8>()
                .map_err(|_| {
                    make_error(
                        css,
                        start,
                        &format!("invalid keyframe percentage: '{}'", s),
                        ErrorCode::InvalidValue,
                    )
                })?
                .min(100)
        }
        _ => {
            return Err(make_error(
                css,
                start,
                &format!(
                    "invalid keyframe selector '{}': expected 'from', 'to', or 'N%'",
                    selector
                ),
                ErrorCode::InvalidSyntax,
            ));
        }
    };

    Ok((percent, pos))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_normal_css() {
        let css = r#"
            .button {
                background: blue;
                color: white;
            }
        "#;
        assert!(parse(css).is_ok());
    }

    #[test]
    fn test_css_size_limit() {
        // Create CSS that exceeds 1MB
        let mut large_css = String::new();
        large_css.push_str(".test { content: ");
        for _ in 0..1_200_000 {
            large_css.push('x');
        }
        large_css.push_str("; }");

        let result = parse(&large_css);
        assert!(result.is_err());
        let err = result.unwrap_err();
        assert!(err.message.contains("too large"));
    }

    #[test]
    fn test_css_rules_limit() {
        // Create CSS with many rules
        let mut css = String::new();
        for i in 0..10_001 {
            css.push_str(&format!(".class{} {{ color: red; }}", i));
        }

        let result = parse(&css);
        assert!(result.is_err());
        let err = result.unwrap_err();
        assert!(err.message.contains("Too many CSS rules"));
    }

    #[test]
    fn test_css_declarations_limit() {
        // Create CSS with many declarations (exceeds 10,000 limit)
        let mut css = String::new();
        for rule in 0..2 {
            css.push_str(&format!(".rule{} {{ ", rule));
            for i in 0..5_001 {
                css.push_str(&format!("prop{}: val{}; ", i, i));
            }
            css.push_str("} ");
        }

        let result = parse(&css);
        assert!(result.is_err());
        let err = result.unwrap_err();
        assert!(err.message.contains("CSS declarations") || err.message.contains("declarations"));
    }

    #[test]
    fn test_css_within_limits() {
        // CSS within all limits should parse fine
        let mut css = String::new();
        for i in 0..100 {
            css.push_str(&format!(".class{} {{ ", i));
            for j in 0..10 {
                css.push_str(&format!("prop{}: val{}; ", j, j));
            }
            css.push('}');
        }

        assert!(parse(&css).is_ok());
    }

    // Security tests for comment parsing
    #[test]
    fn test_css_normal_comments() {
        // Normal comments should work fine
        let css = r#"
        /* This is a normal comment */
        .box { width: 100; }
        /* Another comment */
        .text { color: red; }
        "#;
        assert!(parse(css).is_ok());
    }

    #[test]
    fn test_css_multiline_comment() {
        // Multi-line comments should work
        let css = r#"
        /* This is a
           multi-line
           comment */
        .box { width: 100; }
        "#;
        assert!(parse(css).is_ok());
    }

    #[test]
    fn test_css_nested_comments_wont_hang() {
        // CSS doesn't support nested comments - this should parse but not hang
        let css = "/* outer /* inner */ comment */ .box { width: 100; }";
        // The parser will handle this as: /* outer /* inner */ then "comment */" as text
        // It won't hang or crash
        let _ = parse(css);
    }

    #[test]
    fn test_css_unterminated_comment_is_safe() {
        // Unterminated comment should not cause infinite loop
        let css = "/* This comment is never closed .box { width: 100; }";
        // The scanner should handle this safely without infinite loop
        let result = parse(css);
        // Should either error or parse what it can, but never hang
        assert!(result.is_ok() || result.is_err());
    }

    #[test]
    fn test_css_comment_after_property() {
        // Comment after property value
        let css = ".box { width: 100; /* comment after */ }";
        assert!(parse(css).is_ok());
    }

    #[test]
    fn test_css_comment_closed_one_byte_before_end() {
        // The byte right after `*/` is the last one in the input
        let sheet = parse(".box { width: 100; /* c */}").unwrap();
        assert_eq!(sheet.rules.len(), 1);
        assert_eq!(sheet.rules[0].declarations.len(), 1);
        assert_eq!(sheet.rules[0].declarations[0].property, "width");
    }

    #[test]
    fn test_css_comment_before_rule_is_not_part_of_selector() {
        let sheet = parse("/* header */\n.box { width: 100; }").unwrap();
        assert_eq!(sheet.rules.len(), 1);
        assert_eq!(sheet.rules[0].selector, ".box");
    }

    #[test]
    fn test_css_comment_between_rules_is_not_part_of_selector() {
        let sheet = parse(".a { width: 1; }\n/* next */\n.b { width: 2; }").unwrap();
        let selectors: Vec<&str> = sheet.rules.iter().map(|r| r.selector.as_str()).collect();
        assert_eq!(selectors, [".a", ".b"]);
    }

    #[test]
    fn test_css_comment_inside_selector_is_ignored() {
        let sheet = parse(".a /* why */ .b /* x */ { width: 1; }").unwrap();
        assert_eq!(sheet.rules[0].selector, ".a  .b");
        // ...which selects exactly what `.a .b` does.
        let parsed = crate::runtime::dom::parse_selector(&sheet.rules[0].selector).unwrap();
        let plain = crate::runtime::dom::parse_selector(".a .b").unwrap();
        assert_eq!(format!("{parsed:?}"), format!("{plain:?}"));
        // A comment with no surrounding whitespace joins the two parts.
        let sheet = parse(".a/**/.b { width: 1; }").unwrap();
        assert_eq!(sheet.rules[0].selector, ".a.b");
    }

    #[test]
    fn test_css_comment_before_root_and_keyframes() {
        let sheet = parse(
            "/* vars */ :root { --c: red; }\n/* anim */ @keyframes f { from { opacity: 0; } to { opacity: 1; } }",
        )
        .unwrap();
        assert!(sheet.rules.is_empty());
        assert_eq!(sheet.keyframes.len(), 1);
        assert_eq!(sheet.variables.get("--c").map(String::as_str), Some("red"));
    }

    #[test]
    fn test_css_brace_inside_selector_comment() {
        // A `{` inside a comment does not open the rule.
        let sheet = parse(".a /* { */ { width: 1; }").unwrap();
        assert_eq!(sheet.rules.len(), 1);
        assert_eq!(sheet.rules[0].declarations.len(), 1);
    }

    #[test]
    fn test_skip_comment_keeps_following_byte() {
        let bytes = b"/* c */x";
        assert_eq!(skip_whitespace_and_comments_bytes(bytes, 0), 7);
        assert_eq!(skip_whitespace_and_comments_bytes(b"/* c */", 0), 7);
        // Unterminated comments still consume the rest of the input
        assert_eq!(skip_whitespace_and_comments_bytes(b"/* c *", 0), 6);
    }

    #[test]
    fn test_css_empty_comment() {
        // Empty comment should work
        let css = "/**/ .box { width: 100; }";
        assert!(parse(css).is_ok());
    }

    // @keyframes parsing tests
    #[test]
    fn test_keyframes_from_to() {
        let css = r#"
            @keyframes fadeIn {
                from { opacity: 0; }
                to { opacity: 1; }
            }
        "#;
        let sheet = parse(css).unwrap();
        assert!(sheet.keyframes.contains_key("fadeIn"));
        let def = &sheet.keyframes["fadeIn"];
        assert_eq!(def.keyframes.len(), 2);
        assert_eq!(def.keyframes[0].percent, 0);
        assert_eq!(def.keyframes[1].percent, 100);
    }

    #[test]
    fn test_keyframes_percentages() {
        let css = r#"
            @keyframes slide {
                0% { x: 0; }
                50% { x: 50; }
                100% { x: 100; }
            }
        "#;
        let sheet = parse(css).unwrap();
        let def = &sheet.keyframes["slide"];
        assert_eq!(def.keyframes.len(), 3);
        assert_eq!(def.keyframes[0].percent, 0);
        assert_eq!(def.keyframes[1].percent, 50);
        assert_eq!(def.keyframes[2].percent, 100);
    }

    #[test]
    fn test_keyframes_empty_body() {
        let css = "@keyframes empty {}";
        let sheet = parse(css).unwrap();
        assert_eq!(sheet.keyframes["empty"].keyframes.len(), 0);
    }

    #[test]
    fn test_keyframes_missing_name_error() {
        let css = "@keyframes { from { opacity: 0; } }";
        assert!(parse(css).is_err());
    }

    #[test]
    fn test_keyframes_with_regular_rules() {
        let css = r#"
            .btn { color: red; }
            @keyframes fadeIn {
                from { opacity: 0; }
                to { opacity: 1; }
            }
            .text { color: blue; }
        "#;
        let sheet = parse(css).unwrap();
        assert_eq!(sheet.rules.len(), 2);
        assert!(sheet.keyframes.contains_key("fadeIn"));
    }

    #[test]
    fn test_keyframes_invalid_selector() {
        let css = r#"
            @keyframes test {
                invalid { opacity: 0; }
            }
        "#;
        assert!(parse(css).is_err());
    }
}
