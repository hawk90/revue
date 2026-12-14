//! DOM building logic for DomRenderer

use crate::dom::renderer::types::DomRenderer;
use crate::dom::DomId;
use crate::dom::WidgetMeta;
use crate::widget::View;

#[allow(dead_code)]
impl DomRenderer {
    /// Build DOM from scratch (first frame or full rebuild)
    pub(crate) fn build_fresh<V: View>(&mut self, root: &V) {
        self.tree = crate::dom::DomTree::new();
        self.styles.clear();

        self.structure_dirty = true;

        // Create root node and recursively build children
        let meta = root.meta();
        let root_id = self.tree.create_root(meta);
        self.apply_inline_style(root_id, &root.inline_style());

        // Recursively build child nodes
        build_children_internal(self, root_id, root.children());
    }

    /// Force a full DOM rebuild on next build() call
    pub fn invalidate(&mut self) {
        self.tree = crate::dom::DomTree::new();
        self.styles.clear();
    }

    /// Build DOM with children
    pub fn build_tree(&mut self, root_meta: WidgetMeta, children: Vec<WidgetMeta>) {
        self.tree = crate::dom::DomTree::new();
        self.styles.clear();

        let root_id = self.tree.create_root(root_meta);
        for child_meta in children {
            self.tree.add_child(root_id, child_meta);
        }
    }
}

/// Standalone function to recursively build child nodes
pub(crate) fn build_children_internal(
    renderer: &mut DomRenderer,
    parent_id: DomId,
    children: &[Box<dyn View>],
) {
    for child in children {
        let child_meta = child.meta();
        let child_id = renderer.tree.add_child(parent_id, child_meta);
        renderer.apply_inline_style(child_id, &child.inline_style());

        // Recursively process this child's children
        build_children_internal(renderer, child_id, child.children());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn renderer() -> DomRenderer {
        DomRenderer::with_stylesheet(
            crate::style::parse_css("child { padding: 1; } other { padding: 2; }").unwrap(),
        )
    }

    /// The widget types of the root's children, in order
    fn child_types(renderer: &DomRenderer) -> Vec<String> {
        let root = renderer.tree.root().unwrap();
        root.children
            .iter()
            .map(|id| {
                let child = renderer.tree.get(*id).unwrap();
                assert_eq!(child.parent, Some(root.id));
                child.widget_type().to_string()
            })
            .collect()
    }

    #[test]
    fn build_tree_makes_the_root_and_its_children_in_order() {
        let mut renderer = renderer();

        renderer.build_tree(WidgetMeta::new("root"), vec![]);
        assert_eq!(renderer.tree.len(), 1);
        assert_eq!(renderer.tree.root().unwrap().widget_type(), "root");
        assert!(child_types(&renderer).is_empty());

        renderer.build_tree(
            WidgetMeta::new("root"),
            vec![WidgetMeta::new("child1"), WidgetMeta::new("child2")],
        );
        assert_eq!(renderer.tree.len(), 3);
        assert_eq!(child_types(&renderer), ["child1", "child2"]);
    }

    #[test]
    fn build_tree_replaces_the_previous_tree_and_its_styles() {
        let mut renderer = renderer();
        renderer.build_tree(WidgetMeta::new("root"), vec![WidgetMeta::new("child")]);
        renderer.compute_styles_with_inheritance();
        assert_eq!(renderer.styles.len(), 2);

        renderer.build_tree(WidgetMeta::new("root"), vec![WidgetMeta::new("other")]);

        assert_eq!(renderer.tree.len(), 2);
        assert_eq!(child_types(&renderer), ["other"]);
        assert!(renderer.styles.is_empty());
        // Styled again from scratch, by the new tree's rules
        renderer.compute_styles_with_inheritance();
        let other = renderer.tree.root().unwrap().children[0];
        assert_eq!(
            renderer.computed_style(other).unwrap().spacing.padding,
            crate::style::Spacing::all(2)
        );
    }

    #[test]
    fn invalidate_drops_the_tree_and_its_styles() {
        let mut renderer = renderer();
        renderer.build_tree(WidgetMeta::new("root"), vec![WidgetMeta::new("child")]);
        renderer.compute_styles_with_inheritance();
        assert_eq!(renderer.styles.len(), 2);

        renderer.invalidate();

        assert!(renderer.tree.is_empty());
        assert!(renderer.tree.root_id().is_none());
        assert!(renderer.styles.is_empty());
    }
}
