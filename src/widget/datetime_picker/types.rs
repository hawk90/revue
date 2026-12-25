//! DateTime picker types

use super::super::data::calendar::Date;

/// Time of day
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub struct Time {
    /// Hour (0-23)
    pub hour: u8,
    /// Minute (0-59)
    pub minute: u8,
    /// Second (0-59)
    pub second: u8,
}

impl Time {
    /// Create a new time
    pub fn new(hour: u8, minute: u8, second: u8) -> Self {
        Self {
            hour: hour.min(23),
            minute: minute.min(59),
            second: second.min(59),
        }
    }

    /// Create time from hours and minutes
    pub fn hm(hour: u8, minute: u8) -> Self {
        Self::new(hour, minute, 0)
    }

    /// The current time of day in the local time zone
    ///
    /// It reads [`clock::wall_now`](crate::utils::clock::wall_now), so a
    /// [`MockTime`](crate::testing::MockTime) with a wall clock fixes it.
    pub fn now() -> Self {
        let now = crate::utils::clock::local_now();
        // Each field is in 0..60, so it fits a u8.
        Self::new(now.hour() as u8, now.minute() as u8, now.second() as u8)
    }

    /// Check if time is valid
    pub fn is_valid(&self) -> bool {
        self.hour < 24 && self.minute < 60 && self.second < 60
    }

    /// Format as HH:MM
    pub fn format_hm(&self) -> String {
        format!("{:02}:{:02}", self.hour, self.minute)
    }

    /// Format as HH:MM:SS
    pub fn format_hms(&self) -> String {
        format!("{:02}:{:02}:{:02}", self.hour, self.minute, self.second)
    }

    /// Format as 12-hour with AM/PM
    pub fn format_12h(&self) -> String {
        let (hour, ampm) = if self.hour == 0 {
            (12, "AM")
        } else if self.hour < 12 {
            (self.hour, "AM")
        } else if self.hour == 12 {
            (12, "PM")
        } else {
            (self.hour - 12, "PM")
        };
        format!("{:2}:{:02} {}", hour, self.minute, ampm)
    }
}

/// Combined date and time
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DateTime {
    /// Date component
    pub date: Date,
    /// Time component
    pub time: Time,
}

impl DateTime {
    /// Create a new datetime
    pub fn new(date: Date, time: Time) -> Self {
        Self { date, time }
    }

    /// Create from components
    pub fn from_parts(year: i32, month: u32, day: u32, hour: u8, minute: u8, second: u8) -> Self {
        Self {
            date: Date::new(year, month, day),
            time: Time::new(hour, minute, second),
        }
    }
}

/// Which parts the picker shows: the date, the time, or both
///
/// Seconds are shown only with
/// [`show_seconds`](super::DateTimePicker::show_seconds) and a 12-hour clock
/// only with [`use_24h(false)`](super::DateTimePicker::use_24h), whatever the
/// format.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DateTimeFormat {
    /// Date only
    DateOnly,
    /// Time only
    TimeOnly,
    /// Time only, the same as `TimeOnly`
    TimeWithSeconds,
    /// Date and time
    #[default]
    DateTime,
    /// Date and time, the same as `DateTime`
    DateTime24,
    /// Date and time, the same as `DateTime`
    DateTime12,
}

impl DateTimeFormat {
    /// Whether the format shows a date
    pub(super) fn has_date(self) -> bool {
        !matches!(self, Self::TimeOnly | Self::TimeWithSeconds)
    }

    /// Whether the format shows a time
    pub(super) fn has_time(self) -> bool {
        self != Self::DateOnly
    }
}

/// DateTime picker mode (which component is being edited)
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DateTimeMode {
    /// Selecting date in calendar
    #[default]
    Date,
    /// Selecting time
    Time,
}

/// Time field being edited
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TimeField {
    /// Hour field (0-23)
    #[default]
    Hour,
    /// Minute field (0-59)
    Minute,
    /// Second field (0-59)
    Second,
}
