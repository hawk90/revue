//! A selector with something no selector can hold is invalid as a whole, and
//! its rule never applies, as in CSS: not the selector up to that point
//! (#1637)

use revue::dom::{parse_selector, parse_selectors};
use revue::style::Color;
use revue::testing::PipelineHarness;
use revue::widget::{vstack, Text};

#[test]
fn garbage_after_a_part_makes_the_selector_invalid() {
    for bad in [
        "Text<'_>",
        "Dock<'_>.no-such-class",
        "Text!",
        ".a$",
        "#b%",
        "A > B<",
        "A B)",
        "A ~ B ]",
    ] {
        assert!(parse_selector(bad).is_err(), "{bad}");
        assert!(parse_selectors(bad).is_err(), "{bad}");
    }
    // In a list, one invalid selector makes the list invalid
    assert!(parse_selectors("Text, Dock<'_>").is_err());
    assert!(parse_selectors("Dock<'_>, Text").is_err());
}

#[test]
fn the_end_and_a_lists_comma_still_end_a_selector() {
    for good in [
        "Text",
        "  Text  ",
        "Dock.a",
        "A > B",
        "A B",
        "A + B ~ C",
        "*",
    ] {
        assert!(parse_selector(good).is_ok(), "{good}");
    }
    assert_eq!(parse_selectors("Text , Dock.a").unwrap().len(), 2);
    assert_eq!(parse_selectors("Text,").unwrap().len(), 1);
    // A single-selector parse still names a list a list, not garbage
    let err = parse_selector("Text , Dock").unwrap_err();
    assert!(err.message.contains("parse_selectors"), "{}", err.message);
}

#[test]
fn an_invalid_selector_drops_only_its_rule() {
    // Each invalid rule would match `a` if read as the part before the
    // garbage; the valid rules around them still apply
    let css = "
        Text { color: #ff0000; }
        Text<'_> { color: #0000ff; }
        #b { color: #00ff00; }
        Text.x<y> { color: #0000ff; }
        .x, Text<'_> { background: #0000ff; }
        #b, #a { background: #00ff00; }
    ";
    let mut h = PipelineHarness::with_css(css, 20, 2);
    h.draw(
        &vstack()
            .child(Text::new("A").element_id("a").class("x"))
            .child(Text::new("B").element_id("b")),
    );
    assert_eq!(h.computed_color("a"), Some(Color::rgb(255, 0, 0)));
    assert_eq!(h.computed_color("b"), Some(Color::rgb(0, 255, 0)));
    // On the screen too: the text in its color, on the list rule's
    // background that the invalid list did not give it
    let cell = |y| {
        let c = h.buffer().get(0, y).unwrap();
        (c.symbol, c.fg, c.bg)
    };
    let green = Some(Color::rgb(0, 255, 0));
    assert_eq!(cell(0), ('A', Some(Color::rgb(255, 0, 0)), green));
    assert_eq!(cell(1), ('B', green, green));
}

#[test]
fn an_unclosed_not_is_invalid() {
    // #1645: the `)` that closes `:not(` is required, at the end, before
    // more parts, and inside a nested `:not(`
    for bad in [
        ":not(:hover",
        ":not(:hover ",
        "Text:not(:focus",
        "Text:not(:focus.a",
        ":not(:not(:hover)",
        ":not(:not(:hover",
        ":not(",
        ":not(:not(a))",
    ] {
        assert!(parse_selector(bad).is_err(), "{bad}");
        assert!(parse_selectors(bad).is_err(), "{bad}");
    }
    assert!(parse_selectors("Text, :not(:hover").is_err());
    let err = parse_selector(":not(:hover").unwrap_err();
    assert!(err.message.contains(":not("), "{}", err.message);
}

#[test]
fn a_closed_not_still_parses() {
    for good in [
        ":not(:hover)",
        ":not( :hover )",
        "Text:not(:focus).a",
        ":not(:not(:hover))",
        ":not(:nth-child(2))",
    ] {
        let sel = parse_selector(good).unwrap_or_else(|e| panic!("{good}: {}", e.message));
        assert!(sel.to_string().contains(":not("), "{good}: {sel}");
    }
    assert_eq!(
        parse_selector(":not(:not(:hover))").unwrap().to_string(),
        ":not(:not(:hover))"
    );
}

#[test]
fn an_unclosed_not_drops_its_rule() {
    // Read as `:not(:hover)`, the unclosed rule would color `a` blue
    let css = "
        Text { color: #ff0000; }
        Text:not(:hover { color: #0000ff; }
        #b:not(:focus) { color: #00ff00; }
    ";
    let mut h = PipelineHarness::with_css(css, 20, 2);
    h.draw(
        &vstack()
            .child(Text::new("A").element_id("a"))
            .child(Text::new("B").element_id("b")),
    );
    assert_eq!(h.computed_color("a"), Some(Color::rgb(255, 0, 0)));
    assert_eq!(h.computed_color("b"), Some(Color::rgb(0, 255, 0)));
    assert_eq!(
        h.buffer().get(0, 0).unwrap().fg,
        Some(Color::rgb(255, 0, 0))
    );
    assert_eq!(
        h.buffer().get(0, 1).unwrap().fg,
        Some(Color::rgb(0, 255, 0))
    );
}

#[test]
fn a_combinator_with_nothing_after_it_is_invalid() {
    for bad in ["Item >", "Item +", "Item ~", "Item > ", "A, Item >"] {
        let err = parse_selectors(bad).unwrap_err();
        assert_eq!(err.message, "Expected selector after combinator", "{bad}");
    }
    assert!(parse_selector("Item >").is_err());
}

#[test]
fn nested_parentheses_stay_inside_the_nth_argument() {
    // The argument runs to the `)` that closes the first `(`, not the
    // first `)`
    let err = parse_selector("Item:nth-child((1))").unwrap_err();
    assert_eq!(err.message, "Invalid nth argument: (1)");
}

#[test]
fn an_unquoted_attribute_value_holds_only_what_a_name_holds() {
    for bad in [
        "[title=a,b]",
        "[title=a!b]",
        "[title=x\"y]",
        "[title=a.b]",
        "[title=]",
        "Input[type=]",
    ] {
        assert!(parse_selector(bad).is_err(), "{bad}");
    }
    // The same characters quoted are a value
    for (css, value) in [
        ("[title=\"a,b\"]", "a,b"),
        ("[title='a!b']", "a!b"),
        ("[title='x\"y']", "x\"y"),
        ("[title=\"a.b\"]", "a.b"),
        ("[title=\"\"]", ""),
    ] {
        let printed = parse_selector(css).unwrap().to_string();
        assert!(printed.contains(value), "{css} -> {printed}");
    }
    // What a class or id name takes stays a bare value, as `.1a` and `.-` do
    for ok in ["[title=1a]", "[title=-]", "[title=a-b_c]", "[title=한글]"] {
        assert_eq!(parse_selector(ok).unwrap().to_string(), ok);
    }
}

#[test]
fn a_rule_whose_attribute_value_needs_quotes_is_dropped() {
    // The bad value makes the whole list invalid, so `#a` in it does not apply
    let css = "
        Text { color: #ff0000; }
        #a, Text[id=a!b] { color: #0000ff; }
        #a, Text[id=\"a!b\"] { background: #00ff00; }
    ";
    let mut h = PipelineHarness::with_css(css, 20, 1);
    h.draw(&vstack().child(Text::new("A").element_id("a")));
    assert_eq!(h.computed_color("a"), Some(Color::rgb(255, 0, 0)));
    let c = h.buffer().get(0, 0).unwrap();
    assert_eq!(c.bg, Some(Color::rgb(0, 255, 0)));
}
