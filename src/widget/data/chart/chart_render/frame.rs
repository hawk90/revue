//! Chart frame: title, background and the plot area left inside them

use super::axes::put_text_centered;
use crate::layout::Rect;
use crate::render::Cell;
use crate::style::Color;
use crate::widget::traits::RenderContext;

// ============================================================================
// Title Rendering
// ============================================================================

/// Render a centered title at the top of the area, cut with `…` when it
/// is wider than the area (#1681)
///
/// The `area` parameter uses **relative** coordinates (0,0 = widget top-left).
/// Returns the number of rows used (0 if no title, 1 if title rendered)
pub fn render_title(ctx: &mut RenderContext, area: Rect, title: Option<&str>, color: Color) -> u16 {
    let Some(title) = title else {
        return 0;
    };
    put_text_centered(ctx, title, (area.x, area.width), area.y, color);
    1
}

// ============================================================================
// Background Rendering
// ============================================================================

/// Fill area with background color
///
/// The `area` parameter uses **relative** coordinates.
pub fn fill_background(ctx: &mut RenderContext, area: Rect, color: Color) {
    for y in area.y..area.y + area.height {
        for x in area.x..area.x + area.width {
            let mut cell = Cell::new(' ');
            cell.bg = Some(color);
            ctx.set(x, y, cell);
        }
    }
}

// ============================================================================
// Chart Area Calculation
// ============================================================================

/// Calculate the chart area (excluding title, axes, legend)
///
/// The `area` parameter and returned Rect use **relative** coordinates.
pub fn calculate_chart_area(
    area: Rect,
    has_title: bool,
    y_label_width: u16,
    x_label_height: u16,
) -> Rect {
    let title_offset = if has_title { 1 } else { 0 };
    Rect {
        x: area.x + y_label_width,
        y: area.y + title_offset,
        width: area.width.saturating_sub(y_label_width + 1),
        height: area
            .height
            .saturating_sub(title_offset + x_label_height + 1),
    }
}
