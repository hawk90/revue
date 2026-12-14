//! DOM query support
//!
//! Enables jQuery/CSS-like queries on the DOM tree:
//!
//! ```rust
//! use revue::dom::{DomTree, Query, WidgetMeta};
//!
//! # let mut dom = DomTree::new();
//! # let root = dom.create_root(WidgetMeta::new("Form"));
//! # dom.add_child(root, WidgetMeta::new("Button").id("submit").class("card"));
//! # dom.add_child(root, WidgetMeta::new("Input").class("email"));
//! // Single element
//! let btn = dom.query_one("#submit");
//! let input = dom.query_one("Input.email");
//! assert!(btn.is_some() && input.is_some());
//!
//! // Multiple elements
//! let buttons = dom.query_all("Button");
//! let cards = dom.query_all(".card");
//! assert_eq!((buttons.len(), cards.len()), (1, 1));
//! ```

use super::selector::{parse_selectors, Selector};
use super::{DomId, DomNode};
use std::collections::{HashMap, HashSet};
use std::sync::{Arc, RwLock};

/// How many selector strings [`DomTree`] keeps parsed.
///
/// The tree lives as long as the app, and a selector built from data (`#row-7`)
/// is a new string each time. When it is full the cache starts over: an LRU
/// would need the write lock on every hit, and one more parse is cheap.
const SELECTOR_CACHE_LIMIT: usize = 1024;

/// Query result - found nodes
pub struct QueryResult<'a> {
    nodes: Vec<&'a DomNode>,
}

impl<'a> QueryResult<'a> {
    /// Create empty result
    pub fn empty() -> Self {
        Self { nodes: Vec::new() }
    }

    /// Create from nodes
    pub fn from_nodes(nodes: Vec<&'a DomNode>) -> Self {
        Self { nodes }
    }

    /// Get first result
    pub fn first(&self) -> Option<&'a DomNode> {
        self.nodes.first().copied()
    }

    /// Get all results
    pub fn all(&self) -> &[&'a DomNode] {
        &self.nodes
    }

    /// Get result count
    pub fn len(&self) -> usize {
        self.nodes.len()
    }

    /// Check if empty
    pub fn is_empty(&self) -> bool {
        self.nodes.is_empty()
    }

    /// Iterate over results
    pub fn iter(&self) -> impl Iterator<Item = &'a DomNode> + '_ {
        self.nodes.iter().copied()
    }
}

impl<'a> IntoIterator for QueryResult<'a> {
    type Item = &'a DomNode;
    type IntoIter = std::vec::IntoIter<&'a DomNode>;

    fn into_iter(self) -> Self::IntoIter {
        self.nodes.into_iter()
    }
}

/// DOM query interface
pub trait Query {
    /// Query for the first matching element, in document order
    fn query_one(&self, selector: &str) -> Option<&DomNode>;

    /// Query for all matching elements, in document order
    fn query_all(&self, selector: &str) -> QueryResult<'_>;

    /// Get element by ID. When several elements share the id, the first in
    /// document order, the one `#id` finds.
    fn get_by_id(&self, id: &str) -> Option<&DomNode>;

    /// Get elements by class, in document order
    fn get_by_class(&self, class: &str) -> QueryResult<'_>;

    /// Get elements by type, in document order
    fn get_by_type(&self, widget_type: &str) -> QueryResult<'_>;
}

/// DOM Tree - manages the widget hierarchy
#[derive(Debug, Default)]
pub struct DomTree {
    /// All nodes by ID
    nodes: HashMap<DomId, DomNode>,
    /// Root node ID
    root: Option<DomId>,
    /// Element id to the nodes that carry it (for `get_by_id`). Ids should be
    /// unique, but a tree can hold the same one twice, and each node keeps
    /// its entry until it lets go of the id.
    id_map: HashMap<Arc<str>, Vec<DomId>>,
    /// Type index: maps widget type to list of node IDs (for type queries)
    type_index: HashMap<Arc<str>, Vec<DomId>>,
    /// Class index: maps class name to list of node IDs (for .class queries)
    class_index: HashMap<Arc<str>, Vec<DomId>>,
    /// Selector cache: maps selector string to parsed Selector (for repeated queries)
    /// Uses RwLock for interior mutability since Query trait takes &self
    selector_cache: RwLock<HashMap<String, Vec<Selector>>>,
}

impl DomTree {
    /// Create a new empty DOM tree
    pub fn new() -> Self {
        Self::default()
    }

    /// Create a root node
    pub fn create_root(&mut self, meta: super::node::WidgetMeta) -> DomId {
        let id = self.insert_node(meta, None);
        self.root = Some(id);
        id
    }

    /// Add a child node
    pub fn add_child(&mut self, parent_id: DomId, meta: super::node::WidgetMeta) -> DomId {
        let id = self.insert_node(meta, Some(parent_id));

        // Append it, and renumber the siblings: the one that was last no
        // longer matches `:last-child`, so it is marked dirty
        let siblings = self.nodes.get_mut(&parent_id).map(|parent| {
            parent.children.push(id);
            parent.children.clone()
        });
        if let Some(siblings) = siblings {
            self.renumber(&siblings, |_| {});
        }

        // A brand new node has no computed style, so the walk has to reach
        // it; its siblings share its ancestors, so this reaches them too
        self.mark_subtree_dirty(id);

        id
    }

    /// Make a node, dirty so it gets rendered, and enter it in the id, type
    /// and class indexes
    fn insert_node(&mut self, meta: super::node::WidgetMeta, parent: Option<DomId>) -> DomId {
        let id = DomId::new(super::generate_node_id());
        let mut node = DomNode::new(id, meta);
        node.parent = parent;
        node.state.dirty = true;

        if let Some(ref element_id) = node.meta.id {
            self.index_element_id(element_id, id);
        }
        index_add(&mut self.type_index, node.widget_type(), id);
        for class in &node.meta.classes {
            index_add(&mut self.class_index, class, id);
        }

        self.nodes.insert(id, node);
        id
    }

    /// Apply a new element id and class set to an existing node, keeping the
    /// id and class indices consistent.
    ///
    /// Reconciliation reuses nodes across frames, so a node's classes and even
    /// its element id can change while its [`DomId`] stays the same. Writing
    /// `node.meta` directly leaves `id_map` and `class_index` pointing at the
    /// old values, and every `query(".foo")` after that is wrong.
    ///
    /// Returns `true` if anything changed.
    pub(crate) fn apply_meta(&mut self, id: DomId, new_meta: &super::node::WidgetMeta) -> bool {
        let Some(node) = self.nodes.get(&id) else {
            return false;
        };
        if node.meta.same_apart_from_type(new_meta) {
            return false;
        }

        // Keep the indexes pointing at the new id and classes
        let old_id = (node.meta.id != new_meta.id).then(|| node.meta.id.clone());
        let old_classes =
            (node.meta.classes != new_meta.classes).then(|| node.meta.classes.clone());
        if let Some(old_id) = old_id {
            if let Some(old) = old_id {
                self.release_element_id(&old, id);
            }
            if let Some(ref new) = new_meta.id {
                self.index_element_id(new, id);
            }
        }
        if let Some(old_classes) = old_classes {
            for class in &old_classes {
                index_remove(&mut self.class_index, class, id);
            }
            for class in &new_meta.classes {
                index_add(&mut self.class_index, class, id);
            }
        }

        if let Some(node) = self.nodes.get_mut(&id) {
            // `:disabled`, `:checked` and `:selected` match `NodeState`, so a
            // change there has to reach it and restyle the node
            if node.meta.disabled != new_meta.disabled {
                node.state.disabled = new_meta.disabled;
                node.state.dirty = true;
            }
            if node.meta.checked != new_meta.checked {
                node.state.checked = new_meta.checked;
                node.state.dirty = true;
            }
            if node.meta.selected != new_meta.selected {
                node.state.selected = new_meta.selected;
                node.state.dirty = true;
            }
            node.meta.id = new_meta.id.clone();
            node.meta.classes = new_meta.classes.clone();
            node.meta.key = new_meta.key.clone();
            node.meta.focusable = new_meta.focusable;
            node.meta.disabled = new_meta.disabled;
            node.meta.checked = new_meta.checked;
            node.meta.selected = new_meta.selected;
            node.meta.focus_scope = new_meta.focus_scope;
        }

        true
    }

    /// Replace a parent's child list and refresh every child's structural
    /// state (`first_child`, `last_child`, `only_child`, `child_index`,
    /// `sibling_count`).
    ///
    /// Reconciliation reorders and removes children, and `:first-child` /
    /// `:nth-child` selectors read that state. Assigning `parent.children`
    /// without this leaves the CSS matching one frame behind - or permanently
    /// wrong, since nothing else recomputes it.
    pub(crate) fn set_children(&mut self, parent_id: DomId, children: Vec<DomId>) {
        if !self.nodes.contains_key(&parent_id) {
            return;
        }

        let mut moved = Vec::new();
        self.renumber(&children, |child_id| moved.push(child_id));
        for child_id in moved {
            self.mark_subtree_dirty(child_id);
        }

        if let Some(parent) = self.nodes.get_mut(&parent_id) {
            parent.children = children;
        }
    }

    /// Give each of `children` its place among them, and mark the ones that
    /// moved dirty, handing each to `moved`
    fn renumber(&mut self, children: &[DomId], mut moved: impl FnMut(DomId)) {
        let total = children.len();
        for (idx, &child_id) in children.iter().enumerate() {
            if let Some(child) = self.nodes.get_mut(&child_id) {
                // `first_child`, `last_child` and `only_child` are all derived
                // from these two, so they are the whole comparison.
                if (child.state.child_index, child.state.sibling_count) != (idx, total) {
                    child.state.update_position(idx, total);
                    // The node moved, so it may now match a different
                    // structural pseudo-class and its computed style is stale.
                    child.state.dirty = true;
                    moved(child_id);
                }
            }
        }
    }

    /// Remove a node and its children
    pub fn remove(&mut self, id: DomId) {
        // Collect info we need before modifying (convert to Arc<str> for lookup)
        let (parent_id, element_id, widget_type, classes, children) =
            if let Some(node) = self.nodes.get(&id) {
                (
                    node.parent,
                    node.meta.id.clone(),
                    node.widget_type().to_string(),
                    node.meta.classes.clone(),
                    node.children.clone(),
                )
            } else {
                return;
            };

        // Remove from parent, and renumber the siblings left behind so their
        // `:first-child` / `:last-child` / `:nth-child` state stays right
        if let Some(parent_id) = parent_id {
            let remaining = self.nodes.get(&parent_id).map(|parent| {
                parent
                    .children
                    .iter()
                    .copied()
                    .filter(|&child| child != id)
                    .collect::<Vec<_>>()
            });
            if let Some(remaining) = remaining {
                self.set_children(parent_id, remaining);
            }
        }

        if let Some(element_id) = element_id {
            self.release_element_id(&element_id, id);
        }
        index_remove(&mut self.type_index, &widget_type, id);
        for class in &classes {
            index_remove(&mut self.class_index, class, id);
        }

        // Remove children recursively. Detach them first so each removal does
        // not renumber the siblings of a node that is going away anyway.
        if let Some(node) = self.nodes.get_mut(&id) {
            node.children.clear();
        }
        for child_id in children {
            self.remove(child_id);
        }

        self.nodes.remove(&id);

        if self.root == Some(id) {
            self.root = None;
        }
    }

    /// Get a node by DomId
    pub fn get(&self, id: DomId) -> Option<&DomNode> {
        self.nodes.get(&id)
    }

    /// Get a mutable node by DomId
    pub fn get_mut(&mut self, id: DomId) -> Option<&mut DomNode> {
        self.nodes.get_mut(&id)
    }

    /// Get root node
    pub fn root(&self) -> Option<&DomNode> {
        self.root.and_then(|id| self.nodes.get(&id))
    }

    /// Get root node ID
    pub fn root_id(&self) -> Option<DomId> {
        self.root
    }

    /// Get all nodes
    pub fn nodes(&self) -> impl Iterator<Item = &DomNode> {
        self.nodes.values()
    }

    /// Get node count
    pub fn len(&self) -> usize {
        self.nodes.len()
    }

    /// Collect all dirty node IDs
    pub fn get_dirty_nodes(&self) -> Vec<DomId> {
        self.nodes
            .values()
            .filter(|node| node.state.dirty)
            .map(|node| node.id)
            .collect()
    }

    /// Clear dirty flags for all nodes after rendering
    pub fn clear_dirty_flags(&mut self) {
        for node in self.nodes.values_mut() {
            node.state.dirty = false;
        }
    }

    /// Check if empty
    pub fn is_empty(&self) -> bool {
        self.nodes.is_empty()
    }

    /// Update node state
    pub fn set_state(&mut self, id: DomId, state: super::node::NodeState) {
        if let Some(node) = self.nodes.get_mut(&id) {
            node.state = state;
        }
    }

    /// Set focused node
    pub fn set_focused(&mut self, id: Option<DomId>) {
        // Clear previous focus
        for node in self.nodes.values_mut() {
            node.state.focused = false;
        }

        // Set new focus
        if let Some(focus_id) = id {
            if let Some(node) = self.nodes.get_mut(&focus_id) {
                node.state.focused = true;
            }
        }
    }

    /// Set the hovered node and its ancestors.
    ///
    /// `:hover` matches the element under the pointer *and every element that
    /// contains it* - that is what makes `.button:hover` work when the pointer
    /// is really over the button's inner label. Marking only the deepest node
    /// would leave every container rule dead.
    ///
    /// `:focus` is not like this: exactly one element has focus, and the
    /// ancestor form is a separate selector (`:focus-within`). See
    /// [`set_focused`](Self::set_focused).
    pub fn set_hovered(&mut self, id: Option<DomId>) {
        // Clear previous hover
        for node in self.nodes.values_mut() {
            node.state.hovered = false;
        }

        let mut current = id;
        while let Some(node_id) = current {
            let Some(node) = self.nodes.get_mut(&node_id) else {
                break;
            };
            node.state.hovered = true;
            current = node.parent;
        }
    }

    /// The nearest node at or above `id` that can take focus right now.
    ///
    /// A click lands on the deepest node under the pointer, which for a button
    /// is its inner label - a node that holds no focus and reacts to no key.
    /// Focus belongs to the nearest enclosing thing that does, exactly as a
    /// click on a `<button>`'s text focuses the button.
    ///
    /// `disabled` nodes are skipped rather than blocking: a disabled control
    /// does not swallow focus, it just is not the one that gets it.
    pub fn focus_target(&self, id: DomId) -> Option<DomId> {
        let mut current = Some(id);
        while let Some(node_id) = current {
            let node = self.nodes.get(&node_id)?;
            if node.meta.focusable && !node.state.disabled {
                return Some(node_id);
            }
            current = node.parent;
        }
        None
    }

    /// Record that `id` carries `element_id`
    fn index_element_id(&mut self, element_id: &str, id: DomId) {
        let ids = self.id_map.entry(Arc::from(element_id)).or_default();
        if !ids.contains(&id) {
            ids.push(id);
        }
    }

    /// Forget that `id` carries `element_id`; any other node with the same id
    /// keeps it.
    ///
    /// Keyed siblings can swap ids in one reconciliation: by the time the second
    /// one lets go of its old id, the first one holds it too.
    fn release_element_id(&mut self, element_id: &str, id: DomId) {
        if let Some(ids) = self.id_map.get_mut(element_id) {
            ids.retain(|&x| x != id);
            if ids.is_empty() {
                self.id_map.remove(element_id);
            }
        }
    }

    /// Every node that can take focus, in document order.
    ///
    /// Document order is what Tab follows - the order the reader meets things,
    /// not the order they were registered - so this is a pre-order walk, the
    /// same walk the paint pass makes. A widget that moves in the view moves in
    /// the tab ring with it, for free.
    ///
    /// `disabled` nodes are left out, matching
    /// [`focus_target`](Self::focus_target) and every browser: a disabled
    /// control is not in the ring at all, rather than being a stop that does
    /// nothing.
    pub fn focusable_in_order(&self) -> Vec<DomId> {
        let mut out = Vec::new();
        if let Some(root) = self.root_id() {
            self.collect_focusable(root, &HashSet::new(), &mut out);
        }
        out
    }

    /// The nodes at and below `id` that can take focus, in document order,
    /// leaving out the subtrees rooted at `hidden`.
    pub(crate) fn collect_focusable(
        &self,
        id: DomId,
        hidden: &HashSet<DomId>,
        out: &mut Vec<DomId>,
    ) {
        let Some(node) = self.nodes.get(&id) else {
            return;
        };
        if hidden.contains(&id) {
            return;
        }
        if node.meta.focusable && !node.state.disabled {
            out.push(id);
        }
        for &child in &node.children {
            self.collect_focusable(child, hidden, out);
        }
    }

    /// The focus scope that holds focus now, if one is open.
    ///
    /// The last one in document order wins. That is both the innermost of
    /// nested scopes and the top one of sibling scopes, since later nodes paint
    /// over earlier ones. A scope inside a `hidden` subtree is not open: nobody
    /// could see it or leave it.
    pub(crate) fn open_focus_scope(&self, hidden: &HashSet<DomId>) -> Option<DomId> {
        let mut open = None;
        if let Some(root) = self.root_id() {
            self.find_open_scope(root, hidden, &mut open);
        }
        open
    }

    fn find_open_scope(&self, id: DomId, hidden: &HashSet<DomId>, open: &mut Option<DomId>) {
        let Some(node) = self.nodes.get(&id) else {
            return;
        };
        if hidden.contains(&id) {
            return;
        }
        if node.meta.focus_scope {
            *open = Some(id);
        }
        for &child in &node.children {
            self.find_open_scope(child, hidden, open);
        }
    }

    /// Tell every ancestor of `id` that something below it needs recomputing.
    ///
    /// Call this whenever a node's computed style is invalidated. The style walk
    /// descends from the root and turns back at settled nodes, so an invalidated
    /// node that no ancestor points at is simply never visited.
    ///
    /// Stops early if an ancestor is already marked - the rest of the chain to
    /// the root was marked by whoever set it.
    pub fn mark_subtree_dirty(&mut self, id: DomId) {
        let mut current = self.nodes.get(&id).and_then(|node| node.parent);
        while let Some(node_id) = current {
            let Some(node) = self.nodes.get_mut(&node_id) else {
                break;
            };
            if node.state.subtree_dirty {
                break;
            }
            node.state.subtree_dirty = true;
            current = node.parent;
        }
    }

    /// The siblings that come after `id`, in order.
    ///
    /// `+` and `~` only ever look backwards, so a change on a node can affect
    /// the ones after it and never the ones before.
    pub fn following_siblings_of(&self, id: DomId) -> Vec<DomId> {
        let Some(parent_id) = self.nodes.get(&id).and_then(|node| node.parent) else {
            return Vec::new();
        };
        let Some(parent) = self.nodes.get(&parent_id) else {
            return Vec::new();
        };
        match parent.children.iter().position(|&child| child == id) {
            Some(pos) => parent.children[pos + 1..].to_vec(),
            None => Vec::new(),
        }
    }

    /// The node and its ancestors, deepest first.
    pub fn ancestors_of(&self, id: DomId) -> Vec<DomId> {
        let mut chain = Vec::new();
        let mut current = Some(id);
        while let Some(node_id) = current {
            let Some(node) = self.nodes.get(&node_id) else {
                break;
            };
            chain.push(node_id);
            current = node.parent;
        }
        chain
    }

    /// Every node in document order: a pre-order walk from the root, then any
    /// subtrees outside it (detached, or an earlier root) in creation order.
    fn document_order(&self) -> Vec<&DomNode> {
        let mut out = Vec::with_capacity(self.nodes.len());
        let mut visited = std::collections::HashSet::with_capacity(self.nodes.len());

        if let Some(root) = self.root {
            self.walk_preorder(root, &mut visited, &mut out);
        }

        if out.len() < self.nodes.len() {
            let mut rest: Vec<DomId> = self
                .nodes
                .keys()
                .copied()
                .filter(|id| !visited.contains(id))
                .collect();
            rest.sort_by_key(|id| id.0);
            for id in rest {
                if visited.contains(&id) {
                    continue;
                }
                // Start from the topmost ancestor not yet walked
                let mut top = id;
                let mut seen = std::collections::HashSet::new();
                while let Some(parent) = self.nodes.get(&top).and_then(|n| n.parent) {
                    if !self.nodes.contains_key(&parent)
                        || visited.contains(&parent)
                        || !seen.insert(parent)
                    {
                        break;
                    }
                    top = parent;
                }
                self.walk_preorder(top, &mut visited, &mut out);
            }
        }
        out
    }

    fn walk_preorder<'a>(
        &'a self,
        start: DomId,
        visited: &mut std::collections::HashSet<DomId>,
        out: &mut Vec<&'a DomNode>,
    ) {
        let mut stack = vec![start];
        while let Some(id) = stack.pop() {
            let Some(node) = self.nodes.get(&id) else {
                continue;
            };
            if !visited.insert(id) {
                continue;
            }
            out.push(node);
            stack.extend(node.children.iter().rev().copied());
        }
    }

    /// Internal matcher for selectors with full combinator support.
    ///
    /// Delegates to the shared matcher - see
    /// [`selector::matching`](crate::dom::selector::matching) for why this and
    /// the cascade must not have one each.
    fn matches_selector(&self, node: &DomNode, selector: &Selector) -> bool {
        crate::dom::selector::matching::matches(node, selector, &|id| self.nodes.get(&id))
    }

    /// Get a parsed selector list from cache, or parse and cache it
    ///
    /// This avoids re-parsing the same selector string multiple times,
    /// which is especially beneficial for repeated queries in loops.
    fn get_or_parse_selectors(&self, selector_str: &str) -> Option<Vec<Selector>> {
        // Try read lock first to check cache
        {
            let cache = self.selector_cache.read().ok()?;
            if let Some(selectors) = cache.get(selector_str) {
                return Some(selectors.clone());
            }
        }

        // Not in cache, need to parse
        let parsed = parse_selectors(selector_str).ok()?;

        // Upgrade to write lock to insert into cache
        if let Ok(mut cache) = self.selector_cache.write() {
            if cache.len() >= SELECTOR_CACHE_LIMIT {
                cache.clear();
            }
            cache.insert(selector_str.to_string(), parsed.clone());
        }

        Some(parsed)
    }

    /// Whether `node` matches any selector of a list
    fn matches_any(&self, node: &DomNode, selectors: &[Selector]) -> bool {
        selectors.iter().any(|s| self.matches_selector(node, s))
    }

    /// Clear the selector cache
    ///
    /// Not needed to bound it: the cache has a size limit of its own.
    pub fn clear_selector_cache(&self) {
        if let Ok(mut cache) = self.selector_cache.write() {
            cache.clear();
        }
    }
}

impl Query for DomTree {
    fn query_one(&self, selector_str: &str) -> Option<&DomNode> {
        let selectors = self.get_or_parse_selectors(selector_str)?;
        self.document_order()
            .into_iter()
            .find(|node| self.matches_any(node, &selectors))
    }

    fn query_all(&self, selector_str: &str) -> QueryResult<'_> {
        let selectors = match self.get_or_parse_selectors(selector_str) {
            Some(s) => s,
            None => return QueryResult::empty(),
        };

        let nodes: Vec<_> = self
            .document_order()
            .into_iter()
            .filter(|node| self.matches_any(node, &selectors))
            .collect();

        QueryResult::from_nodes(nodes)
    }

    fn get_by_id(&self, id: &str) -> Option<&DomNode> {
        // A repeated id: the first in document order, as `#id` finds it
        self.indexed_in_document_order(self.id_map.get(id))
            .into_iter()
            .next()
    }

    fn get_by_class(&self, class: &str) -> QueryResult<'_> {
        QueryResult::from_nodes(self.indexed_in_document_order(self.class_index.get(class)))
    }

    fn get_by_type(&self, widget_type: &str) -> QueryResult<'_> {
        QueryResult::from_nodes(self.indexed_in_document_order(self.type_index.get(widget_type)))
    }
}

impl DomTree {
    /// The nodes an index entry names, in document order, as `query_all`
    /// returns them (#1915). The index finds them without a walk; only an
    /// entry with more than one node needs the walk to order them.
    fn indexed_in_document_order(&self, ids: Option<&Vec<DomId>>) -> Vec<&DomNode> {
        match ids.map(Vec::as_slice) {
            None | Some([]) => Vec::new(),
            Some([only]) => self.nodes.get(only).into_iter().collect(),
            Some(ids) => {
                let wanted: HashSet<DomId> = ids.iter().copied().collect();
                self.document_order()
                    .into_iter()
                    .filter(|node| wanted.contains(&node.id))
                    .collect()
            }
        }
    }
}

/// Enter `id` under `key` in a type or class index
fn index_add(index: &mut HashMap<Arc<str>, Vec<DomId>>, key: &str, id: DomId) {
    index.entry(Arc::from(key)).or_default().push(id);
}

/// Take `id` out from under `key`, and the key with it once no node is left
fn index_remove(index: &mut HashMap<Arc<str>, Vec<DomId>>, key: &str, id: DomId) {
    if let Some(ids) = index.get_mut(key) {
        ids.retain(|&x| x != id);
        if ids.is_empty() {
            index.remove(key);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::node::WidgetMeta;
    use super::*;

    fn create_test_tree() -> DomTree {
        let mut tree = DomTree::new();

        // Create root
        let root = tree.create_root(WidgetMeta::new("App").id("app"));

        // Add sidebar
        let sidebar = tree.add_child(root, WidgetMeta::new("Container").class("sidebar"));

        // Add buttons to sidebar
        tree.add_child(
            sidebar,
            WidgetMeta::new("Button").class("primary").id("nav-home"),
        );
        tree.add_child(sidebar, WidgetMeta::new("Button").id("nav-settings"));

        // Add content area
        let content = tree.add_child(root, WidgetMeta::new("Container").class("content"));

        // Add cards
        tree.add_child(content, WidgetMeta::new("Container").class("card"));
        tree.add_child(
            content,
            WidgetMeta::new("Container").class("card").class("featured"),
        );

        tree
    }

    #[test]
    fn test_query_by_id() {
        let tree = create_test_tree();

        let node = tree.get_by_id("app");
        assert!(node.is_some());
        assert_eq!(node.unwrap().widget_type(), "App");

        let node = tree.get_by_id("nav-home");
        assert!(node.is_some());
        assert_eq!(node.unwrap().widget_type(), "Button");
    }

    #[test]
    fn test_query_by_type() {
        let tree = create_test_tree();

        let buttons = tree.get_by_type("Button");
        assert_eq!(buttons.len(), 2);
    }

    #[test]
    fn test_query_by_class() {
        let tree = create_test_tree();

        let cards = tree.get_by_class("card");
        assert_eq!(cards.len(), 2);

        let featured = tree.get_by_class("featured");
        assert_eq!(featured.len(), 1);
    }

    #[test]
    fn test_query_one() {
        let tree = create_test_tree();
        let id_of = |selector: &str| tree.query_one(selector).and_then(|n| n.element_id());

        // Two Buttons: the first in document order
        assert_eq!(id_of("Button"), Some("nav-home"));
        assert_eq!(id_of("#nav-settings"), Some("nav-settings"));
        assert_eq!(id_of(".primary"), Some("nav-home"));
        assert_eq!(id_of(".sidebar"), None); // found, but it has no id
        assert_eq!(
            tree.query_one(".sidebar").map(|n| n.widget_type()),
            Some("Container")
        );
        assert!(tree.query_one("#nonexistent").is_none());
    }

    #[test]
    fn test_query_all() {
        let tree = create_test_tree();

        let results = tree.query_all("Button");
        assert_eq!(results.len(), 2);

        let results = tree.query_all(".card");
        assert_eq!(results.len(), 2);

        let results = tree.query_all("Container");
        assert_eq!(results.len(), 4); // sidebar, content, 2 cards
    }

    #[test]
    fn test_query_combined() {
        let tree = create_test_tree();

        let results = tree.query_all("Button.primary");
        assert_eq!(results.len(), 1);

        let results = tree.query_all("Container.card.featured");
        assert_eq!(results.len(), 1);
    }

    #[test]
    fn test_sibling_positions() {
        let tree = create_test_tree();

        // Get sidebar buttons
        let home = tree.get_by_id("nav-home").unwrap();
        let settings = tree.get_by_id("nav-settings").unwrap();

        assert!(home.state.first_child);
        assert!(!home.state.last_child);
        assert!(!settings.state.first_child);
        assert!(settings.state.last_child);
    }

    #[test]
    fn test_query_result_methods() {
        let tree = create_test_tree();

        let results = tree.query_all("Button");
        assert_eq!(results.len(), 2);
        assert!(!results.is_empty());

        fn ids(nodes: Vec<&DomNode>) -> Vec<&str> {
            nodes.iter().filter_map(|n| n.element_id()).collect()
        }
        // first(), all(), iter() and into_iter() agree, in document order
        assert_eq!(
            results.first().and_then(|n| n.element_id()),
            Some("nav-home")
        );
        assert_eq!(ids(results.all().to_vec()), ["nav-home", "nav-settings"]);
        assert_eq!(ids(results.iter().collect()), ["nav-home", "nav-settings"]);
        assert_eq!(
            ids(results.into_iter().collect()),
            ["nav-home", "nav-settings"]
        );

        // Test empty result
        let empty = tree.query_all("NonExistent");
        assert!(empty.is_empty());
        assert_eq!(empty.len(), 0);
        assert!(empty.first().is_none());
    }

    #[test]
    fn test_dom_tree_basic_methods() {
        let mut tree = create_test_tree();

        let root_id = tree.root_id().unwrap();
        assert_eq!(tree.root().map(|n| n.id), Some(root_id));
        assert_eq!(tree.get(root_id).unwrap().widget_type(), "App");

        // get_mut() changes the node get() returns
        tree.get_mut(root_id).unwrap().state.disabled = true;
        assert!(tree.get(root_id).unwrap().state.disabled);

        // 1 root + 1 sidebar + 2 buttons + 1 content + 2 cards
        assert_eq!(tree.len(), 7);
        assert_eq!(tree.nodes().count(), 7);
        assert!(!tree.is_empty());

        let empty = DomTree::new();
        assert_eq!(empty.len(), 0);
        assert!(empty.is_empty());
        assert!(empty.root().is_none());
        assert!(empty.root_id().is_none());
    }

    #[test]
    fn test_dom_tree_state_methods() {
        let mut tree = create_test_tree();
        let root_id = tree.root_id().unwrap();

        // Test set_state()
        let mut new_state = tree.get(root_id).unwrap().state.clone();
        new_state.focused = true;
        tree.set_state(root_id, new_state);
        assert!(tree.get(root_id).unwrap().state.focused);

        // Test set_focused()
        let button_id = tree.get_by_id("nav-home").unwrap().id;
        tree.set_focused(Some(button_id));
        assert!(tree.get(button_id).unwrap().state.focused);
        assert!(!tree.get(root_id).unwrap().state.focused);

        // Focus moves: one node has it at a time
        let settings_id = tree.get_by_id("nav-settings").unwrap().id;
        tree.set_focused(Some(settings_id));
        let focused: Vec<DomId> = tree
            .nodes()
            .filter(|n| n.state.focused)
            .map(|n| n.id)
            .collect();
        assert_eq!(focused, [settings_id]);

        // Clear focus
        tree.set_focused(None);
        assert!(tree.nodes().all(|n| !n.state.focused));

        // Hover marks the node and every ancestor, nothing else
        let hovered = |tree: &DomTree| -> HashSet<DomId> {
            tree.nodes()
                .filter(|n| n.state.hovered)
                .map(|n| n.id)
                .collect()
        };
        let sidebar = tree.get_by_class("sidebar").first().unwrap().id;
        let content = tree.get_by_class("content").first().unwrap().id;
        let card = tree.get_by_class("featured").first().unwrap().id;
        tree.set_hovered(Some(button_id));
        assert_eq!(hovered(&tree), HashSet::from([root_id, sidebar, button_id]));
        // Hovering another node drops the old chain
        tree.set_hovered(Some(card));
        assert_eq!(hovered(&tree), HashSet::from([root_id, content, card]));
        tree.set_hovered(None);
        assert!(tree.nodes().all(|n| !n.state.hovered));
    }

    #[test]
    fn test_dom_tree_dirty_nodes() {
        let mut tree = create_test_tree();

        // Initially every node is dirty (just created)
        let dirty: HashSet<DomId> = tree.get_dirty_nodes().into_iter().collect();
        let all: HashSet<DomId> = tree.nodes().map(|n| n.id).collect();
        assert_eq!(dirty, all);

        // Clear dirty flags
        tree.clear_dirty_flags();
        assert!(tree.get_dirty_nodes().is_empty());

        // Only the nodes whose flag is set are reported
        let button = tree.get_by_id("nav-home").unwrap().id;
        tree.get_mut(button).unwrap().state.dirty = true;
        assert_eq!(tree.get_dirty_nodes(), [button]);
    }

    #[test]
    fn test_query_combinators() {
        let mut tree = DomTree::new();

        // Create structure: App > Container > Button
        let root = tree.create_root(WidgetMeta::new("App").id("app"));
        let container = tree.add_child(root, WidgetMeta::new("Container").id("container"));
        let _button = tree.add_child(container, WidgetMeta::new("Button").id("btn"));

        let id_of = |selector: &str| tree.query_one(selector).and_then(|n| n.element_id());
        // Descendant selector (space), across one level or two
        assert_eq!(id_of("Container Button"), Some("btn"));
        assert_eq!(id_of("App Button"), Some("btn"));

        // Child selector (>)
        assert_eq!(id_of("Container > Button"), Some("btn"));

        // Should not match non-direct child
        let result = tree.query_one("App > Button");
        assert!(result.is_none());
    }

    fn cached_selectors(tree: &DomTree) -> usize {
        tree.selector_cache.read().unwrap().len()
    }

    #[test]
    fn the_selector_cache_stays_within_its_limit() {
        let tree = create_test_tree();
        for i in 0..SELECTOR_CACHE_LIMIT * 3 {
            tree.query_one(&format!("#row-{i}"));
            assert!(cached_selectors(&tree) <= SELECTOR_CACHE_LIMIT);
        }
    }

    #[test]
    fn the_selector_cache_fills_up_to_the_limit_and_then_starts_over() {
        let tree = create_test_tree();
        for i in 0..SELECTOR_CACHE_LIMIT {
            tree.query_one(&format!("#row-{i}"));
        }
        assert_eq!(cached_selectors(&tree), SELECTOR_CACHE_LIMIT);

        tree.query_one("#row-0");
        assert_eq!(
            cached_selectors(&tree),
            SELECTOR_CACHE_LIMIT,
            "a hit adds nothing"
        );

        tree.query_one("#one-more");
        assert_eq!(cached_selectors(&tree), 1);
    }

    #[test]
    fn a_query_still_finds_its_node_after_the_cache_started_over() {
        let tree = create_test_tree();
        for i in 0..SELECTOR_CACHE_LIMIT + 1 {
            tree.query_one(&format!("#row-{i}"));
        }
        assert!(tree.query_one("Button").is_some());
    }

    #[test]
    fn clearing_the_selector_cache_empties_it() {
        let tree = create_test_tree();
        tree.query_one("Button");
        assert_eq!(cached_selectors(&tree), 1);
        tree.clear_selector_cache();
        assert_eq!(cached_selectors(&tree), 0);
    }

    fn two_named_children() -> (DomTree, DomId, DomId) {
        let mut tree = DomTree::new();
        let root = tree.create_root(WidgetMeta::new("App"));
        let a = tree.add_child(root, WidgetMeta::new("Item").id("a"));
        let b = tree.add_child(root, WidgetMeta::new("Item").id("b"));
        (tree, a, b)
    }

    #[test]
    fn adding_a_child_marks_the_sibling_that_stops_being_last_dirty() {
        let mut tree = DomTree::new();
        let root = tree.create_root(WidgetMeta::new("App"));
        let first = tree.add_child(root, WidgetMeta::new("Item"));
        tree.clear_dirty_flags();

        let second = tree.add_child(root, WidgetMeta::new("Item"));
        let first_state = &tree.get(first).unwrap().state;
        assert!(!first_state.last_child && !first_state.only_child);
        // `:last-child` and `:only-child` no longer match it, so its computed
        // style is stale
        assert!(first_state.dirty);
        assert!(tree.get(second).unwrap().state.dirty);
    }

    #[test]
    fn siblings_can_swap_element_ids() {
        let (mut tree, first, second) = two_named_children();

        tree.apply_meta(first, &WidgetMeta::new("Item").id("b"));
        tree.apply_meta(second, &WidgetMeta::new("Item").id("a"));

        assert_eq!(tree.get_by_id("b").map(|n| n.id), Some(first));
        assert_eq!(tree.get_by_id("a").map(|n| n.id), Some(second));
    }

    #[test]
    fn dropping_an_id_another_node_took_keeps_that_node_findable() {
        let (mut tree, first, second) = two_named_children();

        tree.apply_meta(second, &WidgetMeta::new("Item").id("a"));
        tree.apply_meta(first, &WidgetMeta::new("Item"));

        assert_eq!(tree.get_by_id("a").map(|n| n.id), Some(second));
    }

    #[test]
    fn removing_a_node_whose_id_another_node_took_keeps_that_node_findable() {
        let (mut tree, first, second) = two_named_children();

        tree.apply_meta(second, &WidgetMeta::new("Item").id("a"));
        tree.remove(first);

        assert_eq!(tree.get_by_id("a").map(|n| n.id), Some(second));
        assert!(tree.get_by_id("b").is_none());
    }

    #[test]
    fn a_changed_or_removed_id_is_gone_when_nobody_else_took_it() {
        let (mut tree, first, second) = two_named_children();

        tree.apply_meta(first, &WidgetMeta::new("Item").id("c"));
        assert!(tree.get_by_id("a").is_none());

        tree.remove(second);
        assert!(tree.get_by_id("b").is_none());
    }

    #[test]
    fn test_remove_node() {
        let mut tree = create_test_tree();

        // The sidebar and its two buttons go; the root no longer lists it
        let sidebar = tree.get_by_class("sidebar").first().unwrap().id;
        let home = tree.get_by_id("nav-home").unwrap().id;
        tree.remove(sidebar);

        assert!(tree.get(sidebar).is_none());
        assert!(tree.get(home).is_none());
        assert_eq!(tree.len(), 4);
        assert!(tree.get_by_id("nav-home").is_none());
        assert!(tree.query_all("Button").is_empty());
        let content = tree.get_by_class("content").first().unwrap().id;
        assert_eq!(tree.root().unwrap().children, [content]);
    }

    #[test]
    fn test_query_one_returns_first_match_in_document_order() {
        let mut tree = DomTree::new();
        let root = tree.create_root(WidgetMeta::new("App"));
        // A nested match comes before its parent's later siblings
        let group = tree.add_child(root, WidgetMeta::new("Container"));
        let mut expected = Vec::new();
        expected.push(tree.add_child(group, WidgetMeta::new("Button")));
        for _ in 0..15 {
            expected.push(tree.add_child(root, WidgetMeta::new("Button")));
        }

        assert_eq!(tree.query_one("Button").map(|n| n.id), Some(expected[0]));

        let all: Vec<DomId> = tree.query_all("Button").iter().map(|n| n.id).collect();
        assert_eq!(all, expected);
        assert_eq!(
            tree.query_all("Button").first().map(|n| n.id),
            Some(expected[0])
        );
    }

    #[test]
    fn test_remove_root_clears_root() {
        let mut tree = create_test_tree();
        let root = tree.root_id().unwrap();

        tree.remove(root);

        assert!(tree.is_empty());
        assert_eq!(tree.root_id(), None);
        assert!(tree.root().is_none());
        assert!(tree.focusable_in_order().is_empty());
    }

    #[test]
    fn test_remove_updates_sibling_positions() {
        let mut tree = DomTree::new();
        let root = tree.create_root(WidgetMeta::new("App"));
        let a = tree.add_child(root, WidgetMeta::new("Item").id("a"));
        let b = tree.add_child(root, WidgetMeta::new("Item").id("b"));
        let c = tree.add_child(root, WidgetMeta::new("Item").id("c"));
        tree.clear_dirty_flags();

        tree.remove(c);
        let state = &tree.get(b).unwrap().state;
        assert_eq!((state.child_index, state.sibling_count), (1, 2));
        assert!(state.last_child);
        // Its structural pseudo-classes changed, so its style is stale
        assert!(state.dirty);
        assert_eq!(tree.query_one("Item:last-child").map(|n| n.id), Some(b));

        tree.remove(a);
        let state = &tree.get(b).unwrap().state;
        assert_eq!((state.child_index, state.sibling_count), (0, 1));
        assert!(state.first_child && state.last_child && state.only_child);
        assert_eq!(tree.query_one("Item:first-child").map(|n| n.id), Some(b));
    }

    /// An id no node has
    const MISSING: DomId = DomId(u64::MAX);

    fn types(tree: &DomTree) -> Vec<String> {
        tree.document_order()
            .iter()
            .map(|n| n.widget_type().to_string())
            .collect()
    }

    #[test]
    fn document_order_walks_a_detached_subtree_from_its_top_even_when_it_was_made_last() {
        let mut tree = DomTree::new();
        tree.create_root(WidgetMeta::new("App"));
        // Made first, but moved under a node made after it
        let child = tree.add_child(MISSING, WidgetMeta::new("Child"));
        let top = tree.add_child(MISSING, WidgetMeta::new("Top"));
        tree.get_mut(child).unwrap().parent = Some(top);
        tree.get_mut(top).unwrap().children = vec![child];
        assert_eq!(types(&tree), ["App", "Top", "Child"]);

        // A parent cycle ends the climb instead of looping
        tree.get_mut(top).unwrap().parent = Some(child);
        let order = types(&tree);
        assert_eq!(order.len(), 3);
        assert_eq!(order[0], "App");
    }

    #[test]
    fn apply_meta_gives_a_node_its_first_element_id_and_takes_it_away() {
        let mut tree = DomTree::new();
        let root = tree.create_root(WidgetMeta::new("App"));
        let item = tree.add_child(root, WidgetMeta::new("Item"));

        assert!(tree.apply_meta(item, &WidgetMeta::new("Item").id("named")));
        assert_eq!(tree.get_by_id("named").map(|n| n.id), Some(item));
        assert_eq!(tree.query_one("#named").map(|n| n.id), Some(item));

        assert!(tree.apply_meta(item, &WidgetMeta::new("Item")));
        assert!(tree.get_by_id("named").is_none());
        assert!(tree.query_one("#named").is_none());
    }

    #[test]
    fn apply_meta_reports_each_field_that_changed() {
        let (mut tree, first, _) = two_named_children();
        let same = WidgetMeta::new("Item").id("a");
        assert!(!tree.apply_meta(first, &same));
        assert!(!tree.apply_meta(MISSING, &same));

        // A field on its own is a change, and is copied onto the node
        assert!(tree.apply_meta(first, &same.clone().key("k")));
        assert!(tree.get(first).unwrap().meta.key.is_some());
        let keyed = same.clone().key("k");
        assert!(tree.apply_meta(first, &keyed.clone().focusable()));
        assert!(tree.get(first).unwrap().meta.focusable);
        assert_eq!(tree.focusable_in_order(), [first]);
        assert!(tree.apply_meta(first, &keyed.clone().focusable().focus_scope(true)));
        assert_eq!(tree.open_focus_scope(&HashSet::new()), Some(first));
        // Nothing left to change
        assert!(!tree.apply_meta(first, &keyed.focusable().focus_scope(true)));
    }

    #[test]
    fn set_children_on_a_missing_parent_changes_nothing() {
        let (mut tree, first, second) = two_named_children();
        tree.clear_dirty_flags();
        tree.set_children(MISSING, vec![second, first]);
        let root = tree.root_id().unwrap();
        assert_eq!(tree.get(root).unwrap().children, [first, second]);
        assert_eq!(tree.get(first).unwrap().state.child_index, 0);
        assert!(!tree.get(first).unwrap().state.dirty);
    }

    #[test]
    fn set_children_numbers_the_known_children_and_the_walk_skips_the_rest() {
        let (mut tree, first, second) = two_named_children();
        let root = tree.root_id().unwrap();
        tree.set_children(root, vec![MISSING, second, first]);
        let state = &tree.get(second).unwrap().state;
        assert_eq!((state.child_index, state.sibling_count), (1, 3));
        // The unknown id is in the list but no node is walked for it
        assert_eq!(types(&tree), ["App", "Item", "Item"]);
        let order: Vec<DomId> = tree.query_all("Item").iter().map(|n| n.id).collect();
        assert_eq!(order, [second, first]);
        // The focus walks step over it too
        assert!(tree.focusable_in_order().is_empty());
        assert_eq!(tree.open_focus_scope(&HashSet::new()), None);
    }

    #[test]
    fn a_child_listed_twice_is_walked_once() {
        let (mut tree, first, second) = two_named_children();
        let root = tree.root_id().unwrap();
        tree.set_children(root, vec![first, first, second]);
        let order: Vec<DomId> = tree.query_all("Item").iter().map(|n| n.id).collect();
        assert_eq!(order, [first, second]);
    }

    #[test]
    fn add_child_renumbers_the_known_siblings_past_an_unknown_one() {
        let (mut tree, first, second) = two_named_children();
        let root = tree.root_id().unwrap();
        tree.set_children(root, vec![MISSING, second, first]);
        let third = tree.add_child(root, WidgetMeta::new("Item"));

        // The unknown id still counts as a sibling, but has no state to update
        assert_eq!(
            tree.get(root).unwrap().children,
            [MISSING, second, first, third]
        );
        assert!(tree.get(MISSING).is_none());
        let state = &tree.get(first).unwrap().state;
        assert_eq!((state.child_index, state.sibling_count), (2, 4));
        assert!(!state.last_child);
        let state = &tree.get(third).unwrap().state;
        assert_eq!((state.child_index, state.sibling_count), (3, 4));
        assert!(state.last_child);
    }

    #[test]
    fn a_child_its_parent_no_longer_lists_comes_after_the_roots_tree() {
        let mut tree = DomTree::new();
        let root = tree.create_root(WidgetMeta::new("App"));
        let detached = tree.add_child(root, WidgetMeta::new("Detached"));
        tree.add_child(detached, WidgetMeta::new("Leaf"));
        tree.add_child(root, WidgetMeta::new("Kept"));
        let kept = tree.get(root).unwrap().children[1];
        tree.set_children(root, vec![kept]);

        // Its parent is walked already, so its own subtree starts at it
        assert_eq!(types(&tree), ["App", "Kept", "Detached", "Leaf"]);
    }

    #[test]
    fn the_open_focus_scope_is_the_last_one_not_hidden() {
        let mut tree = DomTree::new();
        assert_eq!(tree.open_focus_scope(&HashSet::new()), None);

        let root = tree.create_root(WidgetMeta::new("App"));
        let outer = tree.add_child(root, WidgetMeta::new("Modal").focus_scope(true));
        let inner = tree.add_child(outer, WidgetMeta::new("Modal").focus_scope(true));
        let button = tree.add_child(inner, WidgetMeta::new("Button").focusable());
        tree.add_child(root, WidgetMeta::new("Text"));

        assert_eq!(tree.open_focus_scope(&HashSet::new()), Some(inner));
        assert_eq!(tree.open_focus_scope(&HashSet::from([inner])), Some(outer));
        assert_eq!(tree.open_focus_scope(&HashSet::from([outer])), None);

        let mut out = Vec::new();
        tree.collect_focusable(root, &HashSet::new(), &mut out);
        assert_eq!(out, [button]);
        out.clear();
        tree.collect_focusable(root, &HashSet::from([inner]), &mut out);
        assert!(out.is_empty());
        tree.collect_focusable(MISSING, &HashSet::new(), &mut out);
        assert!(out.is_empty());
    }
}
