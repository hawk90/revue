//! Selector syntax at its edges: operators, the case flag, nth arguments,
//! and the selector builder
//!
//! Unclosed brackets and nth arguments (#1901) and parts glued without a
//! space (#1906) still parse today and are left out.

use revue::dom::{
    parse_selector, parse_selectors, Combinator, NthExpr, PseudoClass, Selector, SelectorPart,
};

#[test]
fn an_operator_sign_without_its_equals_is_invalid() {
    for bad in ["[a~b]", "[a|b]", "[a^b]", "[a$b]", "[a*b]", "[a~]"] {
        assert!(parse_selector(bad).is_err(), "{bad}");
        assert!(parse_selectors(bad).is_err(), "{bad}");
    }
}

#[test]
fn each_operator_parses_to_its_kind() {
    // `AttributeOp` cannot be named outside the crate (#1905), so the kind is
    // read back through the selector's printed form
    for (css, printed) in [
        ("[a=b]", "[a=b]"),
        ("[a~=b]", "[a~=b]"),
        ("[a|=b]", "[a|=b]"),
        ("[a^=b]", "[a^=b]"),
        ("[a$=b]", "[a$=b]"),
        ("[a*=b]", "[a*=b]"),
        ("[ a = b ]", "[a=b]"),
        ("[ a ]", "[a]"),
    ] {
        let sel = parse_selector(css).unwrap_or_else(|e| panic!("{css}: {}", e.message));
        assert_eq!(sel.to_string(), printed, "{css}");
        let attr = &sel.parts[0].0.attributes[0];
        assert_eq!(attr.name, "a", "{css}");
        assert!(!attr.case_insensitive, "{css}");
    }
}

#[test]
fn the_case_flag_is_i_in_either_case() {
    for css in ["[a=b i]", "[a=b I]", "[a=\"b\" I]", "[a=b  i ]"] {
        let sel = parse_selector(css).unwrap_or_else(|e| panic!("{css}: {}", e.message));
        assert!(sel.parts[0].0.attributes[0].case_insensitive, "{css}");
    }
}

#[test]
fn an_attribute_without_a_name_is_invalid() {
    for bad in ["[]", "[=b]", "[ ]"] {
        assert!(parse_selector(bad).is_err(), "{bad}");
    }
}

#[test]
fn nth_needs_a_parenthesized_an_plus_b() {
    for bad in [
        ":nth-child",
        ":nth-child 2",
        ":nth-last-child",
        ":nth-child((2))",
        ":nth-child(x)",
        ":nth-child(xn+1)",
        ":nth-child(2n+x)",
        ":not",
        ":not 2",
    ] {
        assert!(parse_selector(bad).is_err(), "{bad}");
    }
}

#[test]
fn nth_arguments() {
    for (css, a, b) in [
        (":nth-child(+n)", 1, 0),
        (":nth-child(-n)", -1, 0),
        (":nth-child(2n - 1)", 2, -1),
        (":nth-child( 3n + 2 )", 3, 2),
        (":nth-child(ODD)", 2, 1),
        (":nth-child(Even)", 2, 0),
        (":nth-child(-4)", 0, -4),
    ] {
        let sel = parse_selector(css).unwrap_or_else(|e| panic!("{css}: {}", e.message));
        assert_eq!(
            sel.parts[0].0.pseudo_classes,
            [PseudoClass::NthChild(NthExpr::new(a, b))],
            "{css}"
        );
    }
}

#[test]
fn nth_expressions_print_with_their_sign() {
    for (a, b, text) in [
        (1, 2, "n+2"),
        (1, -2, "n-2"),
        (-1, 0, "-n"),
        (-1, 2, "-n+2"),
        (-1, -2, "-n-2"),
        (3, 2, "3n+2"),
        (3, -1, "3n-1"),
        (-2, 3, "-2n+3"),
        (0, -4, "-4"),
    ] {
        let expr = NthExpr::new(a, b);
        assert_eq!(expr.to_string(), text, "{a}n{b:+}");
        // And it reads back as the same expression
        let css = format!(":nth-child({text})");
        assert_eq!(
            parse_selector(&css).unwrap().parts[0].0.pseudo_classes,
            [PseudoClass::NthChild(expr)],
            "{css}"
        );
    }
}

#[test]
fn nth_matches_only_n_from_zero_up() {
    // 2n+3: 3, 5, 7, ... and not 1, which would need n = -1
    let expr = NthExpr::new(2, 3);
    assert!(!expr.matches(1));
    assert!(!expr.matches(2));
    assert!(expr.matches(3));
    assert!(!expr.matches(4));
    assert!(expr.matches(5));
    // -2n+5: 5, 3, 1
    let expr = NthExpr::new(-2, 5);
    assert!(expr.matches(1));
    assert!(!expr.matches(2));
    assert!(expr.matches(3));
    assert!(expr.matches(5));
    assert!(!expr.matches(7));
    // 0n+0 matches no position, since positions start at 1
    assert!(!NthExpr::new(0, 0).matches(1));
}

#[test]
fn then_on_an_empty_selector_starts_it() {
    let sel = Selector::empty().then(Combinator::Child, SelectorPart::element("Button"));
    // No part on the left to hold the combinator
    assert_eq!(sel.parts.len(), 1);
    assert_eq!(sel.parts[0].1, None);
    assert_eq!(sel.to_string(), "Button");
}

#[test]
fn the_builder_prints_each_combinator() {
    let sel = Selector::new(SelectorPart::element("A"))
        .then(Combinator::AdjacentSibling, SelectorPart::element("B"))
        .then(Combinator::GeneralSibling, SelectorPart::element("C"))
        .child(SelectorPart::element("D"))
        .descendant(SelectorPart::element("E"));
    assert_eq!(sel.to_string(), "A + B ~ C > D E");
    let back = parse_selector(&sel.to_string()).unwrap();
    assert_eq!(back.parts.len(), 5);
    assert_eq!(back.to_string(), sel.to_string());
}
