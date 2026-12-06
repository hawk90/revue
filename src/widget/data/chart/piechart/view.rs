//! Pie chart `View`: background, title, pie size, then the slices, labels and legend

use super::labels::PieFrame;
use super::PieChart;
use crate::layout::Rect;
use crate::style::Color;
use crate::widget::data::chart::chart_render::{
    legend_box, render_legend_in, render_title, LegendItem,
};
use crate::widget::traits::{RenderContext, View};

impl View for PieChart {
    crate::impl_view_meta!("PieChart");

    fn render(&self, ctx: &mut RenderContext) {
        let area = ctx.area;

        if area.width < 3 || area.height < 3 {
            return;
        }

        // The title, labels and legend names are ordinary text; the slice
        // colors carry the data
        let chrome = ctx.css_color(Color::WHITE);

        // Use relative area (0,0 origin) for shared functions that use ctx.set()
        let rel_area = Rect::new(0, 0, area.width, area.height);

        // The background is the whole box's, so the glyphs drawn on it
        // keep it (#990)
        if let Some(bg) = self.bg_color {
            ctx.fill_box_background(bg);
        }

        // Draw title using shared function
        let title_offset = render_title(ctx, rel_area, self.title.as_deref(), chrome);

        let legend_items: Vec<LegendItem<'_>> = self
            .slices
            .iter()
            .enumerate()
            .map(|(i, s)| LegendItem {
                label: &s.label,
                color: self.slice_color(i),
            })
            .collect();
        let legend_box = legend_box(rel_area, &self.legend, &legend_items);

        // The pie and its labels below the title, beside the legend when
        // it would cover the pie (#1689, #1704)
        let chart_area = Rect::new(
            0,
            title_offset,
            area.width,
            area.height.saturating_sub(title_offset),
        );
        let (frame, texts) = self.place_pie(chart_area, legend_box);

        // Render pie
        self.render_pie(ctx, frame.center.0, frame.center.1, frame.radius);

        // Render labels, clear of the legend drawn over them
        self.render_labels(ctx, &texts, frame, legend_box, chrome);

        // Render legend using shared function
        render_legend_in(ctx, rel_area, &self.legend, &legend_items, chrome);
    }
}

impl PieChart {
    /// The pie and its labels centered in `region` (relative), as large as
    /// its rows and columns allow and shrunk so the labels fit in it
    /// (#1689); with the label texts
    fn frame_in(&self, region: Rect) -> (PieFrame, Vec<String>) {
        let radius = region.height.min(region.width / 2).saturating_sub(2).max(1);
        let frame = PieFrame {
            center: (region.x + region.width / 2, region.y + region.height / 2),
            radius,
            top: region.y,
        };
        let texts = self.label_texts(region.width);
        let radius = self.radius_for_labels(&texts, frame, region);
        (PieFrame { radius, ..frame }, texts)
    }

    /// Where the pie goes in `area` (relative, below the title) with the
    /// legend box `legend` drawn over it (#1704): in the whole area when
    /// the legend covers none of it; else in the part of the area left,
    /// right, above or below the legend that holds the largest pie (the
    /// first of those on a tie), the pie and its labels sized inside it;
    /// in the whole area under the legend when no pie of radius 1 fits
    /// beside it
    fn place_pie(&self, area: Rect, legend: Option<Rect>) -> (PieFrame, Vec<String>) {
        let whole = self.frame_in(area);
        let Some(legend) = legend else {
            return whole;
        };
        if !self.pie_touches(whole.0, legend) {
            return whole;
        }
        let right = area.x.saturating_add(area.width);
        let bottom = area.y.saturating_add(area.height);
        let legend_right = legend.x.saturating_add(legend.width).min(right);
        let legend_bottom = legend.y.saturating_add(legend.height).min(bottom);
        let sides = [
            Rect::new(area.x, area.y, legend.x.saturating_sub(area.x), area.height),
            Rect::new(
                legend_right,
                area.y,
                right.saturating_sub(legend_right),
                area.height,
            ),
            Rect::new(area.x, area.y, area.width, legend.y.saturating_sub(area.y)),
            Rect::new(
                area.x,
                legend_bottom.max(area.y),
                area.width,
                bottom.saturating_sub(legend_bottom.max(area.y)),
            ),
        ];
        let mut best: Option<(PieFrame, Vec<String>)> = None;
        for side in sides {
            if side.width == 0 || side.height == 0 {
                continue;
            }
            // Shrunk until the exploded slice fits too
            let (mut frame, texts) = self.frame_in(side);
            while frame.radius > 1 && !self.pie_within(frame, side) {
                frame.radius -= 1;
            }
            if !self.pie_within(frame, side) {
                continue;
            }
            if best.as_ref().is_none_or(|(b, _)| frame.radius > b.radius) {
                best = Some((frame, texts));
            }
        }
        best.unwrap_or(whole)
    }

    /// The disks the pie of `frame` is drawn in: its own, and the one its
    /// exploded slice is moved to (the offset `render_pie` draws it at)
    fn disks(&self, frame: PieFrame) -> Vec<(i32, i32)> {
        let (cx, cy) = (i32::from(frame.center.0), i32::from(frame.center.1));
        let mut disks = vec![(cx, cy)];
        if let Some(i) = self.explode {
            if let Some(&angle) = self.label_angles().get(i) {
                let (ox, oy) = self.explode_offset(i, angle, frame.radius);
                disks.push((cx + ox as i32, cy + oy as i32));
            }
        }
        disks
    }

    /// Whether the pie of `frame`, its exploded slice's disk included, lies
    /// inside `area`: `radius` columns and half as many rows from each
    /// disk's center
    fn pie_within(&self, frame: PieFrame, area: Rect) -> bool {
        let (h, v) = (i32::from(frame.radius), i32::from(frame.radius / 2));
        let (x, y) = (i32::from(area.x), i32::from(area.y));
        let (right, bottom) = (x + i32::from(area.width), y + i32::from(area.height));
        self.disks(frame)
            .into_iter()
            .all(|(cx, cy)| cx - h >= x && cx + h < right && cy - v >= y && cy + v < bottom)
    }

    /// Whether any cell of `legend` is on the pie of `frame` (either disk)
    fn pie_touches(&self, frame: PieFrame, legend: Rect) -> bool {
        let r = i32::from(frame.radius);
        let v = r / 2;
        self.disks(frame).into_iter().any(|(cx, cy)| {
            // Only the legend's cells within the disk's reach
            let columns = i32::from(legend.x).max(cx - r)
                ..(i32::from(legend.x) + i32::from(legend.width)).min(cx + r + 1);
            let rows = i32::from(legend.y).max(cy - v)
                ..(i32::from(legend.y) + i32::from(legend.height)).min(cy + v + 1);
            rows.into_iter().any(|y| {
                columns.clone().any(|x| {
                    // Rows count twice, as the pie is drawn
                    let (dx, dy) = (f64::from(x - cx), f64::from(y - cy) * 2.0);
                    dx.hypot(dy) <= f64::from(r)
                })
            })
        })
    }
}
