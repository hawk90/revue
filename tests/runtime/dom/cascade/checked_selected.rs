//! `:checked` and `:selected` follow the widget's own state (#1757).
//!
//! Both are declared by the widget, like `disabled`: a `Checkbox` or `Switch`
//! reports `checked`, a `Tag` reports `selected`, and the DOM copies it onto
//! the node when the node is built and whenever it changes after that.

use revue::prelude::*;
use revue::style::Color;
use revue::testing::PipelineHarness;
use revue::widget::Switch;

const RED: Color = Color::rgb(255, 0, 0);

/// Column of the first cell on row 0 that shows `ch`.
fn column_of(h: &PipelineHarness, ch: char) -> u16 {
    (0..h.buffer().width())
        .find(|&x| h.buffer().get(x, 0).is_some_and(|c| c.symbol == ch))
        .unwrap_or_else(|| panic!("{ch:?} is not on row 0: {:?}", h.screen_text()))
}

fn fg_at(h: &PipelineHarness, ch: char) -> Option<Color> {
    let x = column_of(h, ch);
    h.buffer().get(x, 0).and_then(|c| c.fg)
}

struct CheckForm {
    checked: bool,
}

impl View for CheckForm {
    fn render(&self, ctx: &mut RenderContext) {
        vstack()
            .child(
                Checkbox::new("Agree")
                    .checked(self.checked)
                    .element_id("agree"),
            )
            .render(ctx);
    }
}

struct SwitchForm {
    on: bool,
}

impl View for SwitchForm {
    fn render(&self, ctx: &mut RenderContext) {
        vstack()
            .child(Switch::new().label("Wifi").on(self.on).element_id("wifi"))
            .render(ctx);
    }
}

struct TagRow {
    selected: bool,
}

impl View for TagRow {
    fn render(&self, ctx: &mut RenderContext) {
        let tag = Tag::new("rust").element_id("lang");
        let tag = if self.selected { tag.selected() } else { tag };
        vstack().child(tag).render(ctx);
    }
}

/// Starts checked, so the first frame tests the node being built and the
/// later frames test it being updated.
#[test]
fn a_checked_rule_follows_the_checkbox() {
    let mut h = PipelineHarness::with_css("#agree:checked { color: #ff0000; }", 20, 3)
        .dom_from_render(true);

    h.draw(&CheckForm { checked: true });
    assert!(h.node_state("agree").unwrap().checked);
    assert_eq!(fg_at(&h, 'A'), Some(RED));

    h.draw(&CheckForm { checked: false });
    assert!(!h.node_state("agree").unwrap().checked);
    assert_ne!(
        fg_at(&h, 'A'),
        Some(RED),
        "the checked styling outlived the checked state"
    );

    h.draw(&CheckForm { checked: true });
    assert_eq!(fg_at(&h, 'A'), Some(RED));
}

#[test]
fn the_checked_attribute_selector_matches_too() {
    let mut h = PipelineHarness::with_css("Checkbox[checked] { color: #ff0000; }", 20, 3)
        .dom_from_render(true);

    h.draw(&CheckForm { checked: false });
    assert_ne!(fg_at(&h, 'A'), Some(RED));

    h.draw(&CheckForm { checked: true });
    assert_eq!(fg_at(&h, 'A'), Some(RED));
}

#[test]
fn a_checked_rule_follows_the_switch() {
    let mut h = PipelineHarness::with_css("Switch:checked { color: #ff0000; }", 20, 3)
        .dom_from_render(true);

    h.draw(&SwitchForm { on: false });
    assert!(!h.node_state("wifi").unwrap().checked);
    assert_ne!(fg_at(&h, 'W'), Some(RED));

    h.draw(&SwitchForm { on: true });
    assert!(h.node_state("wifi").unwrap().checked);
    assert_eq!(fg_at(&h, 'W'), Some(RED));
}

/// Starts selected, so the first frame tests the node being built.
#[test]
fn a_selected_rule_follows_the_tag() {
    let mut h =
        PipelineHarness::with_css("Tag:selected { color: #ff0000; }", 20, 3).dom_from_render(true);

    h.draw(&TagRow { selected: true });
    assert!(h.node_state("lang").unwrap().selected);
    assert_eq!(fg_at(&h, 'r'), Some(RED));

    h.draw(&TagRow { selected: false });
    assert!(!h.node_state("lang").unwrap().selected);
    assert_ne!(
        fg_at(&h, 'r'),
        Some(RED),
        "the selected styling outlived the selected state"
    );

    h.draw(&TagRow { selected: true });
    assert_eq!(fg_at(&h, 'r'), Some(RED));
}

/// The two flags are separate: a checked checkbox is not `:selected`.
#[test]
fn checked_does_not_make_a_node_selected() {
    let mut h = PipelineHarness::with_css("#agree:selected { color: #ff0000; }", 20, 3)
        .dom_from_render(true);

    h.draw(&CheckForm { checked: true });
    assert!(!h.node_state("agree").unwrap().selected);
    assert_ne!(fg_at(&h, 'A'), Some(RED));
}
