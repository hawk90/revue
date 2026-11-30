//! Common rendering functions for chart widgets
//!
//! Shared rendering utilities for title, legend, grid, and axis labels.

// Allow dead code for utility functions that are not yet used but available for future use
#![allow(dead_code)]

mod axes;
mod fit;
mod frame;
mod labels;
mod legend;

pub(crate) use crate::widget::data::chart::chart_common::plot::y_label_column;
#[allow(deprecated)] // kept re-exported until 4.0 so users see the warning (#1634)
pub use axes::render_y_axis_labels;
pub use axes::{render_axis_title, render_grid, render_x_axis_labels};
pub(crate) use axes::{
    render_chart_x_labels, render_chart_y_labels, render_grid_lines, render_x_tick_labels,
    y_axis_label_columns,
};
pub(crate) use fit::fit_items;
pub use frame::{calculate_chart_area, fill_background, render_title};
pub(crate) use labels::put_label;
pub use legend::{calculate_legend_position, render_horizontal_legend, render_legend, LegendItem};
pub(crate) use legend::{legend_box, render_legend_in};
