//! `A11yTestRunner`: contrast (#1746) and focus order (#1747) assertions

use revue::a11y::A11yTestRunner;
use revue::utils::accessibility::{AccessibleNode, AccessibleState, Role};

/// The panic message of `f`, or a panic of the test if `f` returns
fn panic_message(f: impl FnOnce()) -> String {
    let err =
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)).expect_err("expected a panic");
    err.downcast_ref::<String>()
        .cloned()
        .or_else(|| err.downcast_ref::<&str>().map(|s| s.to_string()))
        .unwrap()
}

// =========================================================================
// assert_contrast_ratio (#1746)
// =========================================================================

fn colored(fg: &str, bg: &str) -> A11yTestRunner {
    let mut runner = A11yTestRunner::new();
    runner.register_widget(
        "text",
        AccessibleNode::with_id("text", Role::Button)
            .property("color-fg", fg)
            .property("color-bg", bg),
    );
    runner
}

#[test]
fn test_contrast_black_on_white_is_21() {
    // 1.05 / 0.05 lands a hair under 21 in f32
    colored("#000000", "#ffffff").assert_contrast_ratio("text", 20.99);
    // Order of foreground and background does not matter
    colored("white", "black").assert_contrast_ratio("text", 20.99);
    let msg = panic_message(|| colored("#000", "#fff").assert_contrast_ratio("text", 21.01));
    assert_eq!(
        msg,
        "Widget 'text' fails contrast ratio: 21.00 < 21.0 (WCAG requirement)"
    );
}

#[test]
fn test_contrast_same_color_is_1() {
    colored("#808080", "#808080").assert_contrast_ratio("text", 1.0);
    let msg = panic_message(|| colored("red", "red").assert_contrast_ratio("text", 1.01));
    assert!(msg.contains("1.00 < 1.0"), "{msg}");
}

#[test]
fn test_contrast_uses_wcag_luminance_at_the_aa_limit() {
    // #767676 on white is the darkest gray that meets AA (4.54:1); #777777
    // is 4.48:1. The old (a + 5) / (b + 5) over one byte never saw these.
    colored("#767676", "#ffffff").assert_contrast_ratio("text", 4.5);
    colored("rgb(118, 118, 118)", "white").assert_contrast_ratio("text", 4.5);
    let msg = panic_message(|| colored("#777777", "#ffffff").assert_contrast_ratio("text", 4.5));
    assert_eq!(
        msg,
        "Widget 'text' fails contrast ratio: 4.48 < 4.5 (WCAG requirement)"
    );
}

#[test]
fn test_contrast_weights_green_over_blue() {
    // Pure blue on black is 2.44:1, pure green on black 15.30:1: the channels
    // are weighted, not averaged
    let msg = panic_message(|| colored("#0000ff", "#000000").assert_contrast_ratio("text", 3.0));
    assert!(msg.contains("2.44 < 3.0"), "{msg}");
    colored("#00ff00", "#000000").assert_contrast_ratio("text", 15.0);
}

#[test]
fn test_contrast_fails_for_an_unregistered_widget() {
    let msg = panic_message(|| A11yTestRunner::new().assert_contrast_ratio("ghost", 4.5));
    assert_eq!(msg, "Widget 'ghost' not found");
}

#[test]
fn test_contrast_fails_without_colors() {
    let mut runner = A11yTestRunner::new();
    runner
        .register_widget("none", AccessibleNode::with_id("none", Role::Button))
        .register_widget(
            "fg-only",
            AccessibleNode::with_id("fg-only", Role::Button).property("color-fg", "#000"),
        )
        .register_widget(
            "bg-only",
            AccessibleNode::with_id("bg-only", Role::Button).property("color-bg", "#fff"),
        );

    assert_eq!(
        panic_message(|| runner.assert_contrast_ratio("none", 1.0)),
        "Widget 'none' is missing the color-fg property"
    );
    assert_eq!(
        panic_message(|| runner.assert_contrast_ratio("fg-only", 1.0)),
        "Widget 'fg-only' is missing the color-bg property"
    );
    assert_eq!(
        panic_message(|| runner.assert_contrast_ratio("bg-only", 1.0)),
        "Widget 'bg-only' is missing the color-fg property"
    );
}

#[test]
fn test_contrast_fails_for_a_value_that_is_not_a_color() {
    // A bare number (the old single-byte form) is not a color
    let msg = panic_message(|| colored("200", "#fff").assert_contrast_ratio("text", 1.0));
    assert_eq!(
        msg,
        "Widget 'text' has color-fg = \"200\", which is not a color"
    );
    let msg = panic_message(|| colored("#000", "").assert_contrast_ratio("text", 1.0));
    assert_eq!(
        msg,
        "Widget 'text' has color-bg = \"\", which is not a color"
    );
}

// =========================================================================
// assert_focus_order (#1747)
// =========================================================================

const NAMES: [&str; 8] = [
    "submit", "cancel", "help", "name", "email", "phone", "city", "zip",
];

fn button(id: &str) -> AccessibleNode {
    AccessibleNode::with_id(id, Role::Button)
}

#[test]
fn test_focus_order_without_positions_is_registration_order() {
    // No pos_in_set and no digit: every key ties at 0. 8! orders were
    // possible when the tie kept HashMap order.
    let mut runner = A11yTestRunner::new();
    for id in NAMES {
        runner.register_widget(id, button(id));
    }
    runner.assert_focus_order(&NAMES);

    let mut reversed = A11yTestRunner::new();
    for id in NAMES.iter().rev() {
        reversed.register_widget(*id, button(id));
    }
    let expected: Vec<&str> = NAMES.iter().rev().copied().collect();
    reversed.assert_focus_order(&expected);
}

#[test]
fn test_focus_order_reregistering_keeps_the_first_place() {
    let mut runner = A11yTestRunner::new();
    for id in NAMES {
        runner.register_widget(id, button(id));
    }
    runner.register_widget("submit", button("submit").label("Send"));
    runner.assert_focus_order(&NAMES);
    assert_eq!(runner.accessible_name("submit"), "Send");
}

#[test]
fn test_focus_order_position_comes_before_registration() {
    let mut runner = A11yTestRunner::new();
    for (id, pos) in [("c", 3), ("a", 1), ("b", 2)] {
        runner.register_widget(
            id,
            button(id).state(AccessibleState::new().position(pos, 3)),
        );
    }
    runner.assert_focus_order(&["a", "b", "c"]);
}

#[test]
fn test_focus_order_equal_positions_keep_registration_order() {
    let mut runner = A11yTestRunner::new();
    for id in NAMES {
        runner.register_widget(id, button(id).state(AccessibleState::new().position(1, 1)));
    }
    // A later widget with a lower position still goes first
    runner.register_widget(
        "first",
        button("first").state(AccessibleState::new().position(0, 1)),
    );
    let mut expected = vec!["first"];
    expected.extend(NAMES);
    runner.assert_focus_order(&expected);
}

#[test]
fn test_focus_order_skips_widgets_that_cannot_take_focus() {
    let mut runner = A11yTestRunner::new();
    runner
        .register_widget("ok", button("ok"))
        .register_widget(
            "off",
            button("off").state(AccessibleState::new().disabled(true)),
        )
        .register_widget("title", AccessibleNode::with_id("title", Role::Header))
        .register_widget("cancel", button("cancel"));
    runner.assert_focus_order(&["ok", "cancel"]);
}

#[test]
fn test_focus_order_empty_runner() {
    A11yTestRunner::new().assert_focus_order(&[]);
    let msg = panic_message(|| A11yTestRunner::new().assert_focus_order(&["x"]));
    assert_eq!(msg, "Focus order mismatch:\nExpected: [\"x\"]\nActual: []");
}
