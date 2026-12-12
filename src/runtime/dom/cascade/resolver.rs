//! CSS style resolver
//!
//! Matches CSS selectors to DOM nodes and computes the final styles.

use super::super::node::DomNode;
use super::super::selector::{PseudoClass, Selector};
use super::super::DomId;
use super::specificity::Specificity;
use crate::style::{apply_declaration, Rule, Style, StyleSheet};
use std::collections::{HashMap, HashSet, VecDeque};

// Import StyleMerge trait for merge() method
use super::merge::StyleMerge;

/// Whether `selector` can change its match while the node keeps its DomId:
/// it reads node state or position, through a pseudo-class (`:hover`,
/// `:first-child`) or a state attribute (`[disabled]`, `[focus]`), in any of
/// its parts
fn is_dynamic_selector(selector: &Selector) -> bool {
    selector.parts.iter().any(|(part, _)| {
        part.pseudo_classes.iter().any(is_dynamic_pseudo_class)
            || part
                .attributes
                .iter()
                .any(|attr| is_state_attribute(&attr.name))
    })
}

/// The attribute names that read node state rather than the widget's meta
fn is_state_attribute(name: &str) -> bool {
    matches!(
        name,
        "disabled" | "checked" | "selected" | "focused" | "focus" | "hovered" | "hover"
    )
}

/// Whether `pseudo` can change its match without the node's DomId changing
fn is_dynamic_pseudo_class(pseudo: &PseudoClass) -> bool {
    match pseudo {
        // Dynamic pseudo-classes that depend on node state
        PseudoClass::Focus
        | PseudoClass::Hover
        | PseudoClass::Active
        | PseudoClass::Disabled
        | PseudoClass::Enabled
        | PseudoClass::Checked
        | PseudoClass::Selected => true,
        // Position-dependent pseudo-classes (structural but can change without DomId change)
        PseudoClass::FirstChild
        | PseudoClass::LastChild
        | PseudoClass::OnlyChild
        | PseudoClass::NthChild(_)
        | PseudoClass::NthLastChild(_) => true,
        // Empty is relatively stable (can be cached)
        PseudoClass::Empty => false,
        // `:not(:hover)` changes whenever `:hover` does (#1683)
        PseudoClass::Not(inner) => is_dynamic_pseudo_class(inner),
    }
}

/// Cache entry for matched rules
/// Stores selector indices (positions in the selectors Vec) for O(1) lookup
#[derive(Debug, Clone)]
struct CachedMatchedRules {
    /// Selector indices that matched this node (O(1) lookup into self.selectors)
    selector_indices: Vec<usize>,
}

/// LRU cache for matched rules
/// Bounded size to prevent unbounded memory growth
struct MatchCache {
    /// Map from DomId to cached rules
    cache: HashMap<DomId, CachedMatchedRules>,
    /// LRU ordering (front = least recently used, back = most recently used)
    lru_order: VecDeque<DomId>,
    /// Maximum cache size
    max_size: usize,
}

impl MatchCache {
    /// Create a new cache with the given max size
    fn new(max_size: usize) -> Self {
        Self {
            cache: HashMap::new(),
            lru_order: VecDeque::with_capacity(max_size),
            max_size,
        }
    }

    /// Get cached rules for a node
    fn get(&mut self, id: DomId) -> Option<&CachedMatchedRules> {
        if self.cache.contains_key(&id) {
            // Move to end (most recently used)
            if let Some(pos) = self.lru_order.iter().position(|&x| x == id) {
                self.lru_order.remove(pos);
                self.lru_order.push_back(id);
            }
            self.cache.get(&id)
        } else {
            None
        }
    }

    /// Insert rules into the cache
    fn insert(&mut self, id: DomId, rules: CachedMatchedRules) {
        // Evict if at capacity
        if self.lru_order.len() >= self.max_size {
            if let Some(evict_id) = self.lru_order.pop_front() {
                self.cache.remove(&evict_id);
            }
        }

        // Add new entry
        self.lru_order.push_back(id);
        self.cache.insert(id, rules);
    }

    /// Clear the cache (call when DOM changes)
    fn clear(&mut self) {
        self.cache.clear();
        self.lru_order.clear();
    }
}

/// A matched CSS rule with its specificity
#[derive(Debug, Clone)]
pub struct MatchedRule<'a> {
    /// The selector that matched
    pub selector: &'a Selector,
    /// The rule containing declarations
    pub rule: &'a Rule,
    /// Computed specificity
    pub specificity: Specificity,
}

/// Index for fast selector lookup by key (element, class, id, or universal)
///
/// This reduces the number of selector comparisons from O(n*m) to O(n*k)
/// where n = nodes, m = total selectors, k = relevant selectors per node (usually << m).
struct SelectorIndex {
    /// Map from element name to selector indices
    by_element: HashMap<String, Vec<usize>>,
    /// Map from class name to selector indices
    by_class: HashMap<String, Vec<usize>>,
    /// Map from id to selector indices
    by_id: HashMap<String, Vec<usize>>,
    /// Universal selectors that match everything
    universal: Vec<usize>,
}

impl SelectorIndex {
    /// Build an index from selectors
    fn build(selectors: &[(Selector, usize)]) -> Self {
        let mut by_element: HashMap<String, Vec<usize>> = HashMap::new();
        let mut by_class: HashMap<String, Vec<usize>> = HashMap::new();
        let mut by_id: HashMap<String, Vec<usize>> = HashMap::new();
        let mut universal: Vec<usize> = Vec::new();

        for (idx, (selector, _rule_idx)) in selectors.iter().enumerate() {
            // Get the target (rightmost) part of the selector
            let target = match selector.target() {
                Some(t) => t,
                None => continue,
            };

            // Determine the primary key for this selector
            // Priority: id > element > class > universal
            if let Some(ref id) = target.id {
                by_id.entry(id.clone()).or_default().push(idx);
            } else if let Some(ref element) = target.element {
                by_element.entry(element.clone()).or_default().push(idx);
            } else if !target.classes.is_empty() {
                // Index by first class for simplicity
                if let Some(first_class) = target.classes.first() {
                    by_class.entry(first_class.clone()).or_default().push(idx);
                }
            } else {
                // Universal selector or pseudo-class only
                universal.push(idx);
            }
        }

        Self {
            by_element,
            by_class,
            by_id,
            universal,
        }
    }

    /// Get candidate selector indices for a node
    fn get_candidates(&self, node: &DomNode) -> Vec<usize> {
        let mut candidates = Vec::new();
        let mut seen = HashSet::new();

        // Always include universal selectors
        for &idx in &self.universal {
            if seen.insert(idx) {
                candidates.push(idx);
            }
        }

        // Check by id (highest priority)
        if let Some(id) = node.element_id() {
            if let Some(indices) = self.by_id.get(id) {
                for &idx in indices {
                    if seen.insert(idx) {
                        candidates.push(idx);
                    }
                }
            }
        }

        // Check by element
        let element = node.widget_type();
        if let Some(indices) = self.by_element.get(element) {
            for &idx in indices {
                if seen.insert(idx) {
                    candidates.push(idx);
                }
            }
        }

        // Check by class (add all matching classes)
        for class in &node.meta.classes {
            if let Some(indices) = self.by_class.get(class) {
                for &idx in indices {
                    if seen.insert(idx) {
                        candidates.push(idx);
                    }
                }
            }
        }

        candidates
    }
}

/// Every selector of a stylesheet, one per selector in a list, with the
/// index of the rule it came from
fn parse_rule_selectors(stylesheet: &StyleSheet) -> Vec<(Selector, usize)> {
    let mut selectors = Vec::new();
    for (idx, rule) in stylesheet.rules.iter().enumerate() {
        // A list (`A, B`) is a selector each, all for the rule
        if let Ok(list) = super::super::parse_selectors(&rule.selector) {
            selectors.extend(list.into_iter().map(|selector| (selector, idx)));
        }
    }
    selectors
}

/// The selectors that match `node`, as (selector index, rule index) in the
/// order they apply, and whether any candidate reads node state or position
/// (so the answer must not be cached)
fn match_rules<'n, F>(
    selectors: &[(Selector, usize)],
    index: &SelectorIndex,
    node: &DomNode,
    get_node: &F,
) -> (Vec<(usize, usize)>, bool)
where
    F: Fn(DomId) -> Option<&'n DomNode>,
{
    let mut matched = Vec::with_capacity(4);
    let mut dynamic = false;
    // Only the candidates the index picks, not every selector
    for idx in index.get_candidates(node) {
        let (selector, rule_idx) = &selectors[idx];
        // A dynamic candidate makes the answer unsafe to keep whether it
        // matches now or not: `:hover` that misses now can match later
        if is_dynamic_selector(selector) {
            dynamic = true;
        }
        if crate::dom::selector::matching::matches(node, selector, get_node) {
            matched.push((idx, *rule_idx));
        }
    }
    // Lowest specificity first, then source order; stable, so two selectors
    // of one rule keep their order
    matched.sort_by_key(|&(idx, rule_idx)| {
        let (a, b, c) = selectors[idx].0.specificity();
        (a, b, c, rule_idx)
    });
    (matched, dynamic)
}

/// The style `rules` give a node: the parent's inherited values (or the
/// defaults), each rule's declarations in order, then the inline style
fn cascade<'r>(
    stylesheet: &StyleSheet,
    rules: impl IntoIterator<Item = &'r Rule>,
    node: &DomNode,
    parent_style: Option<&Style>,
) -> Style {
    let mut style = parent_style.map_or_else(Style::default, Style::inherit);
    for rule in rules {
        for decl in &rule.declarations {
            apply_declaration(
                &mut style,
                &decl.property,
                &decl.value,
                &stylesheet.variables,
            );
        }
    }
    // Inline style last (highest priority)
    if let Some(ref inline) = node.inline_style {
        style = style.merge(inline);
    }
    style
}

/// A stylesheet's selectors, parsed once, with the index that picks each
/// node's candidates. It owns them, so the renderer keeps one for as long as
/// its stylesheet stays the same instead of building a [`StyleResolver`] per
/// node. It has no match cache: the renderer keeps computed styles itself.
pub(crate) struct CompiledSelectors {
    pub(crate) selectors: Vec<(Selector, usize)>,
    index: SelectorIndex,
}

impl CompiledSelectors {
    pub(crate) fn new(stylesheet: &StyleSheet) -> Self {
        let selectors = parse_rule_selectors(stylesheet);
        let index = SelectorIndex::build(&selectors);
        Self { selectors, index }
    }

    /// The style `stylesheet` gives `node`, inheriting from `parent_style`
    /// when there is one. `stylesheet` must be the one these were built from.
    pub(crate) fn compute_style<'n, F>(
        &self,
        stylesheet: &StyleSheet,
        node: &DomNode,
        parent_style: Option<&Style>,
        get_node: F,
    ) -> Style
    where
        F: Fn(DomId) -> Option<&'n DomNode>,
    {
        let (matched, _) = match_rules(&self.selectors, &self.index, node, &get_node);
        let rules = matched
            .iter()
            .map(|&(_, rule_idx)| &stylesheet.rules[rule_idx]);
        cascade(stylesheet, rules, node, parent_style)
    }
}

/// Style resolver - matches selectors and computes styles
pub struct StyleResolver<'a> {
    /// Parsed stylesheet
    stylesheet: &'a StyleSheet,
    /// Parsed selectors for each rule
    pub selectors: Vec<(Selector, usize)>,
    /// Index for fast selector lookup
    index: SelectorIndex,
    /// Cache for matched rules (reduces selector matching overhead)
    match_cache: MatchCache,
}

impl<'a> StyleResolver<'a> {
    /// Create a new style resolver
    pub fn new(stylesheet: &'a StyleSheet) -> Self {
        let selectors = parse_rule_selectors(stylesheet);

        // Build the index for fast lookup
        let index = SelectorIndex::build(&selectors);

        // Create match cache with reasonable size (tunable based on typical DOM size)
        let match_cache = MatchCache::new(512);

        Self {
            stylesheet,
            selectors,
            index,
            match_cache,
        }
    }

    /// Create a style resolver with pre-parsed selectors (avoids reparsing)
    ///
    /// Takes a slice reference to avoid unnecessary cloning of the selector cache.
    /// The selectors are copied into the resolver's internal Vec for storage.
    pub fn with_cached_selectors(
        stylesheet: &'a StyleSheet,
        selectors: &[(Selector, usize)],
    ) -> Self {
        let selectors = selectors.to_vec();
        let index = SelectorIndex::build(&selectors);
        let match_cache = MatchCache::new(512);
        Self {
            stylesheet,
            selectors,
            index,
            match_cache,
        }
    }

    /// Clear the match cache
    ///
    /// Call this when the DOM structure changes (nodes added/removed) or when
    /// a node's element id, classes or widget type change. Node state
    /// (hover, focus, disabled, ...) needs no clearing: answers that depend on
    /// it are never cached.
    pub fn clear_cache(&mut self) {
        self.match_cache.clear();
    }

    /// Find all rules matching a node
    ///
    /// Uses the selector index to only check relevant selectors, reducing
    /// comparisons from O(all selectors) to O(relevant selectors).
    ///
    /// Results are cached by DomId for subsequent calls, reducing selector
    /// matching overhead for frequently-styled nodes.
    ///
    /// Note: a node is not cached when any selector that could match it reads
    /// node state or position (`:hover`, `:first-child`, `[disabled]`, ...),
    /// matching or not, since the answer can change without the DomId
    /// changing.
    pub fn match_node<F>(&mut self, node: &DomNode, get_node: F) -> Vec<MatchedRule<'_>>
    where
        F: Fn(DomId) -> Option<&'a DomNode>,
    {
        let node_id = node.id;

        // Check cache first (fast path)
        // Only use cache if we have an entry for this node
        if let Some(cached) = self.match_cache.get(node_id) {
            // Reconstruct MatchedRule structs from cached selector indices
            // O(k) where k = number of matched rules (usually small)
            return cached
                .selector_indices
                .iter()
                .map(|&idx| {
                    let (selector, rule_idx) = &self.selectors[idx];
                    let (a, b, c) = selector.specificity();
                    MatchedRule {
                        selector,
                        rule: &self.stylesheet.rules[*rule_idx],
                        specificity: Specificity::new(a, b, c, *rule_idx),
                    }
                })
                .collect();
        }

        // Cache miss - compute matched rules
        let (matched, dynamic) = match_rules(&self.selectors, &self.index, node, &get_node);

        // Only cache when no candidate reads node state or position: those
        // can change without the DomId changing, making cache entries invalid
        if !dynamic && !matched.is_empty() {
            let selector_indices: Vec<usize> = matched.iter().map(|(idx, _)| *idx).collect();
            self.match_cache
                .insert(node_id, CachedMatchedRules { selector_indices });
        }

        // Reconstruct MatchedRule structs for return
        matched
            .into_iter()
            .map(|(idx, rule_idx)| {
                let (selector, _) = &self.selectors[idx];
                let (a, b, c) = selector.specificity();
                MatchedRule {
                    selector,
                    rule: &self.stylesheet.rules[rule_idx],
                    specificity: Specificity::new(a, b, c, rule_idx),
                }
            })
            .collect()
    }

    /// Compute final style for a node (without inheritance)
    pub fn compute_style<F>(&mut self, node: &DomNode, get_node: F) -> Style
    where
        F: Fn(DomId) -> Option<&'a DomNode>,
    {
        let stylesheet = self.stylesheet;
        let matched = self.match_node(node, &get_node);
        cascade(stylesheet, matched.iter().map(|m| m.rule), node, None)
    }

    /// Compute final style for a node with inheritance from parent
    ///
    /// CSS inheritance works as follows:
    /// 1. Start with inherited values from parent (color, opacity, visible)
    /// 2. Apply matching CSS rules in specificity order
    /// 3. Apply inline styles last
    ///
    /// Non-inherited properties (display, padding, margin, etc.) reset to defaults.
    pub fn compute_style_with_parent<F>(
        &mut self,
        node: &DomNode,
        parent_style: Option<&Style>,
        get_node: F,
    ) -> Style
    where
        F: Fn(DomId) -> Option<&'a DomNode>,
    {
        let stylesheet = self.stylesheet;
        let matched = self.match_node(node, &get_node);
        cascade(
            stylesheet,
            matched.iter().map(|m| m.rule),
            node,
            parent_style,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rules(index: usize) -> CachedMatchedRules {
        CachedMatchedRules {
            selector_indices: vec![index],
        }
    }

    fn cached(cache: &mut MatchCache, id: u64) -> Option<Vec<usize>> {
        cache
            .get(DomId::new(id))
            .map(|rules| rules.selector_indices.clone())
    }

    #[test]
    fn a_full_match_cache_drops_the_entry_used_longest_ago() {
        let mut cache = MatchCache::new(2);
        cache.insert(DomId::new(1), rules(10));
        cache.insert(DomId::new(2), rules(20));
        // Reading 1 makes 2 the one used longest ago
        assert_eq!(cached(&mut cache, 1), Some(vec![10]));

        cache.insert(DomId::new(3), rules(30));
        assert_eq!(cached(&mut cache, 2), None);
        assert_eq!(cached(&mut cache, 1), Some(vec![10]));
        assert_eq!(cached(&mut cache, 3), Some(vec![30]));
        assert_eq!(cache.cache.len(), 2);
        assert_eq!(cache.lru_order.len(), 2);

        cache.clear();
        assert_eq!(cached(&mut cache, 1), None);
        assert!(cache.lru_order.is_empty());
    }

    #[test]
    fn only_state_and_position_make_a_selector_dynamic() {
        let dynamic =
            |css: &str| is_dynamic_selector(&crate::dom::selector::parse_selector(css).unwrap());
        for css in [
            "[disabled]",
            "Button [focus]",
            ":hover",
            ":first-child",
            ":not(:hover)",
        ] {
            assert!(dynamic(css), "{css} reads state or position");
        }
        for css in [
            "Button",
            ".primary",
            "#main",
            "[title=x]",
            ":empty",
            ":not(:empty)",
        ] {
            assert!(!dynamic(css), "{css} keeps its match while the DomId stays");
        }
    }
}
