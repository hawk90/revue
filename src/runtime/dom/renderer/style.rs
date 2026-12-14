//! Style computation for DomRenderer

use crate::dom::cascade::CompiledSelectors;
use crate::dom::renderer::types::DomRenderer;
use crate::dom::{DomId, DomNode};
use crate::style::Style;

impl DomRenderer {
    /// Ensure selector cache is populated (parse once, reuse everywhere)
    pub(crate) fn ensure_selectors_cached(&mut self) {
        if self.cached_selectors.is_none() {
            let compiled = CompiledSelectors::new(&self.stylesheet);
            self.has_sibling_combinators = compiled.selectors.iter().any(|(selector, _)| {
                selector.parts.iter().any(|(_, combinator)| {
                    matches!(
                        combinator,
                        Some(crate::dom::Combinator::AdjacentSibling)
                            | Some(crate::dom::Combinator::GeneralSibling)
                    )
                })
            });
            self.cached_selectors = Some(compiled);
        }
    }

    /// The style the rules give a node, without what it inherits from its
    /// parent.
    ///
    /// Computed on each call: the style cache holds the inherited styles the
    /// app draws with, so this neither reads nor fills it (#1937).
    pub fn style_for(&mut self, node_id: DomId) -> Option<Style> {
        self.compute_node_style(node_id, None)
    }

    /// Get computed style for a node with inheritance from parent
    pub fn style_for_with_inheritance(&mut self, node_id: DomId) -> Option<Style> {
        // Check cache
        if let Some(style) = self.styles.get(&node_id) {
            return Some(style.clone());
        }

        // Get parent info first (to avoid borrow conflicts)
        let parent_id = self.tree.get(node_id)?.parent;

        // Ensure parent is computed first (recursive call)
        if let Some(pid) = parent_id {
            if !self.styles.contains_key(&pid) {
                self.style_for_with_inheritance(pid);
            }
        }

        // Now get parent style from cache
        let parent_style = parent_id.and_then(|pid| self.styles.get(&pid).cloned());

        let style = self.compute_node_style(node_id, parent_style.as_ref())?;
        self.styles.insert(node_id, style.clone());
        Some(style)
    }

    /// Match and cascade one node with the kept selectors
    fn compute_node_style(
        &mut self,
        node_id: DomId,
        parent_style: Option<&Style>,
    ) -> Option<Style> {
        self.ensure_selectors_cached();
        let compiled = self.cached_selectors.as_ref()?;
        let node = self.tree.get(node_id)?;
        let get_node = |id: DomId| -> Option<&DomNode> { self.tree.get(id) };
        Some(compiled.compute_style(&self.stylesheet, node, parent_style, get_node))
    }

    /// The style the cascade computed for a node on the last pass, if any.
    ///
    /// Read-only and non-computing, unlike [`style_for`](Self::style_for) - for
    /// asking what the cascade produced without changing it.
    pub fn computed_style(&self, node_id: DomId) -> Option<&Style> {
        self.styles.get(&node_id)
    }

    /// Compute every node's style, with inheritance.
    ///
    /// It used to fill the style cache without inheritance, which then gave
    /// those styles to [`style_for_with_inheritance`] and the app (#1937).
    ///
    /// [`style_for_with_inheritance`]: Self::style_for_with_inheritance
    #[deprecated(
        since = "3.20.0",
        note = "use compute_styles_with_inheritance; the cache holds inherited styles only (#1937)"
    )]
    pub fn compute_styles(&mut self) {
        self.compute_styles_with_inheritance();
    }

    /// Compute all styles with CSS inheritance
    ///
    /// Walks the tree from root to leaves, ensuring parents are computed
    /// before children so inherited properties propagate correctly.
    pub fn compute_styles_with_inheritance(&mut self) {
        // With dirty tracking, we no longer need to clear the entire cache
        // Only dirty nodes will be recomputed (see compute_subtree_styles)

        // Start from root and walk tree in order
        if let Some(root_id) = self.tree.root_id() {
            self.compute_subtree_styles(root_id);
        }
    }

    /// Recursively compute styles for a subtree
    pub(crate) fn compute_subtree_styles(&mut self, node_id: DomId) {
        self.compute_subtree_styles_inner(node_id, false);
    }

    /// `inherited_changed` says the parent's computed style was rebuilt, so
    /// whatever this node inherits from it is stale even if the node itself did
    /// not change. Without it a `color` set on a container would never reach the
    /// children that inherit it, because they are clean and cached.
    fn compute_subtree_styles_inner(&mut self, node_id: DomId, inherited_changed: bool) {
        let (dirty, subtree_dirty) = match self.tree.get(node_id) {
            Some(node) => (node.state.dirty, node.state.subtree_dirty),
            None => return,
        };
        let cached = self.styles.contains_key(&node_id);

        // Settled, with nothing stale above or below: the whole subtree can be
        // skipped. This early-out is what keeps an unchanged frame from
        // recomputing the entire cascade.
        if !dirty && !subtree_dirty && !inherited_changed && cached {
            return;
        }

        // `subtree_dirty` alone means this node is only on the way to something
        // below it - pass through without recomputing, and without telling the
        // children anything changed.
        let recomputed = dirty || inherited_changed || !cached;
        if recomputed {
            // The cache answers before the dirty flag is ever consulted, so
            // dropping the entry is what actually forces the recomputation.
            self.styles.remove(&node_id);
            let _ = self.style_for_with_inheritance(node_id);
        }

        if let Some(node) = self.tree.get_mut(node_id) {
            node.state.dirty = false;
            node.state.subtree_dirty = false;
        }

        // Get children (need to collect to avoid borrow issues)
        let children: Vec<DomId> = self
            .tree
            .get(node_id)
            .map(|n| n.children.clone())
            .unwrap_or_default();

        for child_id in children {
            self.compute_subtree_styles_inner(child_id, recomputed);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The root sets an inherited `color` and a non-inherited `gap`; the
    /// child sets only `padding`
    const CSS: &str = "root { color: #ff0000; gap: 2; } child { padding: 1; }";

    fn create_test_renderer_with_nodes() -> DomRenderer {
        let mut renderer = DomRenderer::with_stylesheet(crate::style::parse_css(CSS).unwrap());
        let root_meta = crate::dom::WidgetMeta::new("root");
        let child_meta = crate::dom::WidgetMeta::new("child");
        renderer.build_tree(root_meta, vec![child_meta]);
        renderer
    }

    fn root_and_child(renderer: &DomRenderer) -> (DomId, DomId) {
        let root = renderer.tree.root().unwrap();
        (root.id, root.children[0])
    }

    const RED: crate::style::Color = crate::style::Color::rgb(255, 0, 0);

    /// Every node is in the cache, with what the rules and the parent give it
    fn assert_every_node_styled_with_inheritance(renderer: &DomRenderer) {
        let (root, child) = root_and_child(renderer);
        assert_eq!(renderer.styles.len(), 2);
        let root_style = renderer.computed_style(root).unwrap();
        assert_eq!(root_style.visual.color, RED);
        assert_eq!(root_style.layout.gap, Some(2));
        let child_style = renderer.computed_style(child).unwrap();
        assert_eq!(child_style.spacing.padding, crate::style::Spacing::all(1));
        // Color is inherited, gap is not
        assert_eq!(child_style.visual.color, RED);
        assert_eq!(child_style.layout.gap, Style::default().layout.gap);
    }

    #[test]
    fn test_style_for_nonexistent_node() {
        let mut renderer = create_test_renderer_with_nodes();
        let fake_id = crate::dom::DomId::new(999);
        let result = renderer.style_for(fake_id);
        assert!(result.is_none());
    }

    #[test]
    fn test_style_for_with_inheritance_nonexistent_node() {
        let mut renderer = create_test_renderer_with_nodes();
        let fake_id = crate::dom::DomId::new(999);
        let result = renderer.style_for_with_inheritance(fake_id);
        assert!(result.is_none());
    }

    #[test]
    #[allow(deprecated)]
    fn test_compute_styles_empty_tree() {
        let mut renderer = DomRenderer::with_stylesheet(crate::style::StyleSheet::new());
        renderer.compute_styles();
        assert!(renderer.styles.is_empty());
    }

    #[test]
    fn test_compute_styles_with_inheritance_empty_tree() {
        let mut renderer = DomRenderer::with_stylesheet(crate::style::StyleSheet::new());
        renderer.compute_styles_with_inheritance();
        assert!(renderer.styles.is_empty());
    }

    #[test]
    #[allow(deprecated)]
    fn test_compute_styles_with_tree() {
        let mut renderer = create_test_renderer_with_nodes();
        assert!(renderer.styles.is_empty());

        renderer.compute_styles();

        // The same inherited styles as compute_styles_with_inheritance (#1937)
        assert_every_node_styled_with_inheritance(&renderer);
    }

    #[test]
    fn test_compute_styles_with_inheritance_with_tree() {
        let mut renderer = create_test_renderer_with_nodes();
        assert!(renderer.styles.is_empty());

        renderer.compute_styles_with_inheritance();

        assert_every_node_styled_with_inheritance(&renderer);
    }

    #[test]
    fn style_for_leaves_the_style_cache_alone() {
        let mut renderer = create_test_renderer_with_nodes();
        let (_, child) = root_and_child(&renderer);

        // The rules only: the child's padding, not the root's color
        let style = renderer.style_for(child).unwrap();
        assert_eq!(style.spacing.padding, crate::style::Spacing::all(1));
        assert_eq!(style.visual.color, Style::default().visual.color);
        assert!(renderer.styles.is_empty());
    }

    #[test]
    fn styling_every_node_parses_the_selectors_once() {
        // One kept set of selectors for the whole pass, not one per node (#1904)
        let mut renderer = create_test_renderer_with_nodes();
        renderer.compute_styles_with_inheritance();
        let kept = renderer
            .cached_selectors
            .as_ref()
            .map(|c| c.selectors.as_ptr())
            .expect("selectors are kept after a pass");
        renderer.styles.clear();
        renderer.compute_styles_with_inheritance();
        assert_eq!(
            renderer
                .cached_selectors
                .as_ref()
                .map(|c| c.selectors.as_ptr()),
            Some(kept)
        );
        renderer.invalidate_styles();
        assert!(renderer.cached_selectors.is_none());
    }

    #[test]
    fn test_style_for_with_inheritance_caches_result() {
        let mut renderer = create_test_renderer_with_nodes();
        let root_id = renderer.tree.root_id().unwrap();

        let style1 = renderer.style_for_with_inheritance(root_id).unwrap();
        assert_eq!(style1.layout.gap, Some(2));

        // Swap the rules behind the renderer's back: a cached answer does not
        // see them
        renderer.stylesheet = crate::style::parse_css("root { gap: 5; }").unwrap();
        renderer.cached_selectors = None;
        let style2 = renderer.style_for_with_inheritance(root_id).unwrap();
        assert_eq!(style2.layout.gap, Some(2));

        // Dropping the cache entry recomputes with the new rules
        renderer.styles.clear();
        let style3 = renderer.style_for_with_inheritance(root_id).unwrap();
        assert_eq!(style3.layout.gap, Some(5));
    }

    #[test]
    fn test_style_for_with_inheritance_computes_parent_first() {
        let mut renderer = create_test_renderer_with_nodes();
        let (root_id, child_id) = root_and_child(&renderer);

        // Computing child style also computes the parent's, and inherits it
        let child_style = renderer.style_for_with_inheritance(child_id).unwrap();
        assert_eq!(child_style.visual.color, RED);
        assert_eq!(child_style.spacing.padding, crate::style::Spacing::all(1));

        // Parent style is cached too
        assert_eq!(renderer.computed_style(root_id).unwrap().visual.color, RED);
    }
}
