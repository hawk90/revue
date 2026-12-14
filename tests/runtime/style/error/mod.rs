//! Error tests

use revue::style::{
    ErrorCode, ParseError, ParseErrors, RichParseError, Severity, SourceLocation, Suggestion,
    KNOWN_PROPERTIES,
};

#[test]
fn test_source_location_from_offset() {
    let source = "line1\nline2\nline3";
    let loc = SourceLocation::from_offset(source, 6);
    assert_eq!(loc.line, 2);
    assert_eq!(loc.column, 1);
}

#[test]
fn test_error_code_all_codes() {
    for (code, text) in [
        (ErrorCode::InvalidSyntax, "E001"),
        (ErrorCode::UnknownProperty, "E002"),
        (ErrorCode::InvalidValue, "E003"),
        (ErrorCode::MissingBrace, "E004"),
        (ErrorCode::MissingSemicolon, "E005"),
        (ErrorCode::InvalidSelector, "E006"),
        (ErrorCode::UndefinedVariable, "E007"),
        (ErrorCode::InvalidColor, "E008"),
        (ErrorCode::InvalidNumber, "E009"),
        (ErrorCode::EmptyRule, "E010"),
    ] {
        assert_eq!(code.code(), text, "{code:?}");
        // Display shows the code
        assert_eq!(code.to_string(), text, "{code:?}");
    }
}

#[test]
fn test_error_code_descriptions() {
    for (code, description) in [
        (ErrorCode::InvalidSyntax, "invalid syntax"),
        (ErrorCode::UnknownProperty, "unknown CSS property"),
        (ErrorCode::InvalidValue, "invalid property value"),
        (ErrorCode::MissingBrace, "missing closing brace '}'"),
        (ErrorCode::MissingSemicolon, "missing semicolon ';'"),
        (ErrorCode::InvalidSelector, "invalid CSS selector"),
        (ErrorCode::UndefinedVariable, "undefined CSS variable"),
        (ErrorCode::InvalidColor, "invalid color format"),
        (ErrorCode::InvalidNumber, "invalid number or unit"),
        (ErrorCode::EmptyRule, "empty CSS rule"),
    ] {
        assert_eq!(code.description(), description, "{code:?}");
    }
}

#[test]
fn test_error_code_help() {
    for (code, help) in [
        (
            ErrorCode::InvalidSyntax,
            "Check for mismatched brackets, quotes, or unexpected characters",
        ),
        (
            ErrorCode::UnknownProperty,
            "Check spelling or see the supported properties list",
        ),
        (
            ErrorCode::InvalidValue,
            "The value format doesn't match what this property expects",
        ),
        (
            ErrorCode::MissingBrace,
            "Every '{' must have a matching '}'",
        ),
        (
            ErrorCode::MissingSemicolon,
            "Each CSS declaration should end with ';'",
        ),
        (
            ErrorCode::InvalidSelector,
            "Selectors should be like '.class', '#id', or 'element'",
        ),
        (
            ErrorCode::UndefinedVariable,
            "Define variables in :root { --name: value; }",
        ),
        (
            ErrorCode::InvalidColor,
            "Use formats like #rgb, #rrggbb, rgb(r,g,b), or named colors",
        ),
        (
            ErrorCode::InvalidNumber,
            "Numbers should be like '10', '10px', '50%', or '0.5'",
        ),
        (
            ErrorCode::EmptyRule,
            "Add at least one property declaration inside the rule",
        ),
    ] {
        assert_eq!(code.help(), help, "{code:?}");
    }
}

#[test]
fn test_severity_labels() {
    assert_eq!(Severity::Error.label(), "error");
    assert_eq!(Severity::Warning.label(), "warning");
    assert_eq!(Severity::Hint.label(), "hint");
}

#[test]
fn test_severity_colors() {
    assert_eq!(Severity::Error.color(), RED);
    assert_eq!(Severity::Warning.color(), YELLOW);
    assert_eq!(Severity::Hint.color(), CYAN);
}

#[test]
fn test_source_location_new() {
    let loc = SourceLocation::new(5, 10, 50, 3);
    assert_eq!(loc.line, 5);
    assert_eq!(loc.column, 10);
    assert_eq!(loc.offset, 50);
    assert_eq!(loc.length, 3);
}

#[test]
fn test_source_location_from_offset_first_line() {
    let source = "hello world";
    let loc = SourceLocation::from_offset(source, 6);
    assert_eq!(loc.line, 1);
    assert_eq!(loc.column, 7);
}

#[test]
fn test_source_location_from_offset_multiline() {
    let source = "line1\nline2\nline3";
    let loc = SourceLocation::from_offset(source, 12);
    assert_eq!(loc.line, 3);
    assert_eq!(loc.column, 1);
}

#[test]
fn test_source_location_from_offset_len() {
    let source = "ab\nhello world";
    assert_eq!(
        SourceLocation::from_offset_len(source, 9, 5),
        SourceLocation::new(2, 7, 9, 5)
    );
}

#[test]
fn test_source_location_from_offset_empty() {
    let source = "";
    let loc = SourceLocation::from_offset(source, 0);
    assert_eq!(loc.line, 1);
    assert_eq!(loc.column, 1);
}

#[test]
fn test_suggestion_new() {
    let suggestion = Suggestion::new("try something else");
    assert_eq!(suggestion.message, "try something else");
    assert!(suggestion.replacement.is_none());
}

#[test]
fn test_suggestion_with_fix() {
    let suggestion = Suggestion::with_fix("did you mean", "color");
    assert_eq!(suggestion.message, "did you mean");
    assert_eq!(suggestion.replacement, Some("color".to_string()));
}

#[test]
fn test_rich_parse_error_new() {
    let loc = SourceLocation::new(1, 5, 4, 3);
    let error = RichParseError::new(ErrorCode::InvalidValue, "invalid value", loc);

    assert_eq!(error.code, ErrorCode::InvalidValue);
    assert_eq!(error.severity, Severity::Error);
    assert_eq!(error.message, "invalid value");
    assert!(error.suggestions.is_empty());
    assert!(error.notes.is_empty());
}

#[test]
fn test_rich_parse_error_severity() {
    let error = RichParseError::new(
        ErrorCode::EmptyRule,
        "empty rule",
        SourceLocation::default(),
    )
    .severity(Severity::Warning);

    assert_eq!(error.severity, Severity::Warning);
}

#[test]
fn test_rich_parse_error_suggest() {
    let error = RichParseError::new(
        ErrorCode::UnknownProperty,
        "unknown property",
        SourceLocation::default(),
    )
    .suggest(Suggestion::new("check spelling"))
    .suggest(Suggestion::with_fix("did you mean", "color"));

    // In the order given
    let got: Vec<(&str, Option<&str>)> = error
        .suggestions
        .iter()
        .map(|s| (s.message.as_str(), s.replacement.as_deref()))
        .collect();
    assert_eq!(
        got,
        [("check spelling", None), ("did you mean", Some("color"))]
    );
}

#[test]
fn test_rich_parse_error_note() {
    let error = RichParseError::new(
        ErrorCode::InvalidSyntax,
        "syntax error",
        SourceLocation::default(),
    )
    .note("see documentation");

    assert_eq!(error.notes.len(), 1);
    assert_eq!(error.notes[0], "see documentation");
}

#[test]
fn test_rich_parse_error_chained() {
    let error = RichParseError::new(
        ErrorCode::UnknownProperty,
        "unknown 'colr'",
        SourceLocation::new(2, 3, 10, 4),
    )
    .severity(Severity::Warning)
    .suggest(Suggestion::with_fix("did you mean", "color"))
    .note("color is a valid CSS property");

    assert_eq!(error.code, ErrorCode::UnknownProperty);
    assert_eq!(error.message, "unknown 'colr'");
    assert_eq!(error.location, SourceLocation::new(2, 3, 10, 4));
    assert_eq!(error.severity, Severity::Warning);
    assert_eq!(error.suggestions.len(), 1);
    assert_eq!(error.suggestions[0].message, "did you mean");
    assert_eq!(error.suggestions[0].replacement.as_deref(), Some("color"));
    assert_eq!(
        error.notes,
        vec!["color is a valid CSS property".to_string()]
    );
}

#[test]
fn test_rich_parse_error_display() {
    let error = RichParseError::new(
        ErrorCode::InvalidColor,
        "invalid color format",
        SourceLocation::new(3, 10, 25, 5),
    );

    assert_eq!(
        error.to_string(),
        "[E008] invalid color format (line 3, column 10)"
    );
}

#[test]
fn test_rich_parse_error_plain_text() {
    // No suggestions or notes: the header and the snippet only
    let source = ".button { color: invalid; }";
    let error = RichParseError::new(
        ErrorCode::InvalidValue,
        "invalid color value",
        SourceLocation::new(1, 18, 17, 7),
    );

    assert_eq!(
        error.plain_text(source),
        "error: [E003] invalid color value\n\
         \x20 --> line 1, column 18\n\
         \x20 1 | .button { color: invalid; }\n\
         \x20   |                  ^^^^^^^\n"
    );
}

#[test]
fn test_parse_errors_new_and_default_are_empty() {
    assert!(ParseErrors::new().is_empty());
    assert_eq!(ParseErrors::new().len(), 0);
    assert!(ParseErrors::default().is_empty());
    // Default is new(): room for ten errors, not none (#1989)
    assert!(!ParseErrors::default().is_full());
}

#[test]
fn test_parse_errors_max_errors() {
    let error = || RichParseError::new(ErrorCode::InvalidSyntax, "e", SourceLocation::default());
    // Full at the limit set, not before
    let mut errors = ParseErrors::new().max_errors(5);
    for _ in 0..4 {
        errors.push(error());
    }
    assert!(!errors.is_full());
    errors.push(error());
    assert!(errors.is_full());

    // The default limit of new() is 10
    let mut errors = ParseErrors::new();
    for _ in 0..9 {
        errors.push(error());
    }
    assert!(!errors.is_full());
    errors.push(error());
    assert!(errors.is_full());
}

#[test]
fn test_parse_errors_is_full() {
    let mut errors = ParseErrors::new().max_errors(2);

    errors.push(RichParseError::new(
        ErrorCode::InvalidSyntax,
        "error 1",
        SourceLocation::default(),
    ));
    assert!(!errors.is_full());

    errors.push(RichParseError::new(
        ErrorCode::InvalidSyntax,
        "error 2",
        SourceLocation::default(),
    ));
    assert!(errors.is_full());
}

#[test]
fn test_parse_errors_has_errors_only_for_error_severity() {
    let mut errors = ParseErrors::new();
    assert!(!errors.has_errors());

    errors.push(
        RichParseError::new(ErrorCode::EmptyRule, "warning", SourceLocation::default())
            .severity(Severity::Warning),
    );
    errors.push(
        RichParseError::new(ErrorCode::EmptyRule, "hint", SourceLocation::default())
            .severity(Severity::Hint),
    );
    assert!(!errors.has_errors());

    errors.push(RichParseError::new(
        ErrorCode::InvalidSyntax,
        "error",
        SourceLocation::default(),
    ));
    assert!(errors.has_errors());
}

#[test]
fn test_parse_errors_get_errors() {
    let mut errors = ParseErrors::new();
    for message in ["first", "second"] {
        errors.push(RichParseError::new(
            ErrorCode::InvalidSyntax,
            message,
            SourceLocation::default(),
        ));
    }

    // In the order pushed
    let messages: Vec<&str> = errors.errors().iter().map(|e| e.message.as_str()).collect();
    assert_eq!(messages, ["first", "second"]);
}

#[test]
fn test_parse_errors_pretty_print() {
    let error = RichParseError::new(
        ErrorCode::InvalidSyntax,
        "syntax error",
        SourceLocation::new(1, 1, 0, 1),
    );
    let mut errors = ParseErrors::new();
    errors.push(error.clone());

    // Each error, a blank line, then the summary
    let source = "invalid { }";
    assert_eq!(
        errors.pretty_print(source),
        format!(
            "{}\n{BOLD}1 error(s), 0 warning(s){RESET}\n",
            error.pretty_print(source)
        )
    );
}

#[test]
fn test_known_properties_contains_common() {
    assert!(KNOWN_PROPERTIES.contains(&"color"));
    assert!(KNOWN_PROPERTIES.contains(&"background"));
    assert!(KNOWN_PROPERTIES.contains(&"padding"));
    assert!(KNOWN_PROPERTIES.contains(&"margin"));
    assert!(KNOWN_PROPERTIES.contains(&"border"));
    assert!(KNOWN_PROPERTIES.contains(&"width"));
    assert!(KNOWN_PROPERTIES.contains(&"height"));
}

#[test]
fn test_known_properties_contains_flex() {
    assert!(KNOWN_PROPERTIES.contains(&"display"));
    assert!(KNOWN_PROPERTIES.contains(&"flex-direction"));
    assert!(KNOWN_PROPERTIES.contains(&"justify-content"));
    assert!(KNOWN_PROPERTIES.contains(&"align-items"));
}

#[test]
fn test_known_properties_contains_grid() {
    assert!(KNOWN_PROPERTIES.contains(&"grid-template-columns"));
    assert!(KNOWN_PROPERTIES.contains(&"grid-template-rows"));
    assert!(KNOWN_PROPERTIES.contains(&"grid-column"));
    assert!(KNOWN_PROPERTIES.contains(&"grid-row"));
}

// =============================================================================
// Exact output of pretty_print / plain_text (#1861)
// =============================================================================

const RESET: &str = "\x1b[0m";
const BOLD: &str = "\x1b[1m";
const DIM: &str = "\x1b[2m";
const BLUE: &str = "\x1b[34m";
const CYAN: &str = "\x1b[36m";
const RED: &str = "\x1b[31m";
const YELLOW: &str = "\x1b[33m";

#[test]
fn test_pretty_print_middle_line_shows_both_context_lines_hint_and_fix() {
    let source = "a {\n  colr: red;\n}";
    let error = RichParseError::new(
        ErrorCode::UnknownProperty,
        "unknown property 'colr'",
        SourceLocation::new(2, 3, 6, 4),
    )
    .suggest(Suggestion::with_fix("did you mean 'color'?", "color"))
    .suggest(Suggestion::new("check the list"))
    .note("first note");

    let expected = format!(
        "{BOLD}{RED}error: {RESET}[E002]{RESET} unknown property 'colr'\n\
         \x20 {BLUE}-->{RESET} line 2, column 3\n\
         \x20 {DIM}  1 |{RESET} a {{\n\
         \x20 {BLUE}  2 |{RESET}   colr: red;\n\
         \x20     |   {RED}^^^^{RESET} did you mean 'color'?\n\
         \x20 {DIM}  3 |{RESET} }}\n\
         \n  {CYAN}help:{RESET} try `color`\
         \n  {CYAN}note:{RESET} first note\
         \n  {CYAN}help:{RESET} Check spelling or see the supported properties list\n"
    );
    assert_eq!(error.pretty_print(source), expected);
}

#[test]
fn test_pretty_print_single_line_has_no_context_lines() {
    let source = "x";
    let error = RichParseError::new(
        ErrorCode::InvalidSyntax,
        "bad",
        SourceLocation::new(1, 1, 0, 0),
    )
    .severity(Severity::Warning);

    let expected = format!(
        "{BOLD}{YELLOW}warning: {RESET}[E001]{RESET} bad\n\
         \x20 {BLUE}-->{RESET} line 1, column 1\n\
         \x20 {BLUE}  1 |{RESET} x\n\
         \x20     | {YELLOW}^{RESET}\n\
         \n  {CYAN}help:{RESET} {}\n",
        ErrorCode::InvalidSyntax.help()
    );
    // length 0 still draws one caret
    assert_eq!(error.pretty_print(source), expected);
}

#[test]
fn test_pretty_print_line_past_source_end_skips_snippet() {
    let error = RichParseError::new(
        ErrorCode::MissingBrace,
        "unclosed",
        SourceLocation::new(2, 1, 0, 1),
    );
    let expected = format!(
        "{BOLD}{RED}error: {RESET}[E004]{RESET} unclosed\n\
         \x20 {BLUE}-->{RESET} line 2, column 1\n\
         \n  {CYAN}help:{RESET} {}\n",
        ErrorCode::MissingBrace.help()
    );
    // One past the last line: the first line with no source to show.
    assert_eq!(error.pretty_print("a {\n"), expected);
}

#[test]
fn test_plain_text_with_suggestions_and_notes() {
    let source = "a {\n  colr: red;\n}";
    let error = RichParseError::new(
        ErrorCode::UnknownProperty,
        "unknown property 'colr'",
        SourceLocation::new(2, 3, 6, 4),
    )
    .suggest(Suggestion::with_fix("did you mean 'color'?", "color"))
    .suggest(Suggestion::new("check the list"))
    .note("first note");

    assert_eq!(
        error.plain_text(source),
        "error: [E002] unknown property 'colr'\n\
         \x20 --> line 2, column 3\n\
         \x20 2 |   colr: red;\n\
         \x20   |   ^^^^\n\
         \x20 help: did you mean 'color'?\n\
         \x20   try: color\n\
         \x20 help: check the list\n\
         \x20 note: first note\n"
    );
}

#[test]
fn test_plain_text_line_past_source_end_skips_snippet() {
    let error = RichParseError::new(
        ErrorCode::MissingBrace,
        "unclosed",
        SourceLocation::new(3, 1, 0, 1),
    )
    .severity(Severity::Hint);
    assert_eq!(
        error.plain_text("a {"),
        "hint: [E004] unclosed\n  --> line 3, column 1\n"
    );
}

#[test]
fn test_parse_errors_pretty_print_empty_has_no_summary() {
    assert_eq!(ParseErrors::new().pretty_print("a {}"), "");
}

#[test]
fn test_parse_errors_pretty_print_counts_warnings_and_skips_hints() {
    let mut errors = ParseErrors::new();
    errors.push(
        RichParseError::new(ErrorCode::EmptyRule, "w", SourceLocation::new(9, 1, 0, 1))
            .severity(Severity::Warning),
    );
    errors.push(
        RichParseError::new(ErrorCode::EmptyRule, "h", SourceLocation::new(9, 1, 0, 1))
            .severity(Severity::Hint),
    );
    let output = errors.pretty_print("");
    assert!(
        output.ends_with(&format!("\n{BOLD}0 error(s), 1 warning(s){RESET}\n")),
        "{output:?}"
    );

    let mut hints_only = ParseErrors::new();
    hints_only.push(
        RichParseError::new(ErrorCode::EmptyRule, "h", SourceLocation::new(9, 1, 0, 1))
            .severity(Severity::Hint),
    );
    let output = hints_only.pretty_print("");
    assert!(!output.contains("error(s)"), "{output:?}");
}

#[test]
fn test_suggest_property_finds_close_names_only() {
    use revue::style::suggest_property;

    let found = suggest_property("colr");
    assert_eq!(found.first(), Some(&"color"));
    assert!(found.len() <= 3);
    // Too far from every known property
    assert!(suggest_property("zzzzzzzzzz").is_empty());
    // Distance must also be below the input length: "xyz" is 3 edits from
    // "top" and "gap", but 3 is not below its length
    assert!(suggest_property("xyz").is_empty());
    assert!(suggest_property("").is_empty());
}

// =====================================================
// pretty printing at the edges, and ParseError (#1861)
// =====================================================

#[test]
fn test_pretty_print_widens_the_gutter_for_the_line_after_the_error() {
    // Line 999's snippet ends with line 1000, so every gutter is 4 wide.
    let source: String = (1..=1000).map(|n| format!("line{n}\n")).collect();
    let error = RichParseError::new(
        ErrorCode::InvalidValue,
        "bad",
        SourceLocation::new(999, 1, 0, 1),
    );
    let pretty = error.pretty_print(&source);
    assert!(
        pretty.contains("\x1b[2m 998 |\x1b[0m line998\n"),
        "{pretty:?}"
    );
    assert!(
        pretty.contains("\x1b[34m 999 |\x1b[0m line999\n"),
        "{pretty:?}"
    );
    assert!(
        pretty.contains("\x1b[2m1000 |\x1b[0m line1000\n"),
        "{pretty:?}"
    );
}

#[test]
fn test_parse_errors_count_what_was_pushed() {
    let mut errors = ParseErrors::new();
    errors.push(RichParseError::new(
        ErrorCode::InvalidValue,
        "one",
        SourceLocation::default(),
    ));
    errors.push(RichParseError::new(
        ErrorCode::EmptyRule,
        "two",
        SourceLocation::default(),
    ));
    assert_eq!(errors.len(), 2);
    assert!(!errors.is_empty());
}

#[test]
fn test_parse_error_display_and_pretty_print() {
    let error = ParseError::new("expected '}'", 2, 3);
    assert_eq!(
        error.to_string(),
        "[E001] CSS error at line 2, column 3: expected '}'"
    );

    let source = ".a {\n  x: 1;\n";
    let pretty = error.pretty_print(source);
    assert_eq!(pretty, error.to_rich().pretty_print(source));
    assert!(pretty.contains("E001"), "{pretty:?}");
    assert!(pretty.contains("expected '}'"), "{pretty:?}");
    assert!(pretty.contains("line 2, column 3"), "{pretty:?}");
    assert!(pretty.contains("  x: 1;"), "{pretty:?}");
}

// =============================================================================
// The caret under wide characters and tabs (#1989)
// =============================================================================

/// The caret line of `plain_text` for an error at byte `offset` of `source`,
/// one char long
fn caret_line(source: &str, offset: usize) -> String {
    let location = SourceLocation::from_offset(source, offset);
    let error = RichParseError::new(ErrorCode::InvalidValue, "x", location);
    error.plain_text(source).lines().nth(3).unwrap().to_string()
}

#[test]
fn test_caret_lands_under_the_error_after_wide_chars_and_tabs() {
    for (source, offset, caret) in [
        // ASCII: one space per char
        ("a: b", 3, "    |    ^"),
        // A CJK char and an emoji take two columns each
        ("中: b", 5, "    |     ^"),
        ("😀😀: b", 10, "    |       ^"),
        // A combining mark takes none
        ("e\u{301}: b", 5, "    |    ^"),
        // A tab stays a tab, so the caret follows the line however it is drawn
        ("\t\tx: b", 5, "    | \t\t   ^"),
        ("a\tb", 2, "    |  \t^"),
        // On a later line, only that line counts
        ("中中\n中x", 10, "    |   ^"),
    ] {
        assert_eq!(caret_line(source, offset), caret, "{source:?}");
    }
}

#[test]
fn test_pretty_print_caret_after_a_wide_char() {
    let source = "中 { x }";
    let error = RichParseError::new(
        ErrorCode::InvalidValue,
        "bad",
        SourceLocation::from_offset(source, 6),
    );
    let caret = error
        .pretty_print(source)
        .lines()
        .nth(3)
        .unwrap()
        .to_string();
    assert_eq!(caret, format!("      |      {RED}^{RESET}"));
}
