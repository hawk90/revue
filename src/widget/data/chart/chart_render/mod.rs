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
mod spread;

#[allow(deprecated)] // kept re-exported until 4.0 so users see the warning (#1634)
pub use axes::render_y_axis_labels;
pub(crate) use axes::{
    put_text_centered, render_chart_x_labels, render_chart_y_labels, render_grid_lines,
    render_value_x_labels, x_axis_points, y_axis_label_columns, y_axis_ticks,
};
pub use axes::{render_axis_title, render_grid, render_x_axis_labels};
pub(crate) use fit::fit_items;
pub use frame::{calculate_chart_area, fill_background, render_title};
pub(crate) use labels::{
    draw_x_labels, fit_column, fit_x_labels, format_axis, put_label, put_x_labels, thin_points,
    widest_label,
};
pub use legend::{
    calculate_legend_position, render_horizontal_legend, render_horizontal_legend_in,
    render_legend, LegendItem,
};
pub(crate) use legend::{legend_box, render_legend_in};
pub(crate) use spread::{place_in_room, spread_names, spread_room, RowSpan};
