//! Arrow-key focus: the nearest widget in a direction

use super::{FocusManager, WidgetId};
use std::collections::HashSet;

/// Direction for 2D navigation
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Direction {
    /// Navigate upward
    Up,
    /// Navigate downward
    Down,
    /// Navigate left
    Left,
    /// Navigate right
    Right,
}

impl FocusManager {
    /// Move focus in a direction (arrow key navigation)
    pub fn move_focus(&mut self, direction: Direction) -> bool {
        let current_idx = match self.current {
            Some(idx) => idx,
            None => return false,
        };

        let current_pos = match self.widgets.get(current_idx).and_then(|w| w.position) {
            Some(pos) => pos,
            None => return false, // No position, can't do 2D nav
        };

        let ids = self.focusable_ids();
        // Convert to HashSet for O(1) lookup (prevents O(n²) complexity)
        let focusable_set: HashSet<WidgetId> = ids.iter().copied().collect();

        let current_id = self.widgets[current_idx].id;

        let candidates: Vec<_> = self
            .widgets
            .iter()
            .filter(|w| focusable_set.contains(&w.id)) // O(1) lookup now
            .filter(|w| w.id != current_id)
            .filter_map(|w| w.position.map(|p| (w.id, p)))
            .filter(|(_, pos)| match direction {
                Direction::Up => pos.1 < current_pos.1,
                Direction::Down => pos.1 > current_pos.1,
                Direction::Left => pos.0 < current_pos.0,
                Direction::Right => pos.0 > current_pos.0,
            })
            .collect();

        if candidates.is_empty() {
            return false;
        }

        // Find closest widget in that direction
        let closest = candidates.into_iter().min_by_key(|(_, pos)| {
            let dx = (pos.0 as i32 - current_pos.0 as i32).abs();
            let dy = (pos.1 as i32 - current_pos.1 as i32).abs();
            // Weight primary direction more
            match direction {
                Direction::Up | Direction::Down => dy * 2 + dx,
                Direction::Left | Direction::Right => dx * 2 + dy,
            }
        });

        if let Some((id, _)) = closest {
            self.focus(id);
            true
        } else {
            false
        }
    }
}
