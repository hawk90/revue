//! Property tests for the CSS parser

use proptest::prelude::*;
use revue::style::parse_css;

/// Valid declarations to pick from
const DECLARATIONS: &[(&str, &str)] = &[
    ("color", "red"),
    ("width", "10"),
    ("margin", "1 2"),
    ("x", "f(a; b)"),
    ("y", "\"a;b}\""),
    ("background", "rgb(1, 2, 3)"),
];

/// What CSS skips between declarations
const FILLER: &[&str] = &[
    "",
    " ",
    "\n\t",
    ";",
    ";;",
    "/* c */",
    "/* a: b; } */",
    " ; /**/ ;",
];

proptest! {
    #![proptest_config(ProptestConfig::with_cases(500))]

    /// Adding `;`, whitespace or comments between declarations gives the
    /// same declarations (#1984)
    #[test]
    fn filler_between_declarations_changes_nothing(
        picks in prop::collection::vec(
            (0..DECLARATIONS.len(), 0..FILLER.len(), 0..FILLER.len()),
            0..8,
        ),
    ) {
        let mut body = String::new();
        for &(declaration, before, after) in &picks {
            let (property, value) = DECLARATIONS[declaration];
            body.push_str(FILLER[before]);
            body.push_str(&format!("{property}: {value};"));
            body.push_str(FILLER[after]);
        }
        let sheet = parse_css(&format!(".a {{{body}}} .b {{ z: 1 }}")).unwrap();
        prop_assert_eq!(sheet.rules.len(), 2);
        let got: Vec<(&str, &str)> = sheet.rules[0]
            .declarations
            .iter()
            .map(|d| (d.property.as_str(), d.value.as_str()))
            .collect();
        let expected: Vec<(&str, &str)> =
            picks.iter().map(|&(d, _, _)| DECLARATIONS[d]).collect();
        prop_assert_eq!(got, expected);
    }
}
