//! Profiler core implementation

use super::super::helpers::draw_text_overlay_clipped;
use super::super::DevToolsConfig;
use super::types::{ComponentStats, Frame, ProfilerView, RenderEvent};
use crate::layout::Rect;
use crate::render::Buffer;
use crate::style::Color;
use crate::utils::unicode::{display_width, display_width_u16};
use crate::utils::{pad_to_width, truncate_with_ellipsis};
use std::collections::HashMap;
use std::time::{Duration, Instant};

/// Performance profiler for tracking render performance
pub struct Profiler {
    recording: bool,
    /// Recorded frames
    frames: Vec<Frame>,
    /// Current frame (while recording)
    current_frame: Option<Frame>,
    /// Component statistics
    stats: HashMap<String, ComponentStats>,
    frame_counter: u64,
    /// Recording start time
    recording_start: Option<Instant>,
    /// Current view mode
    view: ProfilerView,
    /// Selected frame index (for timeline)
    selected_frame: Option<usize>,
    scroll_offset: usize,
}

impl Profiler {
    /// Create a new profiler
    pub fn new() -> Self {
        Self {
            recording: false,
            frames: Vec::new(),
            current_frame: None,
            stats: HashMap::new(),
            frame_counter: 0,
            recording_start: None,
            view: ProfilerView::default(),
            selected_frame: None,
            scroll_offset: 0,
        }
    }

    /// Start recording
    pub fn start_recording(&mut self) {
        self.recording = true;
        self.recording_start = Some(Instant::now());
        self.frames.clear();
        self.stats.clear();
        self.frame_counter = 0;
        self.start_frame();
    }

    /// Stop recording
    pub fn stop_recording(&mut self) {
        self.end_frame();
        self.recording = false;
        self.recording_start = None;
    }

    /// Check if recording
    pub fn is_recording(&self) -> bool {
        self.recording
    }

    /// Toggle recording
    pub fn toggle_recording(&mut self) {
        if self.recording {
            self.stop_recording();
        } else {
            self.start_recording();
        }
    }

    /// Start a new frame
    ///
    /// A frame still open is ended first, so its events stay recorded. An
    /// open frame with no events yet (such as the one [`start_recording`]
    /// opens) starts over instead, keeping its number: calling `start_frame`
    /// right after `start_recording` does not add an empty frame.
    ///
    /// [`start_recording`]: Self::start_recording
    pub fn start_frame(&mut self) {
        if !self.recording {
            return;
        }
        match &mut self.current_frame {
            Some(frame) if frame.events.is_empty() => *frame = Frame::new(frame.number),
            _ => {
                self.end_frame();
                self.frame_counter += 1;
                self.current_frame = Some(Frame::new(self.frame_counter));
            }
        }
    }

    /// End the current frame
    pub fn end_frame(&mut self) {
        if let Some(mut frame) = self.current_frame.take() {
            frame.end();
            self.frames.push(frame);
        }
    }

    /// Record a render event
    pub fn record_render(&mut self, event: RenderEvent) {
        let stats = self
            .stats
            .entry(event.component.clone())
            .or_insert_with(|| ComponentStats::new(&event.component));
        stats.record(event.duration, event.reason);

        if let Some(frame) = &mut self.current_frame {
            frame.add_event(event);
        }
    }

    /// Get frame count
    pub fn frame_count(&self) -> usize {
        self.frames.len()
    }

    /// Time since recording started (zero when not recording)
    pub fn recording_duration(&self) -> Duration {
        self.recording_start
            .map(|start| start.elapsed())
            .unwrap_or(Duration::ZERO)
    }

    /// Get average frame time
    pub fn avg_frame_time(&self) -> Duration {
        if self.frames.is_empty() {
            return Duration::ZERO;
        }
        let total: Duration = self.frames.iter().map(|f| f.duration).sum();
        total / self.frames.len() as u32
    }

    /// Get stats sorted by total time
    pub fn stats_by_time(&self) -> Vec<&ComponentStats> {
        let mut stats: Vec<_> = self.stats.values().collect();
        stats.sort_by_key(|b| std::cmp::Reverse(b.total_time));
        stats
    }

    /// Get stats sorted by render count
    pub fn stats_by_count(&self) -> Vec<&ComponentStats> {
        let mut stats: Vec<_> = self.stats.values().collect();
        stats.sort_by_key(|b| std::cmp::Reverse(b.render_count));
        stats
    }

    /// Get current view
    pub fn view(&self) -> ProfilerView {
        self.view
    }

    /// Set view
    pub fn set_view(&mut self, view: ProfilerView) {
        self.view = view;
        self.scroll_offset = 0;
    }

    /// Next view
    pub fn next_view(&mut self) {
        self.view = self.view.next();
        self.scroll_offset = 0;
    }

    /// Select a frame
    pub fn select_frame(&mut self, index: Option<usize>) {
        self.selected_frame = index;
    }

    /// Scroll up
    pub fn scroll_up(&mut self) {
        self.scroll_offset = self.scroll_offset.saturating_sub(1);
    }

    /// Scroll down
    pub fn scroll_down(&mut self) {
        self.scroll_offset += 1;
    }

    /// Clear all data
    pub fn clear(&mut self) {
        self.frames.clear();
        self.stats.clear();
        self.current_frame = None;
        self.frame_counter = 0;
        self.selected_frame = None;
        self.scroll_offset = 0;
    }

    /// Render profiler content
    pub fn render_content(&self, buffer: &mut Buffer, area: Rect, config: &DevToolsConfig) {
        match self.view {
            ProfilerView::Flamegraph => self.render_flamegraph(buffer, area, config),
            ProfilerView::Timeline => self.render_timeline(buffer, area, config),
            ProfilerView::Ranked => self.render_ranked(buffer, area, config),
            ProfilerView::Counts => self.render_counts(buffer, area, config),
        }
    }

    fn render_flamegraph(&self, buffer: &mut Buffer, area: Rect, config: &DevToolsConfig) {
        if self.frames.is_empty() {
            self.render_empty(
                buffer,
                area,
                config,
                "No data. Call start_recording() to record.",
            );
            return;
        }

        // Header: the average goes first, then the frame count (#1722)
        let frames = format!("Flamegraph - {} frames", self.frames.len());
        let header = first_fit(
            [
                format!(
                    "{frames}, avg {:.2}ms/frame",
                    self.avg_frame_time().as_secs_f64() * 1000.0
                ),
                frames,
            ],
            "Flamegraph",
            area.width,
        );
        self.render_text(buffer, area, area.x, area.y, &header, config.fg_color);

        let frame = self
            .selected_frame
            .and_then(|i| self.frames.get(i))
            .or_else(|| self.frames.last());

        if let Some(frame) = frame {
            let content_y = area.y.saturating_add(2);
            let content_height = area.height.saturating_sub(3);

            // Group events by depth for flamegraph rows
            let max_depth = frame.events.iter().map(|e| e.depth).max().unwrap_or(0);
            let row_height = if max_depth > 0 {
                (content_height as usize / (max_depth + 1)).max(1)
            } else {
                content_height as usize
            };

            for event in &frame.events {
                let row = u16::try_from(event.depth * row_height).unwrap_or(u16::MAX);
                let y = content_y.saturating_add(row);
                if y >= area.y.saturating_add(area.height) {
                    continue;
                }

                let total_time = frame.total_render_time().as_nanos() as f64;
                let event_time = event.duration.as_nanos() as f64;
                let width = if total_time > 0.0 {
                    ((event_time / total_time) * area.width as f64) as u16
                } else {
                    1
                };
                let width = width.max(1).min(area.width);

                let color = event.reason.color();
                for x in area.x..area.x.saturating_add(width) {
                    if let Some(cell) = buffer.get_mut(x, y) {
                        cell.bg = Some(color);
                    }
                }

                // Draw label: the name cut with `…` before its time, or
                // the name alone when no part of it fits before the time
                let label = name_then(
                    &event.component,
                    &format!(" ({:.2}ms)", event.duration.as_secs_f64() * 1000.0),
                    area.width,
                );
                self.render_text(buffer, area, area.x, y, &label, config.bg_color);
            }
        }
    }

    fn render_timeline(&self, buffer: &mut Buffer, area: Rect, config: &DevToolsConfig) {
        if self.frames.is_empty() {
            self.render_empty(
                buffer,
                area,
                config,
                "No data. Call start_recording() to record.",
            );
            return;
        }

        // Header
        let header = first_fit(
            [format!("Timeline - {} frames", self.frames.len())],
            "Timeline",
            area.width,
        );
        self.render_text(buffer, area, area.x, area.y, &header, config.fg_color);

        let content_y = area.y.saturating_add(2);
        let content_height = area.height.saturating_sub(3) as usize;

        // Find max frame time for scaling
        let max_time = self
            .frames
            .iter()
            .map(|f| f.duration)
            .max()
            .unwrap_or(Duration::from_millis(16));

        // Draw timeline bars
        let visible_frames = area.width as usize;
        let start_frame = self
            .scroll_offset
            .min(self.frames.len().saturating_sub(visible_frames));

        for (i, frame) in self
            .frames
            .iter()
            .skip(start_frame)
            .take(visible_frames)
            .enumerate()
        {
            let x = area.x.saturating_add(i as u16);
            let height = ((frame.duration.as_nanos() as f64 / max_time.as_nanos() as f64)
                * content_height as f64) as u16;
            let height = height.max(1);

            let bar_y = content_y.saturating_add((content_height as u16).saturating_sub(height));

            // Color based on frame time (green = fast, red = slow)
            let color = if frame.duration < Duration::from_millis(8) {
                Color::rgb(100, 200, 100) // Green - very fast
            } else if frame.duration < Duration::from_millis(16) {
                Color::rgb(200, 200, 100) // Yellow - 60fps
            } else if frame.duration < Duration::from_millis(33) {
                Color::rgb(220, 150, 100) // Orange - 30fps
            } else {
                Color::rgb(220, 100, 100) // Red - slow
            };

            for y in bar_y..content_y.saturating_add(content_height as u16) {
                if let Some(cell) = buffer.get_mut(x, y) {
                    cell.bg = Some(color);
                    cell.symbol = ' ';
                }
            }

            // Highlight selected frame
            if self.selected_frame == Some(start_frame + i) {
                if let Some(cell) = buffer.get_mut(x, bar_y) {
                    cell.symbol = '▼';
                    cell.fg = Some(config.accent_color);
                }
            }
        }

        // Show frame info at bottom
        if let Some(idx) = self.selected_frame {
            if let Some(frame) = self.frames.get(idx) {
                // The render count goes first, then the time, then the
                // frame number is a lone `…` (#1722)
                let time = format!(
                    "Frame {}: {:.2}ms",
                    frame.number,
                    frame.duration.as_secs_f64() * 1000.0
                );
                let info = first_fit(
                    [
                        format!("{time}, {} renders", frame.event_count()),
                        time,
                        format!("Frame {}", frame.number),
                    ],
                    "…",
                    area.width,
                );
                self.render_text(
                    buffer,
                    area,
                    area.x,
                    area.y.saturating_add(area.height).saturating_sub(1),
                    &info,
                    config.accent_color,
                );
            }
        }
    }

    fn render_ranked(&self, buffer: &mut Buffer, area: Rect, config: &DevToolsConfig) {
        if self.stats.is_empty() {
            self.render_empty(
                buffer,
                area,
                config,
                "No data. Call start_recording() to record.",
            );
            return;
        }

        // Header
        let header = "Ranked by Total Time";
        self.render_text(buffer, area, area.x, area.y, header, config.fg_color);

        let content_y = area.y.saturating_add(2);
        let content_height = area.height.saturating_sub(3) as usize;

        let stats = self.stats_by_time();

        // Each number column is as wide as its widest value over every row
        // (at least 6 for the times and 4 for the count), so no row shifts.
        // The fields that do not fit before the reason indicator (the last
        // 2 columns) are dropped whole, renders first, then avg, then total,
        // so no number is ever cut (#1659, #1713).
        let ms = |d: Duration| format!("{:.2}", d.as_secs_f64() * 1000.0);
        let widest = |f: &dyn Fn(&ComponentStats) -> usize, min: usize| {
            stats.iter().map(|s| f(s)).max().unwrap_or(0).max(min)
        };
        let total_width = widest(&|s| ms(s.total_time).len(), 6);
        let avg_width = widest(&|s| ms(s.avg_time).len(), 6);
        let count_width = widest(&|s| crate::utils::number_fit::digits(s.render_count), 4);
        let room = usize::from(area.width).saturating_sub(2);
        // The name column, 20 columns or the room left (#1722)
        let name_width = room.min(20);
        // The name, then each field with its separator, in priority order
        let mut used = 20;
        let shown = [
            1 + total_width + "ms total".len(),
            2 + avg_width + "ms avg".len(),
            2 + count_width + " renders".len(),
        ]
        .into_iter()
        .take_while(|field| {
            used += field;
            used <= room
        })
        .count();

        for (i, stat) in stats
            .iter()
            .skip(self.scroll_offset)
            .take(content_height)
            .enumerate()
        {
            let y = content_y.saturating_add(i as u16);

            // Component name, cut with `…` to its column
            let mut line =
                pad_to_width(&truncate_with_ellipsis(&stat.name, name_width), name_width);
            if shown > 0 {
                line += &format!(" {:>total_width$}ms total", ms(stat.total_time));
            }
            if shown > 1 {
                line += &format!("  {:>avg_width$}ms avg", ms(stat.avg_time));
            }
            if shown > 2 {
                line += &format!("  {:>count_width$} renders", stat.render_count);
            }

            self.render_text(buffer, area, area.x, y, &line, config.fg_color);

            // Color indicator for render reason
            if let Some(cell) =
                buffer.get_mut(area.x.saturating_add(area.width.saturating_sub(2)), y)
            {
                cell.bg = Some(stat.last_reason.color());
            }
        }
    }

    fn render_counts(&self, buffer: &mut Buffer, area: Rect, config: &DevToolsConfig) {
        if self.stats.is_empty() {
            self.render_empty(
                buffer,
                area,
                config,
                "No data. Call start_recording() to record.",
            );
            return;
        }

        // Header
        let header = "Ranked by Render Count";
        self.render_text(buffer, area, area.x, area.y, header, config.fg_color);

        let content_y = area.y.saturating_add(2);
        let content_height = area.height.saturating_sub(3) as usize;

        let stats = self.stats_by_count();
        let max_count = stats.first().map(|s| s.render_count).unwrap_or(1);
        // The name column, 20 columns or the area's width (#1722)
        let name_width = usize::from(area.width).min(20);
        // The counts are right-aligned in a column as wide as the largest,
        // at least 6, and the bars start one column after it (#1668). In a
        // narrower area the padding to 6 gives way first, so a bar cell is
        // left while the digits fit (#1731); a count that does not fit is a
        // lone `…`.
        let digits = crate::utils::number_fit::digits(max_count);
        let count_width = digits.max(6);
        let room = usize::from(area.width).saturating_sub(name_width + 1);
        let count_room = if room >= digits + 2 {
            count_width.min(room - 2)
        } else {
            room.min(digits)
        };
        // The bar starts right after the name and count columns (#1731)
        let bar_offset = u16::try_from(name_width + 1 + count_room + 1).unwrap_or(u16::MAX);

        for (i, stat) in stats
            .iter()
            .skip(self.scroll_offset)
            .take(content_height)
            .enumerate()
        {
            let y = content_y.saturating_add(i as u16);

            // Component name, cut with `…` to its column
            let name = pad_to_width(&truncate_with_ellipsis(&stat.name, name_width), name_width);

            // Bar width based on count
            let bar_width =
                ((stat.render_count as f64 / max_count as f64) * (area.width as f64 / 2.0)) as u16;
            let bar_width = bar_width.max(1);

            // Draw name and count
            let count = crate::utils::number_fit::fit_exact(stat.render_count, count_room);
            let count_str = format!("{} {:>count_room$}", name, count);
            self.render_text(buffer, area, area.x, y, &count_str, config.fg_color);

            let bar_start = area.x.saturating_add(bar_offset);
            for x in bar_start..bar_start.saturating_add(bar_width) {
                if x < area.x.saturating_add(area.width) {
                    if let Some(cell) = buffer.get_mut(x, y) {
                        cell.bg = Some(config.accent_color);
                        cell.symbol = ' ';
                    }
                }
            }
        }
    }

    fn render_empty(&self, buffer: &mut Buffer, area: Rect, config: &DevToolsConfig, msg: &str) {
        let x = area
            .x
            .saturating_add(area.width.saturating_sub(display_width_u16(msg)) / 2);
        let y = area.y.saturating_add(area.height / 2);
        self.render_text(buffer, area, x, y, msg, config.fg_color);
    }

    /// Draw `text` at `(x, y)`, cut by display width at `area`'s right edge.
    fn render_text(
        &self,
        buffer: &mut Buffer,
        area: Rect,
        x: u16,
        y: u16,
        text: &str,
        color: Color,
    ) {
        let max_x = area.x.saturating_add(area.width);
        draw_text_overlay_clipped(buffer, x, y, max_x, text, color, None);
    }
}

/// The first of `forms` that fits `width` columns, else `title` cut with
/// `…`: a number in a form is never cut (#1659)
fn first_fit<const N: usize>(forms: [String; N], title: &str, width: u16) -> String {
    let width = usize::from(width);
    forms
        .into_iter()
        .find(|form| display_width(form) <= width)
        .unwrap_or_else(|| truncate_with_ellipsis(title, width))
}

/// `name` then `suffix` (a number field) in `width` columns: the name is
/// cut with `…` before the suffix while at least one of its characters
/// stays, else the suffix is dropped whole and the name alone is cut
fn name_then(name: &str, suffix: &str, width: u16) -> String {
    let width = usize::from(width);
    let name_room = width.saturating_sub(display_width(suffix));
    if display_width(suffix) <= width {
        let cut = truncate_with_ellipsis(name, name_room);
        if cut == name || (!cut.is_empty() && cut != "…") {
            return cut + suffix;
        }
    }
    truncate_with_ellipsis(name, width)
}

impl Default for Profiler {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::devtools::profiler::types::RenderReason;

    #[test]
    fn test_profiler_creation() {
        let profiler = Profiler::new();
        assert!(!profiler.is_recording());
        assert_eq!(profiler.frame_count(), 0);
    }

    #[test]
    fn test_profiler_recording() {
        let mut profiler = Profiler::new();

        profiler.start_recording();
        assert!(profiler.is_recording());

        profiler.record_render(RenderEvent::new("Button", Duration::from_micros(100)));
        profiler.end_frame();
        profiler.start_frame();
        profiler.record_render(RenderEvent::new("Input", Duration::from_micros(200)));
        profiler.end_frame();

        profiler.stop_recording();
        assert!(!profiler.is_recording());
        assert_eq!(profiler.frame_count(), 2);
    }

    #[test]
    fn test_profiler_toggle() {
        let mut profiler = Profiler::new();

        profiler.toggle_recording();
        assert!(profiler.is_recording());

        profiler.toggle_recording();
        assert!(!profiler.is_recording());
    }

    #[test]
    fn test_render_event() {
        let event = RenderEvent::new("MyComponent", Duration::from_millis(5))
            .parent("ParentComponent")
            .reason(RenderReason::StateChange)
            .depth(2);

        assert_eq!(event.component, "MyComponent");
        assert_eq!(event.parent, Some("ParentComponent".to_string()));
        assert_eq!(event.reason, RenderReason::StateChange);
        assert_eq!(event.depth, 2);
    }

    #[test]
    fn test_frame() {
        let mut frame = Frame::new(1);
        frame.add_event(RenderEvent::new("A", Duration::from_micros(100)));
        frame.add_event(RenderEvent::new("B", Duration::from_micros(200)));
        frame.end();

        assert_eq!(frame.number, 1);
        assert_eq!(frame.event_count(), 2);
        assert_eq!(frame.total_render_time(), Duration::from_micros(300));
    }

    #[test]
    fn test_component_stats() {
        let mut stats = ComponentStats::new("Button");

        stats.record(Duration::from_micros(100), RenderReason::Initial);
        stats.record(Duration::from_micros(200), RenderReason::StateChange);
        stats.record(Duration::from_micros(150), RenderReason::PropsChange);

        assert_eq!(stats.render_count, 3);
        assert_eq!(stats.total_time, Duration::from_micros(450));
        assert_eq!(stats.min_time, Duration::from_micros(100));
        assert_eq!(stats.max_time, Duration::from_micros(200));
        assert_eq!(stats.last_reason, RenderReason::PropsChange);
    }

    #[test]
    fn test_stats_sorting() {
        let mut profiler = Profiler::new();
        profiler.start_recording();

        // Record with different times
        profiler.record_render(RenderEvent::new("Fast", Duration::from_micros(50)));
        profiler.record_render(RenderEvent::new("Slow", Duration::from_micros(500)));
        profiler.record_render(RenderEvent::new("Medium", Duration::from_micros(200)));

        let by_time = profiler.stats_by_time();
        assert_eq!(by_time[0].name, "Slow");
        assert_eq!(by_time[1].name, "Medium");
        assert_eq!(by_time[2].name, "Fast");
    }

    #[test]
    fn test_profiler_view_cycle() {
        let mut profiler = Profiler::new();
        assert_eq!(profiler.view(), ProfilerView::Flamegraph);

        profiler.next_view();
        assert_eq!(profiler.view(), ProfilerView::Timeline);

        profiler.next_view();
        assert_eq!(profiler.view(), ProfilerView::Ranked);

        profiler.next_view();
        assert_eq!(profiler.view(), ProfilerView::Counts);

        profiler.next_view();
        assert_eq!(profiler.view(), ProfilerView::Flamegraph);
    }

    #[test]
    fn test_profiler_clear() {
        let mut profiler = Profiler::new();
        profiler.start_recording();
        profiler.record_render(RenderEvent::new("Test", Duration::from_micros(100)));
        profiler.end_frame();
        profiler.stop_recording();

        assert!(!profiler.stats.is_empty());
        assert!(!profiler.frames.is_empty());

        profiler.clear();

        assert!(profiler.stats.is_empty());
        assert!(profiler.frames.is_empty());
    }

    #[test]
    fn test_render_reason_colors() {
        let reasons = [
            RenderReason::Initial,
            RenderReason::StateChange,
            RenderReason::PropsChange,
            RenderReason::ContextChange,
            RenderReason::ParentRender,
            RenderReason::ForceUpdate,
        ];

        for reason in &reasons {
            // Just ensure color() doesn't panic
            let _ = reason.color();
            let _ = reason.label();
        }
    }

    #[test]
    fn test_profiler_scroll() {
        let mut profiler = Profiler::new();

        profiler.scroll_down();
        assert_eq!(profiler.scroll_offset, 1);

        profiler.scroll_down();
        assert_eq!(profiler.scroll_offset, 2);

        profiler.scroll_up();
        assert_eq!(profiler.scroll_offset, 1);

        profiler.scroll_up();
        profiler.scroll_up(); // Should not go below 0
        assert_eq!(profiler.scroll_offset, 0);
    }

    #[test]
    fn test_profiler_select_frame() {
        let mut profiler = Profiler::new();

        profiler.select_frame(Some(5));
        assert_eq!(profiler.selected_frame, Some(5));

        profiler.select_frame(None);
        assert_eq!(profiler.selected_frame, None);
    }

    #[test]
    fn test_stats_by_count() {
        let mut profiler = Profiler::new();
        profiler.start_recording();

        // Record with different counts
        profiler.record_render(RenderEvent::new("Once", Duration::from_micros(100)));
        profiler.record_render(RenderEvent::new("Twice", Duration::from_micros(50)));
        profiler.record_render(RenderEvent::new("Twice", Duration::from_micros(50)));

        let by_count = profiler.stats_by_count();
        assert_eq!(by_count[0].name, "Twice");
        assert_eq!(by_count[1].name, "Once");
    }

    #[test]
    fn test_set_view() {
        let mut profiler = Profiler::new();
        assert_eq!(profiler.view(), ProfilerView::Flamegraph);
        assert_eq!(profiler.scroll_offset, 0);

        profiler.set_view(ProfilerView::Timeline);
        assert_eq!(profiler.view(), ProfilerView::Timeline);
        // Scroll offset should reset when changing view
        assert_eq!(profiler.scroll_offset, 0);

        profiler.scroll_down();
        assert_eq!(profiler.scroll_offset, 1);

        profiler.set_view(ProfilerView::Ranked);
        assert_eq!(profiler.view(), ProfilerView::Ranked);
        assert_eq!(profiler.scroll_offset, 0);
    }

    #[test]
    fn test_recording_duration() {
        let mut profiler = Profiler::new();

        // Not recording - duration should be zero
        assert_eq!(profiler.recording_duration(), Duration::ZERO);

        profiler.start_recording();
        // Duration should be non-zero while recording
        std::thread::sleep(std::time::Duration::from_millis(2));
        let duration_while_recording = profiler.recording_duration();
        assert!(duration_while_recording >= Duration::from_millis(2));

        profiler.stop_recording();

        // After stopping, duration returns to zero (no start time)
        assert_eq!(profiler.recording_duration(), Duration::ZERO);
    }

    #[test]
    fn test_avg_frame_time_empty() {
        let profiler = Profiler::new();
        assert_eq!(profiler.avg_frame_time(), Duration::ZERO);
    }

    #[test]
    fn test_avg_frame_time() {
        let mut profiler = Profiler::new();
        profiler.start_recording();

        profiler.record_render(RenderEvent::new("Test", Duration::from_micros(100)));
        std::thread::sleep(std::time::Duration::from_millis(1));
        profiler.end_frame();

        profiler.record_render(RenderEvent::new("Test", Duration::from_micros(200)));
        std::thread::sleep(std::time::Duration::from_millis(1));
        profiler.end_frame();

        profiler.stop_recording();

        // Average should be the average of frame durations (wall-clock time)
        // Each frame is at least 1ms due to sleep
        let avg = profiler.avg_frame_time();
        assert!(avg >= Duration::from_millis(1));
    }
}
