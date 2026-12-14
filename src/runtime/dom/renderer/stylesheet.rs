//! Stylesheet management for DomRenderer

use crate::dom::renderer::types::DomRenderer;
use crate::style::StyleSheet;

impl DomRenderer {
    /// Create with a stylesheet
    pub fn with_stylesheet(stylesheet: StyleSheet) -> Self {
        Self {
            stylesheet,
            ..Self::new_internal()
        }
    }

    /// Set the stylesheet
    pub fn set_stylesheet(&mut self, stylesheet: StyleSheet) {
        self.stylesheet = stylesheet;
        // Invalidate cached selectors when stylesheet changes
        self.cached_selectors = None;
        // Invalidate style cache
        self.styles.clear();
    }

    /// Get mutable access to the stylesheet (for hot reload)
    pub fn stylesheet_mut(&mut self) -> &mut StyleSheet {
        // Invalidate cached selectors when stylesheet might be modified
        self.cached_selectors = None;
        // Invalidate style cache
        self.styles.clear();
        &mut self.stylesheet
    }

    /// Invalidate stylesheet and style caches
    pub fn invalidate_styles(&mut self) {
        self.cached_selectors = None;
        self.styles.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dom::WidgetMeta;
    use crate::style::{parse_css, Spacing};

    /// A renderer whose one node is styled, so both caches are full
    fn styled(css: &str) -> DomRenderer {
        let mut renderer = DomRenderer::with_stylesheet(parse_css(css).unwrap());
        renderer.build_tree(WidgetMeta::new("Button"), vec![]);
        renderer.compute_styles_with_inheritance();
        assert!(renderer.cached_selectors.is_some());
        assert_eq!(renderer.styles.len(), 1);
        renderer
    }

    /// The root's padding, computed again from the current stylesheet
    fn padding(renderer: &mut DomRenderer) -> Spacing {
        let root = renderer.tree().root_id().unwrap();
        renderer.compute_styles_with_inheritance();
        renderer.computed_style(root).unwrap().spacing.padding
    }

    fn assert_caches_empty(renderer: &DomRenderer) {
        assert!(renderer.styles.is_empty());
        assert!(renderer.cached_selectors.is_none());
    }

    #[test]
    fn with_stylesheet_styles_with_that_stylesheet() {
        let mut renderer = styled("Button { padding: 1; }");
        assert_eq!(padding(&mut renderer), Spacing::all(1));
    }

    #[test]
    fn set_stylesheet_drops_both_caches_and_styles_with_the_new_rules() {
        let mut renderer = styled("Button { padding: 1; }");

        renderer.set_stylesheet(parse_css("Button { padding: 2; }").unwrap());

        assert_caches_empty(&renderer);
        assert_eq!(padding(&mut renderer), Spacing::all(2));
    }

    #[test]
    fn stylesheet_mut_drops_both_caches_and_styles_with_the_edited_rules() {
        let mut renderer = styled("Button { padding: 1; }");

        // Dropped on access, before any edit
        let sheet = renderer.stylesheet_mut();
        sheet.rules[0].declarations[0].value = "3".to_string();

        assert_caches_empty(&renderer);
        assert_eq!(padding(&mut renderer), Spacing::all(3));
    }

    #[test]
    fn invalidate_styles_drops_both_caches_and_keeps_the_rules() {
        let mut renderer = styled("Button { padding: 1; }");

        renderer.invalidate_styles();

        assert_caches_empty(&renderer);
        assert_eq!(padding(&mut renderer), Spacing::all(1));
    }
}
