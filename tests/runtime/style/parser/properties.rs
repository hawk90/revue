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

/// Any `i16`, weighted toward the small values and the extremes
fn line() -> impl Strategy<Value = i16> {
    prop_oneof![
        any::<i16>(),
        -3..4_i16,
        Just(i16::MIN),
        Just(i16::MIN + 1),
        Just(i16::MAX),
    ]
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(500))]

    /// Any `i16` pair, in each placement form, parses without a panic and
    /// never gives a negative start, a span below 1 or a span of `i16::MIN`
    /// (the layout's extremes are tested in src/runtime/layout/grid.rs; #1986)
    #[test]
    fn grid_placement_never_panics(a in line(), b in line()) {
        use revue::style::Style;
        for value in [
            format!("{a}"),
            format!("span {a}"),
            format!("{a} / {b}"),
            format!("{a} / span {b}"),
            format!("auto / {b}"),
        ] {
            let sheet =
                parse_css(&format!(".c {{ grid-column: {value}; grid-row: {value}; }}")).unwrap();
            let style = sheet.apply(".c", &Style::default());
            for placement in [style.layout.grid_column, style.layout.grid_row] {
                prop_assert!(placement.start >= 0, "{value}: {placement:?}");
                prop_assert!(placement.end > i16::MIN, "{value}: {placement:?}");
                if value.contains("span") && placement != Default::default() {
                    prop_assert!(placement.end < 0, "{value}: {placement:?}");
                }
            }
        }
    }
}

/// Every property `apply_declaration` knows, with a valid value that differs
/// from the default
const VALID: &[(&str, &str)] = &[
    ("display", "grid"),
    ("position", "absolute"),
    ("flex-direction", "column"),
    ("justify-content", "center"),
    ("align-items", "center"),
    ("align-self", "center"),
    ("flex-wrap", "wrap"),
    ("flex-grow", "2"),
    ("flex", "3"),
    ("order", "4"),
    ("gap", "1"),
    ("column-gap", "2"),
    ("row-gap", "3"),
    ("grid-template-columns", "1fr 2fr"),
    ("grid-template-rows", "1fr 2fr"),
    ("grid-column", "1 / 3"),
    ("grid-row", "span 2"),
    ("top", "1"),
    ("right", "2"),
    ("bottom", "3"),
    ("left", "4"),
    ("z-index", "5"),
    ("padding", "1 2"),
    ("margin", "1 2 3"),
    ("padding-top", "1"),
    ("padding-right", "2"),
    ("padding-bottom", "3"),
    ("padding-left", "4"),
    ("margin-top", "1"),
    ("margin-right", "2"),
    ("margin-bottom", "3"),
    ("margin-left", "4"),
    ("width", "10"),
    ("height", "50%"),
    ("min-width", "1"),
    ("max-width", "20"),
    ("min-height", "1"),
    ("max-height", "calc(50% + 1)"),
    ("border-style", "solid"),
    ("border", "rounded red"),
    ("border-color", "red"),
    ("color", "red"),
    ("background", "blue"),
    ("background-color", "blue"),
    ("opacity", "0.5"),
    ("visible", "false"),
    ("visibility", "hidden"),
    ("text-align", "center"),
    ("font-weight", "bold"),
    ("text-decoration", "underline"),
    ("text-decoration-line", "line-through"),
    ("overflow", "hidden"),
    ("overflow-x", "scroll"),
    ("overflow-y", "auto"),
];

/// Values no property takes
const INVALID: &[&str] = &[
    "bogus",
    "var(--nope)",
    "#zz",
    "-",
    "\"x\"",
    "!",
    "NaN",
    "inf",
    "-1e400",
];

proptest! {
    #![proptest_config(ProptestConfig::with_cases(500))]

    /// For every property, an invalid value after a valid one keeps the
    /// valid one (#1987)
    #[test]
    fn an_invalid_value_keeps_the_valid_one(
        property in 0..VALID.len(),
        invalid in 0..INVALID.len(),
    ) {
        use revue::style::Style;
        let (property, valid) = VALID[property];
        let invalid = INVALID[invalid];
        let apply = |declarations: &str| {
            parse_css(&format!(".a {{ {declarations} }}"))
                .unwrap()
                .apply(".a", &Style::default())
        };
        let expected = apply(&format!("{property}: {valid};"));
        prop_assert_ne!(&expected, &Style::default(), "{}: {}", property, valid);
        let got = apply(&format!("{property}: {valid}; {property}: {invalid};"));
        prop_assert_eq!(got, expected, "{}: {}", property, invalid);
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(500))]

    /// `hsl(h + 360k, s, l)` is `hsl(h, s, l)` (#1988)
    #[test]
    fn hsl_hue_wraps_every_turn(
        h in 0..360_i32,
        k in -20..20_i32,
        s in 0..=100_u8,
        l in 0..=100_u8,
    ) {
        use revue::style::Style;
        let color = |hue: i32| {
            parse_css(&format!(".a {{ color: hsl({hue}, {s}%, {l}%); }}"))
                .unwrap()
                .apply(".a", &Style::default())
                .visual
                .color
        };
        prop_assert_eq!(color(h + 360 * k), color(h));
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(500))]

    /// `rgb(r, g, b)` in any letter case is `Color::rgb(r, g, b)` (#1990)
    #[test]
    fn rgb_in_any_case(r: u8, g: u8, b: u8, upper in prop::array::uniform4(any::<bool>())) {
        use revue::style::{Color, Style};
        let name: String = "rgba"
            .chars()
            .zip(upper)
            .map(|(c, up)| if up { c.to_ascii_uppercase() } else { c })
            .collect();
        // `rgb` with the first three letters, `rgba` with all four
        for name in [&name[..3], name.as_str()] {
            let color = parse_css(&format!(".a {{ color: {name}({r}, {g}, {b}); }}"))
                .unwrap()
                .apply(".a", &Style::default())
                .visual
                .color;
            prop_assert_eq!(color, Color::rgb(r, g, b), "{}", name);
        }
    }
}
