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

/// One variable's value in a random variable graph
#[derive(Debug, Clone)]
enum Var {
    /// A number
    Literal(u16),
    /// `var(--vN)`
    Ref(usize),
    /// `var(--vN, literal)`
    RefOr(usize, u16),
    /// `var(--nope)`, never defined
    Undefined,
}

/// Up to this many variables, `--v0` ..
const VARS: usize = 5;

fn var_strategy() -> impl Strategy<Value = Var> {
    prop_oneof![
        (1..50_u16).prop_map(Var::Literal),
        (0..VARS).prop_map(Var::Ref),
        (0..VARS, 1..50_u16).prop_map(|(i, n)| Var::RefOr(i, n)),
        Just(Var::Undefined),
    ]
}

/// The variables `--v{i}` reaches, directly or not, fallbacks included
fn reaches(vars: &[Var], i: usize, target: usize, seen: &mut Vec<bool>) -> bool {
    let next = match vars[i] {
        Var::Ref(j) | Var::RefOr(j, _) => j,
        _ => return false,
    };
    if next == target {
        return true;
    }
    if seen[next] {
        return false;
    }
    seen[next] = true;
    reaches(vars, next, target, seen)
}

/// The value of `--v{i}` as CSS computes it; `None` when it is invalid
fn computed(vars: &[Var], i: usize) -> Option<u16> {
    if reaches(vars, i, i, &mut vec![false; vars.len()]) {
        return None;
    }
    match vars[i] {
        Var::Literal(n) => Some(n),
        Var::Ref(j) => computed(vars, j),
        Var::RefOr(j, n) => computed(vars, j).or(Some(n)),
        Var::Undefined => None,
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(500))]

    /// With a fallback, an undefined or cyclic reference yields the fallback
    /// (#1985)
    #[test]
    fn var_falls_back_for_every_invalid_variable(
        vars in prop::collection::vec(var_strategy(), VARS),
    ) {
        use revue::style::{Size, Style};
        let root: String = vars
            .iter()
            .enumerate()
            .map(|(i, var)| match var {
                Var::Literal(n) => format!("--v{i}: {n};"),
                Var::Ref(j) => format!("--v{i}: var(--v{j});"),
                Var::RefOr(j, n) => format!("--v{i}: var(--v{j}, {n});"),
                Var::Undefined => format!("--v{i}: var(--nope);"),
            })
            .collect();
        let rules: String = (0..VARS)
            .map(|i| format!(".r{i} {{ width: var(--v{i}, 99); }}"))
            .collect();
        let sheet = parse_css(&format!(":root {{ {root} }} {rules}")).unwrap();
        for i in 0..VARS {
            let style = sheet.apply(&format!(".r{i}"), &Style::default());
            let expected = computed(&vars, i).unwrap_or(99);
            prop_assert_eq!(style.sizing.width, Size::Fixed(expected), "--v{}", i);
        }
    }
}
