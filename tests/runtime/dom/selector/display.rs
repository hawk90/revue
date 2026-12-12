//! A selector prints in CSS syntax that parses back to the same selector

use proptest::prelude::*;
use revue::dom::parse_selector;

fn round_trip(css: &str) -> String {
    parse_selector(css)
        .unwrap_or_else(|e| panic!("{css}: {}", e.message))
        .to_string()
}

#[test]
fn attribute_selectors_round_trip() {
    for css in [
        "[disabled]",
        "Input[disabled]",
        "Input[type=text]",
        "[a~=b]",
        "[a|=b]",
        "[a^=b]",
        "[a$=b]",
        "[a*=b]",
        "[a=b i]",
        // In parsed order, after the classes and before the pseudo-classes
        "Input#name.x.y[b][a=c]:focus",
        "Box > Input[type=text] + [checked]",
    ] {
        assert_eq!(round_trip(css), css);
    }
}

#[test]
fn attribute_values_are_quoted_only_when_they_must_be() {
    // Quotes around a plain value are dropped
    assert_eq!(round_trip("[type=\"text\"]"), "[type=text]");
    assert_eq!(round_trip("[type='text']"), "[type=text]");
    // Anything a class name could not hold is quoted, with the quote the value
    // does not hold
    assert_eq!(round_trip("[a=\"two words\"]"), "[a=\"two words\"]");
    assert_eq!(round_trip("[a=\"x]y\"]"), "[a=\"x]y\"]");
    assert_eq!(round_trip("[a=\"\"]"), "[a=\"\"]");
    assert_eq!(round_trip("[a='say \"hi\"']"), "[a='say \"hi\"']");
    assert_eq!(round_trip("[a=\"'x\"]"), "[a=\"'x\"]");
    assert_eq!(round_trip("[a='x\"y']"), "[a='x\"y']");
    assert_eq!(round_trip("[a=\"a,b\"]"), "[a=\"a,b\"]");
    assert_eq!(round_trip("[a=\"1a\"]"), "[a=1a]");
    // Wide and case-insensitive values
    assert_eq!(round_trip("[title=\"한 글\" i]"), "[title=\"한 글\" i]");
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(256))]

    /// Printing and parsing again gives the same selector
    #[test]
    fn attribute_selectors_parse_back_to_themselves(
        name in "[a-z][a-z0-9_-]{0,6}",
        op in prop::sample::select(vec!["", "=", "~=", "|=", "^=", "$=", "*="]),
        value in "[a-z0-9 \\]'\"한-]{0,6}",
        insensitive in any::<bool>(),
    ) {
        let quoted = if value.contains('"') { format!("'{value}'") } else { format!("\"{value}\"") };
        prop_assume!(!(value.contains('"') && value.contains('\'')));
        let flag = if insensitive && !op.is_empty() { " i" } else { "" };
        let value_part = if op.is_empty() { String::new() } else { quoted };
        let css = format!("Input[{name}{op}{value_part}{flag}]");
        let parsed = parse_selector(&css).unwrap();
        let again = parse_selector(&parsed.to_string()).unwrap();
        prop_assert_eq!(again.parts, parsed.parts);
    }
}
