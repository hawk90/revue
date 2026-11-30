//! DataGrid filtering

use crate::widget::data::datagrid::DataGrid;

impl DataGrid {
    /// Set filter (cancels any active edit)
    ///
    /// The selected row stays selected when it still matches; otherwise the
    /// first row is selected.
    pub fn set_filter(&mut self, filter: impl Into<String>) {
        // Cancel any active edit before filtering (row visibility will change)
        if self.is_editing() {
            self.cancel_edit();
        }
        // The selection stays on its row while the row still matches (#975,
        // #1604); it goes to the first row only when the row is filtered out
        let selected = self.filtered_cache.get(self.selected_row).copied();
        self.filter = filter.into().to_lowercase();
        self.recompute_cache();
        match selected.and_then(|row| self.filtered_cache.iter().position(|&r| r == row)) {
            Some(pos) => {
                self.selected_row = pos;
                self.ensure_visible();
            }
            None => {
                self.selected_row = 0;
                self.scroll_row = 0;
            }
        }
    }

    /// Compute filtered row indices (internal)
    pub(in crate::widget::data::datagrid) fn compute_filtered_indices(&self) -> Vec<usize> {
        if self.filter.is_empty() {
            (0..self.rows.len()).collect()
        } else {
            self.rows
                .iter()
                .enumerate()
                .filter(|(_, row)| match self.filter_column {
                    Some(col_idx) => {
                        if let Some(col) = self.columns.get(col_idx).filter(|c| c.filterable) {
                            row.get(&col.key)
                                .map(|v| v.to_lowercase().contains(&self.filter))
                                .unwrap_or(false)
                        } else {
                            false
                        }
                    }
                    None => row.data.iter().any(|(k, v)| {
                        let filterable = self
                            .columns
                            .iter()
                            .find(|c| &c.key == k)
                            .is_none_or(|c| c.filterable);
                        filterable && v.to_lowercase().contains(&self.filter)
                    }),
                })
                .map(|(i, _)| i)
                .collect()
        }
    }
}
