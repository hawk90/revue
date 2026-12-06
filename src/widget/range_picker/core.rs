//! Range picker core struct and constructors

use super::types::{PresetRange, RangeFocus};
use crate::style::Color;
use crate::widget::data::calendar::{Date, FirstDayOfWeek};
use crate::widget::datetime_picker::{DateTime, Time};
use crate::widget::traits::{WidgetProps, WidgetState};

/// A date/time range picker widget
///
/// # Example
///
/// ```rust
/// use revue::widget::{analytics_range_picker, range_picker, Date, RangePicker};
///
/// // Basic date range picker
/// let picker = range_picker()
///     .start_date(Date::new(2025, 1, 1))
///     .end_date(Date::new(2025, 1, 31));
/// assert_eq!(picker.get_range(), (Date::new(2025, 1, 1), Date::new(2025, 1, 31)));
/// assert!(picker.is_in_range(&Date::new(2025, 1, 15)));
///
/// // With presets
/// let picker = RangePicker::new()
///     .with_presets(true);
///
/// // Analytics-style range picker
/// let picker = analytics_range_picker();
/// # let _ = picker;
/// ```
#[derive(Clone)]
pub struct RangePicker {
    /// Start datetime
    pub(crate) start: DateTime,
    /// End datetime
    pub(crate) end: DateTime,
    /// Currently active preset
    pub(crate) active_preset: Option<PresetRange>,
    /// Available presets
    pub(crate) presets: Vec<PresetRange>,
    /// Cursor position in presets
    pub(crate) preset_cursor: usize,
    /// Current focus area
    pub(crate) focus: RangeFocus,
    /// First day of week
    pub(crate) first_day: FirstDayOfWeek,
    /// Show time selection
    pub(crate) show_time: bool,
    /// Calendar cursor day (for start)
    pub(crate) start_cursor_day: u32,
    /// Calendar cursor day (for end)
    pub(crate) end_cursor_day: u32,
    /// The dates the `start_date`/`end_date` builders were given: the
    /// range is made from them in order whichever came first (#1011)
    asked: (Option<Date>, Option<Date>),
    /// Minimum allowed date
    pub(crate) min_date: Option<Date>,
    /// Maximum allowed date
    pub(crate) max_date: Option<Date>,
    /// Show presets panel
    pub(crate) show_presets: bool,
    /// Colors
    pub(crate) header_fg: Color,
    pub(crate) selected_fg: Color,
    pub(crate) selected_bg: Color,
    pub(crate) range_bg: Color,
    pub(crate) preset_fg: Color,
    pub(crate) preset_selected_fg: Color,
    pub(crate) preset_selected_bg: Color,
    /// Widget state
    pub state: WidgetState,
    /// Widget props
    pub props: WidgetProps,
}

impl RangePicker {
    /// Create a new range picker
    pub fn new() -> Self {
        let today = Date::today();
        Self {
            start: DateTime::new(today, Time::new(0, 0, 0)),
            end: DateTime::new(today, Time::new(23, 59, 59)),
            active_preset: Some(PresetRange::Today),
            presets: PresetRange::common().to_vec(),
            preset_cursor: 0,
            focus: RangeFocus::Start,
            first_day: FirstDayOfWeek::Sunday,
            show_time: false,
            start_cursor_day: today.day,
            end_cursor_day: today.day,
            min_date: None,
            max_date: None,
            show_presets: true,
            header_fg: Color::CYAN,
            selected_fg: Color::BLACK,
            selected_bg: Color::CYAN,
            range_bg: Color::rgb(60, 100, 140),
            preset_fg: Color::WHITE,
            preset_selected_fg: Color::BLACK,
            preset_selected_bg: Color::CYAN,
            state: WidgetState::new(),
            props: WidgetProps::new(),
            asked: (None, None),
        }
    }

    /// Remember a date a builder was given: `start` or the end
    pub(crate) fn ask(&mut self, start: bool, date: Date) {
        if start {
            self.asked.0 = Some(date);
        } else {
            self.asked.1 = Some(date);
        }
    }

    /// The dates the builders were given, start and end
    pub(crate) fn asked(&self) -> (Option<Date>, Option<Date>) {
        self.asked
    }
}

impl Default for RangePicker {
    fn default() -> Self {
        Self::new()
    }
}

// Tests here access private fields and should remain in source

#[cfg(test)]
mod tests {
    // Tests that access private fields should remain here
    // KEEP HERE - accesses private fields
}
