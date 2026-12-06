//! DateTime Picker widget for selecting dates and times
//!
//! Combines calendar-style date selection with time input.
//!
//! # Example
//!
//! ```rust
//! use revue::widget::{datetime_picker, Date, DateTimeFormat, DateTimePicker, Time};
//!
//! // Date only picker
//! let date_picker = DateTimePicker::date_only()
//!     .selected_date(Date::new(2025, 1, 15));
//! assert_eq!(date_picker.get_date(), Date::new(2025, 1, 15));
//!
//! // Time only picker
//! let time_picker = DateTimePicker::time_only()
//!     .selected_time(Time::new(14, 30, 0));
//! assert_eq!(time_picker.get_time().format_hm(), "14:30");
//!
//! // Combined date and time
//! let picker = datetime_picker()
//!     .selected(Date::new(2025, 1, 15), Time::new(14, 30, 0))
//!     .format(DateTimeFormat::DateTime24);
//! assert_eq!(picker.get_datetime().time, Time::new(14, 30, 0));
//! ```

#![allow(missing_docs)]

mod helpers;
mod input;
mod navigation;
pub mod render;
pub mod types;

#[cfg(test)]
mod state_tests;

use crate::event::Key;
use crate::style::Color;
use crate::widget::data::calendar::{days_in_month, Date, FirstDayOfWeek};
use crate::widget::datetime_picker::render::Rendering;
use crate::widget::theme::LIGHT_GRAY;
use crate::widget::traits::{RenderContext, View, WidgetProps, WidgetState};
use crate::{impl_styled_view, impl_widget_builders};

pub use types::{DateTime, DateTimeFormat, DateTimeMode, Time, TimeField};

// Re-export helpers
pub use helpers::{date_picker, datetime_picker, time_picker};

/// DateTime picker widget
#[derive(Clone)]
pub struct DateTimePicker {
    /// Selected date
    pub date: Date,
    /// Selected time
    pub time: Time,
    /// Display format
    pub format: DateTimeFormat,
    /// Current editing mode
    pub mode: DateTimeMode,
    /// Current time field (when in Time mode)
    pub time_field: TimeField,
    /// First day of week
    pub first_day: FirstDayOfWeek,
    /// Show seconds in time picker
    pub show_seconds: bool,
    /// Use 24-hour format
    pub use_24h: bool,
    /// Minimum date constraint
    pub min_date: Option<Date>,
    /// Maximum date constraint
    pub max_date: Option<Date>,
    /// Minimum time constraint (for time-only picker)
    pub min_time: Option<Time>,
    /// Maximum time constraint (for time-only picker)
    pub max_time: Option<Time>,
    /// Calendar cursor position (day of month)
    pub cursor_day: u32,
    /// Colors
    pub header_fg: Color,
    pub selected_fg: Color,
    pub selected_bg: Color,
    pub weekend_fg: Color,
    pub cursor_fg: Color,
    pub cursor_bg: Color,
    /// Time field text color. `None` lets the stylesheet's `color` decide,
    /// falling back to white; `Some` outranks the stylesheet.
    pub field_fg: Option<Color>,
    pub field_active_fg: Color,
    pub field_active_bg: Color,
    /// Widget state
    pub state: WidgetState,
    /// Widget properties
    pub props: WidgetProps,
}

impl DateTimePicker {
    /// Create a new datetime picker
    pub fn new() -> Self {
        let today = Date::today();
        Self {
            date: today,
            time: Time::now(),
            format: DateTimeFormat::DateTime,
            mode: DateTimeMode::Date,
            time_field: TimeField::Hour,
            first_day: FirstDayOfWeek::Sunday,
            show_seconds: false,
            use_24h: true,
            min_date: None,
            max_date: None,
            min_time: None,
            max_time: None,
            cursor_day: today.day,
            header_fg: Color::CYAN,
            selected_fg: Color::BLACK,
            selected_bg: Color::CYAN,
            weekend_fg: LIGHT_GRAY,
            cursor_fg: Color::BLACK,
            cursor_bg: Color::WHITE,
            field_fg: None,
            field_active_fg: Color::BLACK,
            field_active_bg: Color::CYAN,
            state: WidgetState::new(),
            props: WidgetProps::new(),
        }
    }

    /// Create a date-only picker
    pub fn date_only() -> Self {
        Self::new().format(DateTimeFormat::DateOnly)
    }

    /// Create a time-only picker
    pub fn time_only() -> Self {
        Self::new().format(DateTimeFormat::TimeOnly)
    }

    /// Set display format. A format with no date edits the time, one with
    /// no time edits the date; with both, Tab switches between them.
    pub fn format(mut self, format: DateTimeFormat) -> Self {
        self.format = format;
        if !format.has_date() {
            self.mode = DateTimeMode::Time;
        } else if !format.has_time() {
            self.mode = DateTimeMode::Date;
        }
        self
    }

    /// Set selected date
    pub fn selected_date(mut self, date: Date) -> Self {
        self.date = date;
        self.cursor_day = date.day;
        self
    }

    /// Set selected time
    ///
    /// Clamped to [`min_time`](Self::min_time)/[`max_time`](Self::max_time).
    pub fn selected_time(mut self, time: Time) -> Self {
        self.time = self.clamp_time(time);
        self
    }

    /// Set both date and time
    pub fn selected(mut self, date: Date, time: Time) -> Self {
        self.date = date;
        self.time = self.clamp_time(time);
        self.cursor_day = date.day;
        self
    }

    /// Set first day of week
    pub fn first_day(mut self, first: FirstDayOfWeek) -> Self {
        self.first_day = first;
        self
    }

    /// Show seconds in time picker
    pub fn show_seconds(mut self, show: bool) -> Self {
        self.show_seconds = show;
        self
    }

    /// Use 24-hour format
    ///
    /// `false` shows the hour on a 12-hour clock followed by `AM`/`PM`. The
    /// stored [`Time`] stays 24-hour either way.
    pub fn use_24h(mut self, use_24h: bool) -> Self {
        self.use_24h = use_24h;
        self
    }

    /// Set minimum date
    pub fn min_date(mut self, date: Date) -> Self {
        self.min_date = Some(date);
        self
    }

    /// Set maximum date
    pub fn max_date(mut self, date: Date) -> Self {
        self.max_date = Some(date);
        self
    }

    /// Set date range constraint
    pub fn date_range(mut self, min: Date, max: Date) -> Self {
        self.min_date = Some(min);
        self.max_date = Some(max);
        self
    }

    /// Set minimum time
    ///
    /// The selected time is clamped to it, and the arrow keys stop there.
    pub fn min_time(mut self, time: Time) -> Self {
        self.min_time = Some(time);
        self.time = self.clamp_time(self.time);
        self
    }

    /// Set maximum time
    ///
    /// The selected time is clamped to it, and the arrow keys stop there.
    pub fn max_time(mut self, time: Time) -> Self {
        self.max_time = Some(time);
        self.time = self.clamp_time(self.time);
        self
    }

    /// `time` moved into `min_time`/`max_time`.
    fn clamp_time(&self, time: Time) -> Time {
        let time = self.min_time.map_or(time, |min| time.max(min));
        self.max_time.map_or(time, |max| time.min(max))
    }

    /// Keep a time the arrow keys just changed within `min_time`/`max_time`.
    ///
    /// A step past a limit stops at it. A step that wrapped around the clock -
    /// hour 23 to 0, or 0 to 23 - and landed outside the range is undone
    /// instead, since clamping it would jump to the opposite limit.
    fn keep_time_in_limits(&mut self, before: Time, up: bool) {
        let clamped = self.clamp_time(self.time);
        if clamped == self.time {
            return;
        }
        let wrapped = if up {
            self.time < before
        } else {
            self.time > before
        };
        self.time = if wrapped { before } else { clamped };
    }

    /// Get selected datetime
    pub fn get_datetime(&self) -> DateTime {
        DateTime::new(self.date, self.time)
    }

    /// Get selected date
    pub fn get_date(&self) -> Date {
        self.date
    }

    /// Get selected time
    pub fn get_time(&self) -> Time {
        self.time
    }

    /// Get the current picker mode (Date or Time)
    pub fn get_mode(&self) -> DateTimeMode {
        self.mode
    }

    /// Set header color
    pub fn header_color(mut self, color: Color) -> Self {
        self.header_fg = color;
        self
    }

    /// Set time field color (the fields that are not being edited)
    ///
    /// A color named here outranks the stylesheet's `color`.
    pub fn field_color(mut self, color: Color) -> Self {
        self.field_fg = Some(color);
        self
    }

    /// Set selected colors
    pub fn selected_colors(mut self, fg: Color, bg: Color) -> Self {
        self.selected_fg = fg;
        self.selected_bg = bg;
        self
    }

    /// Check if date is within constraints
    pub fn is_date_valid(&self, date: &Date) -> bool {
        if let Some(min) = &self.min_date {
            if date < min {
                return false;
            }
        }
        if let Some(max) = &self.max_date {
            if date > max {
                return false;
            }
        }
        true
    }

    /// Handle keyboard input (delegates to input module)
    pub fn handle_key(&mut self, key: &Key) -> bool {
        let handled = <Self as input::Input>::handle_key(self, key);
        if handled && self.mode == DateTimeMode::Date {
            self.keep_cursor_in_limits();
        }
        handled
    }

    /// Keep the calendar cursor, and the date it navigates, within
    /// `min_date`/`max_date`, as `RangePicker` does.
    ///
    /// Day, week, month and year navigation move the stored date along with
    /// the cursor, so both are clamped: navigation stops at a limit instead
    /// of leaving the allowed range.
    fn keep_cursor_in_limits(&mut self) {
        let (min, max) = (self.min_date, self.max_date);
        if min.is_none() && max.is_none() {
            return;
        }
        let clamp = |d: Date| {
            let d = min.map_or(d, |min| d.max(min));
            max.map_or(d, |max| d.min(max))
        };
        let at_cursor = Date::new(self.date.year, self.date.month, self.cursor_day);
        let clamped = clamp(at_cursor);
        if clamped != at_cursor {
            self.date.year = clamped.year;
            self.date.month = clamped.month;
            self.cursor_day = clamped.day;
            let max_day = days_in_month(self.date.year, self.date.month);
            self.date.day = self.date.day.min(max_day);
        }
        self.date = clamp(self.date);
    }
}

impl Default for DateTimePicker {
    fn default() -> Self {
        Self::new()
    }
}

impl View for DateTimePicker {
    /// The month grid (six weeks, whichever month is shown), the time fields,
    /// or both, with a column either side. Below 5 rows it draws nothing, and
    /// the time goes under the grid only with 13.
    fn measure(&self, max_width: u16, max_height: u16) -> Option<(u16, u16)> {
        let rows = match self.format {
            DateTimeFormat::DateOnly => 8,
            DateTimeFormat::TimeOnly | DateTimeFormat::TimeWithSeconds => 5,
            _ => 13,
        };
        Some((22.min(max_width), u16::min(rows, max_height)))
    }
    fn render(&self, ctx: &mut RenderContext) {
        let area = ctx.area;
        if area.width < 20 || area.height < 5 {
            return;
        }

        let x: u16 = 1;
        let y: u16 = 0;

        match self.format {
            DateTimeFormat::DateOnly => {
                self.render_calendar(ctx, x, y, area.width.saturating_sub(2));
            }
            DateTimeFormat::TimeOnly | DateTimeFormat::TimeWithSeconds => {
                self.render_time(ctx, x, y);
            }
            _ => {
                // Combined view
                self.render_calendar(ctx, x, y, area.width.saturating_sub(2));
                let time_y = y + 9; // Below calendar
                if area.height > 12 {
                    self.render_time(ctx, x, time_y);
                }
            }
        }
    }

    crate::impl_view_meta!("DateTimePicker");
}

impl_styled_view!(DateTimePicker);
impl_widget_builders!(DateTimePicker);

// Implement navigation trait
impl navigation::Navigation for DateTimePicker {
    fn date(&self) -> Date {
        self.date
    }

    fn set_date(&mut self, date: Date) {
        self.date = date;
    }

    fn time(&self) -> Time {
        self.time
    }

    fn set_time(&mut self, time: Time) {
        self.time = time;
    }

    fn cursor_day(&self) -> u32 {
        self.cursor_day
    }

    fn set_cursor_day(&mut self, day: u32) {
        self.cursor_day = day;
    }

    fn time_field(&self) -> TimeField {
        self.time_field
    }

    fn set_time_field(&mut self, field: TimeField) {
        self.time_field = field;
    }

    fn show_seconds(&self) -> bool {
        self.show_seconds
    }

    fn is_date_valid(&self, date: &Date) -> bool {
        self.is_date_valid(date)
    }
}

// Implement input trait
impl input::Input for DateTimePicker {
    fn mode(&self) -> DateTimeMode {
        self.mode
    }

    fn format(&self) -> DateTimeFormat {
        self.format
    }

    fn is_disabled(&self) -> bool {
        self.state.disabled
    }

    fn toggle_mode(&mut self) {
        self.mode = match self.mode {
            DateTimeMode::Date => DateTimeMode::Time,
            DateTimeMode::Time => DateTimeMode::Date,
        };
    }

    fn nav_move_day_left(&mut self) {
        <Self as navigation::Navigation>::move_day_left(self);
    }

    fn nav_move_day_right(&mut self) {
        <Self as navigation::Navigation>::move_day_right(self);
    }

    fn nav_move_week_up(&mut self) {
        <Self as navigation::Navigation>::move_week_up(self);
    }

    fn nav_move_week_down(&mut self) {
        <Self as navigation::Navigation>::move_week_down(self);
    }

    fn nav_prev_month(&mut self) {
        <Self as navigation::Navigation>::prev_month(self);
    }

    fn nav_next_month(&mut self) {
        <Self as navigation::Navigation>::next_month(self);
    }

    fn nav_prev_year(&mut self) {
        <Self as navigation::Navigation>::prev_year(self);
    }

    fn nav_next_year(&mut self) {
        <Self as navigation::Navigation>::next_year(self);
    }

    fn nav_select_date(&mut self) {
        <Self as navigation::Navigation>::select_date(self);
    }

    fn nav_prev_time_field(&mut self) {
        <Self as navigation::Navigation>::prev_time_field(self);
    }

    fn nav_next_time_field(&mut self) {
        <Self as navigation::Navigation>::next_time_field(self);
    }

    fn nav_increment_time(&mut self) {
        let before = self.time;
        <Self as navigation::Navigation>::increment_time(self);
        self.keep_time_in_limits(before, true);
    }

    fn nav_decrement_time(&mut self) {
        let before = self.time;
        <Self as navigation::Navigation>::decrement_time(self);
        self.keep_time_in_limits(before, false);
    }
}

// Implement rendering trait
impl render::Rendering for DateTimePicker {
    fn date(&self) -> Date {
        self.date
    }

    fn time(&self) -> Time {
        self.time
    }

    fn mode(&self) -> DateTimeMode {
        self.mode
    }

    fn format(&self) -> DateTimeFormat {
        self.format
    }

    fn first_day(&self) -> FirstDayOfWeek {
        self.first_day
    }

    fn cursor_day(&self) -> u32 {
        self.cursor_day
    }

    fn time_field(&self) -> TimeField {
        self.time_field
    }

    fn show_seconds(&self) -> bool {
        self.show_seconds
    }

    fn use_24h(&self) -> bool {
        self.use_24h
    }

    fn header_fg(&self) -> Color {
        self.header_fg
    }

    fn selected_fg(&self) -> Color {
        self.selected_fg
    }

    fn selected_bg(&self) -> Color {
        self.selected_bg
    }

    fn weekend_fg(&self) -> Color {
        self.weekend_fg
    }

    fn cursor_fg(&self) -> Color {
        self.cursor_fg
    }

    fn cursor_bg(&self) -> Color {
        self.cursor_bg
    }

    fn field_fg(&self) -> Option<Color> {
        self.field_fg
    }

    fn field_active_fg(&self) -> Color {
        self.field_active_fg
    }

    fn field_active_bg(&self) -> Color {
        self.field_active_bg
    }
}

// KEEP HERE - Tests for internal helpers and render functions
#[cfg(test)]
mod tests {
    //! DateTime picker tests

    use super::helpers::month_name;
    use super::render::Rendering;
    use super::types::Time;
    use super::{date_picker, datetime_picker, time_picker};
    use crate::layout::Rect;
    use crate::render::Buffer;
    use crate::widget::data::calendar::{Date, FirstDayOfWeek};
    use crate::widget::traits::{RenderContext, View};

    // KEEP HERE - Internal helper function test
    #[test]
    fn test_month_name() {
        assert_eq!(month_name(1), "January");
        assert_eq!(month_name(6), "June");
        assert_eq!(month_name(12), "December");
        assert_eq!(month_name(13), "Unknown");
    }

    #[test]
    fn test_first_weekday() {
        // Test known dates
        let p = datetime_picker().selected_date(Date::new(2025, 1, 1));
        let weekday = p.first_weekday();
        // January 2025 starts on Wednesday (3 for Sunday-first, 2 for Monday-first)
        assert!(weekday <= 6);
    }

    #[test]
    fn test_first_weekday_monday_start() {
        let p = datetime_picker()
            .selected_date(Date::new(2025, 1, 1))
            .first_day(FirstDayOfWeek::Monday);
        let weekday = p.first_weekday();
        assert!(weekday <= 6);
    }

    // KEEP HERE - Render tests require access to private RenderContext
    #[test]
    fn test_picker_render_datetime() {
        let p = datetime_picker()
            .selected_date(Date::new(2025, 6, 15))
            .selected_time(Time::new(14, 30, 0));

        let mut buffer = Buffer::new(30, 15);
        let area = Rect::new(0, 0, 30, 15);
        let mut ctx = RenderContext::new(&mut buffer, area);

        p.render(&mut ctx);
        // Verify rendering completed without panic
    }

    #[test]
    fn test_picker_render_date_only() {
        let p = date_picker().selected_date(Date::new(2025, 6, 15));

        let mut buffer = Buffer::new(25, 10);
        let area = Rect::new(0, 0, 25, 10);
        let mut ctx = RenderContext::new(&mut buffer, area);

        p.render(&mut ctx);
    }

    #[test]
    fn test_picker_render_time_only() {
        let p = time_picker().selected_time(Time::new(14, 30, 0));

        let mut buffer = Buffer::new(20, 5);
        let area = Rect::new(0, 0, 20, 5);
        let mut ctx = RenderContext::new(&mut buffer, area);

        p.render(&mut ctx);
    }

    #[test]
    fn test_picker_render_small_area() {
        let p = datetime_picker();

        // Too small area should return early
        let mut buffer = Buffer::new(10, 3);
        let area = Rect::new(0, 0, 10, 3);
        let mut ctx = RenderContext::new(&mut buffer, area);

        p.render(&mut ctx);
    }

    #[test]
    fn test_picker_render_with_seconds() {
        let p = time_picker()
            .selected_time(Time::new(14, 30, 45))
            .show_seconds(true);

        let mut buffer = Buffer::new(25, 10);
        let area = Rect::new(0, 0, 25, 10);
        let mut ctx = RenderContext::new(&mut buffer, area);

        p.render(&mut ctx);
    }
}
