//! Drop targets

use super::{DragData, DragId};
use crate::layout::Rect;

/// A registered drop target
#[derive(Debug, Clone)]
pub struct DropTarget {
    /// Target identifier
    pub id: DragId,
    /// Target bounds
    pub bounds: Rect,
    /// Accepted data types
    pub accepts: Vec<&'static str>,
    /// Is currently hovered
    pub hovered: bool,
}

impl DropTarget {
    /// Create a new drop target
    pub fn new(id: DragId, bounds: Rect) -> Self {
        Self {
            id,
            bounds,
            accepts: Vec::new(),
            hovered: false,
        }
    }

    /// Set accepted data types
    pub fn accepts(mut self, types: &[&'static str]) -> Self {
        self.accepts = types.to_vec();
        self
    }

    /// Accept all types
    pub fn accepts_all(mut self) -> Self {
        self.accepts.clear();
        self
    }

    /// Check if this target can accept data
    pub fn can_accept(&self, data: &DragData) -> bool {
        self.accepts.is_empty() || self.accepts.contains(&data.type_id)
    }

    /// Check if a point is within bounds
    pub fn contains(&self, x: u16, y: u16) -> bool {
        self.bounds.contains(x, y)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // =========================================================================
    // DropTarget tests
    // =========================================================================

    #[test]
    fn test_drop_target_new() {
        let rect = Rect::new(0, 0, 100, 100);
        let target = DropTarget::new(1, rect);
        assert_eq!(target.id, 1);
        assert!(target.accepts.is_empty());
        assert!(!target.hovered);
    }

    #[test]
    fn accepts_all_drops_the_types_set_before() {
        let rect = Rect::new(0, 0, 100, 100);
        let target = DropTarget::new(1, rect).accepts(&["text"]).accepts_all();
        assert!(target.can_accept(&DragData::new("other", 42)));
    }
}
