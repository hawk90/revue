//! The one selector matcher.
//!
//! There used to be two - one behind [`DomTree::query`](crate::dom::DomTree)
//! and one inside the cascade - and they disagreed in both directions. The
//! query matcher backtracked but ignored attribute selectors; the cascade
//! matcher checked attributes but committed to the first candidate it found, so
//! `.outer > .mid .leaf` failed whenever the *nearest* `.mid` was not the one
//! that satisfied the `>`. Only the cascade paints, so its answer is the one
//! users saw, and `query()` reported a different set.
//!
//! Matching is right-to-left and recursive, because the "any" combinators
//! (descendant and general sibling) need to try every candidate rather than the
//! first: a candidate that matches its own part can still fail further left.

use crate::dom::selector::{AttributeOp, AttributeSelector, Combinator, Selector, SelectorPart};
use crate::dom::{DomId, DomNode};

/// Does `selector` match `node`?
///
/// `get_node` resolves a [`DomId`] to its node, which is what lets the tree and
/// the cascade share this - they reach their nodes differently.
/// `node` is deliberately *not* tied to `'a`: candidates fetched through
/// `get_node` outlive the call and coerce down when the recursion passes them
/// on, so a caller can match a node it borrowed for less time than the tree.
pub(crate) fn matches<'a, F>(node: &DomNode, selector: &Selector, get_node: &F) -> bool
where
    F: Fn(DomId) -> Option<&'a DomNode>,
{
    if selector.parts.is_empty() {
        return false;
    }
    matches_from(node, selector, selector.parts.len() - 1, get_node)
}

/// Match `selector`'s parts from `part_idx` leftwards, with `node` as the
/// candidate for `part_idx`.
fn matches_from<'a, F>(node: &DomNode, selector: &Selector, part_idx: usize, get_node: &F) -> bool
where
    F: Fn(DomId) -> Option<&'a DomNode>,
{
    let (part, _) = &selector.parts[part_idx];

    if !matches_part(part, node) {
        return false;
    }

    // Leftmost part matched, so the whole selector did.
    if part_idx == 0 {
        return true;
    }

    // The combinator joining this part to the one on its left is stored on that
    // left part.
    match selector.parts[part_idx - 1].1 {
        Some(Combinator::Descendant) => {
            // Any ancestor. Trying only the nearest match is not enough: it can
            // satisfy its own part and still fail further left.
            let mut current = node.parent;
            while let Some(parent_id) = current {
                let Some(parent) = get_node(parent_id) else {
                    break;
                };
                if matches_from(parent, selector, part_idx - 1, get_node) {
                    return true;
                }
                current = parent.parent;
            }
            false
        }
        Some(Combinator::Child) => node
            .parent
            .and_then(get_node)
            .is_some_and(|parent| matches_from(parent, selector, part_idx - 1, get_node)),
        Some(Combinator::AdjacentSibling) => previous_sibling(node, get_node)
            .is_some_and(|prev| matches_from(prev, selector, part_idx - 1, get_node)),
        Some(Combinator::GeneralSibling) => {
            // Any earlier sibling, same reasoning as descendant.
            let mut current = previous_sibling(node, get_node);
            while let Some(sibling) = current {
                if matches_from(sibling, selector, part_idx - 1, get_node) {
                    return true;
                }
                current = previous_sibling(sibling, get_node);
            }
            false
        }
        // Only the rightmost part has no combinator, and `part_idx == 0` above
        // already returned for the leftmost.
        None => true,
    }
}

/// Does one compound part match this node, ignoring combinators?
pub(crate) fn matches_part(part: &SelectorPart, node: &DomNode) -> bool {
    // `*` on its own matches everything; `*.foo` still has to check `.foo`.
    if part.universal
        && part.id.is_none()
        && part.classes.is_empty()
        && part.pseudo_classes.is_empty()
        && part.element.is_none()
        && part.attributes.is_empty()
    {
        return true;
    }

    if let Some(ref elem) = part.element {
        if node.widget_type() != elem {
            return false;
        }
    }

    if let Some(ref id) = part.id {
        if node.element_id() != Some(id.as_str()) {
            return false;
        }
    }

    for class in &part.classes {
        if !node.has_class(class) {
            return false;
        }
    }

    for pseudo in &part.pseudo_classes {
        if !node.matches_pseudo(pseudo) {
            return false;
        }
    }

    for attr in &part.attributes {
        if !matches_attribute(attr, node) {
            return false;
        }
    }

    true
}

/// The sibling immediately before `node`, if any.
fn previous_sibling<'a, F>(node: &DomNode, get_node: &F) -> Option<&'a DomNode>
where
    F: Fn(DomId) -> Option<&'a DomNode>,
{
    let parent = get_node(node.parent?)?;
    let idx = parent.children.iter().position(|&id| id == node.id)?;
    get_node(*parent.children.get(idx.checked_sub(1)?)?)
}

/// Does an attribute selector match this node?
///
/// The DOM has no attribute bag, so these map onto what a node actually has:
///
/// - `id` and `type` are strings and take every operator as CSS defines it.
///   A node without an id has no `id` attribute, so no `[id…]` selector
///   matches it.
/// - `class` is the node's class set. The set has no order, so `=` compares
///   sets (`[class="a b"]` matches a node whose classes are exactly `a` and
///   `b`) and the other operators test each class on its own
///   (`[class^=btn]` matches a node with a class starting with `btn`).
/// - `disabled`, `checked`, `selected`, `focused`/`focus` and
///   `hovered`/`hover` are boolean states: `[disabled]` and `[disabled=true]`
///   (also `1` or an empty value) match when the state is on, and `=` with
///   any other value (`[disabled=false]`) when it is off. Other operators
///   match nothing.
///
/// As in CSS, `^=`, `$=` and `*=` with an empty value match nothing, and so
/// does `~=` with an empty value or one containing whitespace.
fn matches_attribute(attr: &AttributeSelector, node: &DomNode) -> bool {
    let op = &attr.op;
    let value = attr.value.as_deref();
    let ci = attr.case_insensitive;
    match attr.name.as_str() {
        "class" => matches_class(op, value, ci, node),
        "id" => node
            .element_id()
            .is_some_and(|id| matches_string(op, id, value, ci)),
        "type" => {
            let widget_type = node.widget_type();
            !widget_type.is_empty() && matches_string(op, widget_type, value, ci)
        }
        "disabled" => matches_state(op, node.state.disabled, value, ci),
        "checked" => matches_state(op, node.state.checked, value, ci),
        "selected" => matches_state(op, node.state.selected, value, ci),
        "focused" | "focus" => matches_state(op, node.state.focused, value, ci),
        "hovered" | "hover" => matches_state(op, node.state.hovered, value, ci),
        _ => false,
    }
}

/// `[class…]`: `=` compares the class set, the rest test each class.
fn matches_class(op: &AttributeOp, value: Option<&str>, ci: bool, node: &DomNode) -> bool {
    let classes = &node.meta.classes;
    if classes.is_empty() {
        // No class, no class attribute
        return false;
    }
    match (op, value) {
        (AttributeOp::Exists, _) => true,
        (AttributeOp::Equals, Some(value)) => {
            let wanted: Vec<&str> = value.split_whitespace().collect();
            // Every wanted class is on the node, and every class on the node
            // is wanted: equal sets, whatever order either is written in
            wanted
                .iter()
                .all(|w| classes.iter().any(|c| same(c, w, ci)))
                && classes
                    .iter()
                    .all(|c| wanted.iter().any(|w| same(c, w, ci)))
        }
        (_, Some(_)) => classes.iter().any(|c| matches_string(op, c, value, ci)),
        (_, None) => false,
    }
}

/// A string attribute that is present, under any operator
fn matches_string(op: &AttributeOp, actual: &str, value: Option<&str>, ci: bool) -> bool {
    let Some(value) = value else {
        return *op == AttributeOp::Exists;
    };
    let fold = |s: &str| if ci { s.to_lowercase() } else { s.to_string() };
    let (actual, value) = (fold(actual), fold(value));
    match op {
        AttributeOp::Exists => true,
        AttributeOp::Equals => actual == value,
        AttributeOp::ContainsWord => {
            !value.is_empty()
                && !value.contains(char::is_whitespace)
                && actual.split_whitespace().any(|word| word == value)
        }
        AttributeOp::StartsWithWord => {
            actual == value
                || actual
                    .strip_prefix(value.as_str())
                    .is_some_and(|rest| rest.starts_with('-'))
        }
        AttributeOp::StartsWith => !value.is_empty() && actual.starts_with(&value),
        AttributeOp::EndsWith => !value.is_empty() && actual.ends_with(&value),
        AttributeOp::Contains => !value.is_empty() && actual.contains(&value),
    }
}

/// A boolean state: present when on. `=` with true, 1 or an empty value asks
/// for it on, and any other value for it off.
fn matches_state(op: &AttributeOp, on: bool, value: Option<&str>, ci: bool) -> bool {
    match (op, value) {
        (AttributeOp::Exists, _) => on,
        (AttributeOp::Equals, Some(value)) => {
            let wants_on = same(value, "true", ci) || value == "1" || value.is_empty();
            on == wants_on
        }
        _ => false,
    }
}

/// Equal, ignoring case when the selector has the `i` flag
fn same(a: &str, b: &str, ci: bool) -> bool {
    if ci {
        a.to_lowercase() == b.to_lowercase()
    } else {
        a == b
    }
}
