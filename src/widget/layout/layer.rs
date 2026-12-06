//! Layer container for overlapping widgets
//!
//! Layers allow multiple widgets to be rendered in the same area,
//! with later children appearing on top of earlier ones.

use crate::layout::Rect;
use crate::widget::traits::{RenderContext, View, WidgetProps};
use crate::{impl_props_builders, impl_styled_view};

/// Wrapper holding a child view with its z-index for render ordering
struct LayerChild {
    child: Box<dyn View>,
    z_index: i16,
}

/// A container that renders children in overlapping layers
///
/// Children are rendered in order, with later children appearing
/// on top of earlier ones. This is useful for:
/// - Modal dialogs
/// - Tooltips
/// - Gantt chart overlays
/// - Any UI where elements need to overlap
///
/// Z-index can be set per child to control stacking order.
/// Children with higher z-index render on top. Children with
/// equal z-index maintain insertion order.
///
/// # Example
///
/// ```rust
/// use revue::prelude::*;
///
/// let layered = Layers::new()
///     .child(Text::new("background"))          // z=0, bottom
///     .child_z(Text::new("bars"), 1)           // z=1, middle
///     .child_z(Text::new("tip"), 10);          // z=10, top
/// assert_eq!(layered.len(), 3);
/// # let mut buffer = revue::render::Buffer::new(10, 1);
/// # layered.render(&mut RenderContext::new(&mut buffer, Rect::new(0, 0, 10, 1)));
/// # let row: String = (0..10).map(|x| buffer.get(x, 0).unwrap().symbol).collect();
/// # assert_eq!(row, "tipsground", "each layer draws over the ones below");
/// ```
pub struct Layers {
    children: Vec<LayerChild>,
    /// Minimum width constraint (0 = no constraint)
    min_width: u16,
    /// Minimum height constraint (0 = no constraint)
    min_height: u16,
    /// Maximum width constraint (0 = no constraint)
    max_width: u16,
    /// Maximum height constraint (0 = no constraint)
    max_height: u16,
    /// CSS styling properties (id, classes)
    props: WidgetProps,
}

impl Layers {
    /// Create a new empty layer container
    pub fn new() -> Self {
        Self {
            children: Vec::new(),
            min_width: 0,
            min_height: 0,
            max_width: 0,
            max_height: 0,
            props: WidgetProps::new(),
        }
    }

    /// Add a child to the layer stack with default z-index (0)
    ///
    /// Children added later will render on top of earlier children
    /// when z-index values are equal.
    pub fn child<V: View + 'static>(mut self, child: V) -> Self {
        self.children.push(LayerChild {
            child: Box::new(child),
            z_index: 0,
        });
        self
    }

    /// Add a child with an explicit z-index
    ///
    /// Higher z-index values render on top. Children with equal
    /// z-index maintain insertion order (stable sort).
    pub fn child_z<V: View + 'static>(mut self, child: V, z_index: i16) -> Self {
        self.children.push(LayerChild {
            child: Box::new(child),
            z_index,
        });
        self
    }

    /// Add multiple children at once (all with default z-index 0)
    pub fn children<I, V>(mut self, children: I) -> Self
    where
        I: IntoIterator<Item = V>,
        V: View + 'static,
    {
        for child in children {
            self.children.push(LayerChild {
                child: Box::new(child),
                z_index: 0,
            });
        }
        self
    }

    /// Get the number of layers
    pub fn len(&self) -> usize {
        self.children.len()
    }

    /// Check if empty
    pub fn is_empty(&self) -> bool {
        self.children.is_empty()
    }

    /// Set minimum width constraint
    pub fn min_width(mut self, width: u16) -> Self {
        self.min_width = width;
        self
    }

    /// Set minimum height constraint
    pub fn min_height(mut self, height: u16) -> Self {
        self.min_height = height;
        self
    }

    /// Set maximum width constraint (0 = no limit)
    pub fn max_width(mut self, width: u16) -> Self {
        self.max_width = width;
        self
    }

    /// Set maximum height constraint (0 = no limit)
    pub fn max_height(mut self, height: u16) -> Self {
        self.max_height = height;
        self
    }

    /// Set both min width and height
    pub fn min_size(self, width: u16, height: u16) -> Self {
        self.min_width(width).min_height(height)
    }

    /// Set both max width and height (0 = no limit)
    pub fn max_size(self, width: u16, height: u16) -> Self {
        self.max_width(width).max_height(height)
    }

    /// Set all size constraints at once
    pub fn constrain(self, min_w: u16, min_h: u16, max_w: u16, max_h: u16) -> Self {
        self.min_width(min_w)
            .min_height(min_h)
            .max_width(max_w)
            .max_height(max_h)
    }

    /// Apply size constraints to the available area
    fn apply_constraints(&self, area: Rect) -> Rect {
        let eff_max_w = if self.max_width > 0 {
            self.max_width.max(self.min_width)
        } else {
            u16::MAX
        };
        let eff_max_h = if self.max_height > 0 {
            self.max_height.max(self.min_height)
        } else {
            u16::MAX
        };
        let width = area.width.clamp(self.min_width, eff_max_w);
        let height = area.height.clamp(self.min_height, eff_max_h);

        Rect::new(area.x, area.y, width, height)
    }
}

impl Default for Layers {
    fn default() -> Self {
        Self::new()
    }
}

impl View for Layers {
    /// Its own bounds, which `render` puts back.
    fn held_size(&self) -> (u16, u16) {
        (self.min_width, self.min_height)
    }

    crate::impl_view_meta!("Layers");

    fn render(&self, ctx: &mut RenderContext) {
        if self.children.is_empty() {
            return;
        }

        let area = self.apply_constraints(ctx.area);

        // Build render order: sort by z-index (stable to preserve insertion order for ties)
        let mut order: Vec<usize> = (0..self.children.len()).collect();
        order.sort_by_key(|&i| self.children[i].z_index);

        // Render each child in z-index order, skipping unchanged children.
        //
        // Through `render_child`, not `child.render(ctx)`: the latter paints
        // correctly and leaves the child out of the DOM, so no rule can select
        // it and the hit test cannot find it. Both passes apply the same
        // `needs_render` predicate, so they agree on which children exist.
        for &idx in &order {
            if self.children[idx].child.needs_render() {
                ctx.render_child(self.children[idx].child.as_ref(), area);
            }
        }
    }
}

impl_styled_view!(Layers);
impl_props_builders!(Layers);

/// Create a layer container
pub fn layers() -> Layers {
    Layers::new()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::render::Buffer;
    use crate::widget::Text;

    #[test]
    fn test_layers_new_empty() {
        let l = Layers::new();
        assert!(l.is_empty());
        assert_eq!(l.len(), 0);
    }

    #[test]
    fn test_layers_add_children() {
        let l = Layers::new()
            .child(Text::new("Bottom"))
            .child(Text::new("Top"));
        assert_eq!(l.len(), 2);
    }

    #[test]
    fn test_layers_add_with_z_index() {
        let l = Layers::new()
            .child_z(Text::new("Low"), -1)
            .child(Text::new("Default"))
            .child_z(Text::new("High"), 10);
        assert_eq!(l.len(), 3);
        assert_eq!(l.children[0].z_index, -1);
        assert_eq!(l.children[1].z_index, 0);
        assert_eq!(l.children[2].z_index, 10);
    }

    #[test]
    fn test_layers_render_order() {
        // Later z-index should overwrite earlier content
        let mut buf = Buffer::new(10, 3);
        let area = Rect::new(0, 0, 10, 3);
        let mut ctx = RenderContext::new(&mut buf, area);

        let l = Layers::new()
            .child_z(Text::new("AAAA"), 0)
            .child_z(Text::new("BB"), 1); // Higher z, renders last, overwrites
        l.render(&mut ctx);

        // "BB" should overwrite first 2 chars of "AAAA"
        assert_eq!(buf.get(0, 0).unwrap().symbol, 'B');
        assert_eq!(buf.get(1, 0).unwrap().symbol, 'B');
        assert_eq!(buf.get(2, 0).unwrap().symbol, 'A');
        assert_eq!(buf.get(3, 0).unwrap().symbol, 'A');
    }

    #[test]
    fn test_layers_render_empty_no_panic() {
        let mut buf = Buffer::new(10, 5);
        let area = Rect::new(0, 0, 10, 5);
        let mut ctx = RenderContext::new(&mut buf, area);
        let l = Layers::new();
        l.render(&mut ctx);
    }

    #[test]
    fn test_layers_default() {
        let l = Layers::default();
        assert!(l.is_empty());
    }

    #[test]
    fn test_layers_helper_fn() {
        let l = layers().child(Text::new("X"));
        assert_eq!(l.len(), 1);
    }
}
