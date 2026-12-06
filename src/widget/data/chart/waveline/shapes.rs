//! The wave in each style, one method per `WaveStyle`

use super::Waveline;
use crate::render::{Cell, Modifier};
use crate::widget::traits::RenderContext;

impl Waveline {
    /// Line and Smooth: one dot per column at the value's height
    pub(super) fn draw_line(
        &self,
        ctx: &mut RenderContext,
        data: &[f64],
        chart_y: u16,
        chart_height: u16,
    ) {
        let width = ctx.area.width as usize;

        for x in 0..width {
            // A column whose value is not finite draws nothing (#1719)
            let Some(val) = self.get_interpolated_value(data, x, width) else {
                continue;
            };
            let val = (val * self.amplitude).clamp(-1.0, 1.0);
            let y_ratio = self.height_ratio(val);
            let y = chart_y + ((1.0 - y_ratio) * (chart_height - 1) as f64) as u16;

            if y >= chart_y && y < chart_y + chart_height {
                let screen_x = x as u16;
                let mut cell = Cell::new('●');
                cell.bg = self.bg_color;
                cell.fg = Some(self.get_color(y_ratio));
                ctx.set(screen_x, y, cell);
            }
        }
    }

    /// Filled: each column from the value to the baseline
    pub(super) fn draw_filled(
        &self,
        ctx: &mut RenderContext,
        data: &[f64],
        chart_y: u16,
        chart_height: u16,
    ) {
        let width = ctx.area.width as usize;

        let baseline_row = ((1.0 - self.baseline) * (chart_height - 1) as f64) as u16;

        for x in 0..width {
            // A column whose value is not finite draws nothing (#1719)
            let Some(val) = self.get_interpolated_value(data, x, width) else {
                continue;
            };
            let val = (val * self.amplitude).clamp(-1.0, 1.0);
            let y_ratio = self.height_ratio(val);
            let y = ((1.0 - y_ratio) * (chart_height - 1) as f64) as u16;

            let screen_x = x as u16;

            let (start_y, end_y) = if y <= baseline_row {
                (y, baseline_row)
            } else {
                (baseline_row, y)
            };

            for dy in start_y..=end_y {
                if dy < chart_height {
                    let screen_y = chart_y + dy;
                    let ch = if dy == y { '█' } else { '▓' };
                    let ratio = 1.0 - dy as f64 / (chart_height - 1) as f64;
                    let mut cell = Cell::new(ch);
                    cell.bg = self.bg_color;
                    cell.fg = Some(self.get_color(ratio));
                    ctx.set(screen_x, screen_y, cell);
                }
            }
        }
    }

    /// Mirrored: each column's magnitude above and below the center
    pub(super) fn draw_mirrored(
        &self,
        ctx: &mut RenderContext,
        data: &[f64],
        chart_y: u16,
        chart_height: u16,
    ) {
        let width = ctx.area.width as usize;

        let center_y = chart_height / 2;

        for x in 0..width {
            // A column whose value is not finite draws nothing (#1719)
            let Some(val) = self.get_interpolated_value(data, x, width) else {
                continue;
            };
            let val = (val.abs() * self.amplitude).clamp(0.0, 1.0);
            let half_height = (val * center_y as f64) as u16;

            let screen_x = x as u16;

            // Draw upper half
            for dy in 0..=half_height {
                let screen_y = chart_y + center_y.saturating_sub(dy);
                if screen_y >= chart_y {
                    let intensity = 1.0 - dy as f64 / center_y as f64;
                    let ch = if dy == half_height { '▀' } else { '█' };
                    let mut cell = Cell::new(ch);
                    cell.bg = self.bg_color;
                    cell.fg = Some(self.get_color(0.5 + intensity * 0.5));
                    ctx.set(screen_x, screen_y, cell);
                }
            }

            // Draw lower half
            for dy in 0..=half_height {
                let screen_y = chart_y + center_y + dy;
                if screen_y < chart_y + chart_height {
                    let intensity = 1.0 - dy as f64 / center_y as f64;
                    let ch = if dy == half_height { '▄' } else { '█' };
                    let mut cell = Cell::new(ch);
                    cell.bg = self.bg_color;
                    cell.fg = Some(self.get_color(0.5 + intensity * 0.5));
                    ctx.set(screen_x, screen_y, cell);
                }
            }
        }
    }

    /// Bars: each column from the baseline to the value, with an eighth-block tip
    pub(super) fn draw_bars(
        &self,
        ctx: &mut RenderContext,
        data: &[f64],
        chart_y: u16,
        chart_height: u16,
    ) {
        let width = ctx.area.width as usize;

        let baseline_row = ((1.0 - self.baseline) * (chart_height - 1) as f64) as u16;
        let bar_chars = ['▁', '▂', '▃', '▄', '▅', '▆', '▇', '█'];

        for x in 0..width {
            // A column whose value is not finite draws nothing (#1719)
            let Some(val) = self.get_interpolated_value(data, x, width) else {
                continue;
            };
            let val = (val * self.amplitude).clamp(-1.0, 1.0);
            let y_ratio = self.height_ratio(val);
            // The value's position in rows from the top, and the row it
            // ends on: the tip row
            let position = (1.0 - y_ratio) * (chart_height - 1) as f64;
            let target_y = position as u16;
            // The tip glyph: the eighths of the tip row the bar covers, at
            // least one, from the bottom of the row up to the value for a
            // bar above the baseline, so a larger value never draws a
            // shorter bar (#1675). A bar that does not leave the baseline
            // row is the smallest glyph.
            let fract = position.fract();
            let tip = |covered: f64| {
                if target_y == baseline_row {
                    bar_chars[0]
                } else {
                    bar_chars[((covered * 8.0).round() as usize).clamp(1, 8) - 1]
                }
            };

            let screen_x = x as u16;

            if val >= 0.0 {
                for dy in target_y..=baseline_row {
                    if dy < chart_height {
                        let screen_y = chart_y + dy;
                        let ch = if dy == target_y {
                            tip(1.0 - fract)
                        } else {
                            '█'
                        };
                        let mut cell = Cell::new(ch);
                        cell.bg = self.bg_color;
                        cell.fg = Some(self.get_color(y_ratio));
                        ctx.set(screen_x, screen_y, cell);
                    }
                }
            } else {
                // The tip hangs from the top of its row: the eighths it
                // covers are drawn as the cell's background by the lower
                // block of the eighths it leaves, with fg and bg swapped
                let covered = if target_y == baseline_row {
                    1
                } else {
                    ((fract * 8.0).round() as usize).clamp(1, 8)
                };
                for dy in baseline_row..=target_y {
                    if dy < chart_height {
                        let screen_y = chart_y + dy;
                        let mut cell = if dy == target_y && covered < 8 {
                            let mut cell = Cell::new(bar_chars[8 - covered - 1]);
                            cell.modifier |= Modifier::REVERSE;
                            cell
                        } else {
                            Cell::new('█')
                        };
                        cell.bg = self.bg_color;
                        cell.fg = Some(self.get_color(y_ratio));
                        ctx.set(screen_x, screen_y, cell);
                    }
                }
            }
        }
    }

    /// Dots: one braille cell per column at the value's height
    pub(super) fn draw_dots(
        &self,
        ctx: &mut RenderContext,
        data: &[f64],
        chart_y: u16,
        chart_height: u16,
    ) {
        let width = ctx.area.width as usize;

        for x in 0..width {
            // A column whose value is not finite draws nothing (#1719)
            let Some(val) = self.get_interpolated_value(data, x, width) else {
                continue;
            };
            let val = (val * self.amplitude).clamp(-1.0, 1.0);
            let y_ratio = self.height_ratio(val);
            let y = chart_y + ((1.0 - y_ratio) * (chart_height - 1) as f64) as u16;

            if y >= chart_y && y < chart_y + chart_height {
                let screen_x = x as u16;
                let mut cell = Cell::new('⣿');
                cell.bg = self.bg_color;
                cell.fg = Some(self.get_color(y_ratio));
                ctx.set(screen_x, y, cell);
            }
        }
    }
}
