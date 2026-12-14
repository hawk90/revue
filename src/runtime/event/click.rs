//! Click detection for single, double, and triple clicks
//!
//! Provides a simple detector for distinguishing between single, double, and triple clicks
//! based on timing and position.
//!
//! # Example
//!
//! ```rust
//! use revue::event::click::{ClickDetector, ClickType};
//! use revue::testing::MockTime;
//! use std::time::Duration;
//!
//! # let time = MockTime::new();
//! # let _clock = time.install(); // the detector reads this clock
//! let mut detector = ClickDetector::new();
//!
//! // Process mouse events: a second click at the same spot is a double click
//! let (x, y) = (5, 3);
//! assert_eq!(detector.handle_click(x, y), None); // could still become a double
//! if let Some(click_type) = detector.handle_click(x, y) {
//!     match click_type {
//!         ClickType::Single => println!("Single click"),
//!         ClickType::Double => println!("Double click"),
//!         ClickType::Triple => println!("Triple click"),
//!     }
//! }
//!
//! // A lone click is reported once the double-click time has passed
//! detector.reset();
//! detector.handle_click(x, y);
//! time.advance(Duration::from_secs(1));
//! assert_eq!(detector.check_timeout(), Some(ClickType::Single));
//! ```

use std::time::{Duration, Instant};

/// Default double-click threshold (500ms - platform standard)
const DEFAULT_DOUBLE_CLICK_THRESHOLD: Duration = Duration::from_millis(500);

/// Default maximum distance between clicks (5 pixels)
const DEFAULT_MAX_DISTANCE: u16 = 5;

/// Type of click detected
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClickType {
    /// Single click
    Single,
    /// Double click
    Double,
    /// Triple click
    Triple,
}

impl ClickType {
    /// Get the click count
    pub fn count(&self) -> u8 {
        match self {
            Self::Single => 1,
            Self::Double => 2,
            Self::Triple => 3,
        }
    }
}

/// Click detector for distinguishing single, double, and triple clicks
///
/// Tracks click timing and position to determine if a series of rapid clicks
/// should be counted as a single, double, or triple click.
#[derive(Debug, Clone)]
pub struct ClickDetector {
    /// Last click time
    last_click: Option<(Instant, u16, u16)>,
    /// Consecutive click count
    click_count: u8,
    /// Maximum time between clicks for multi-click detection
    double_click_threshold: Duration,
    /// Maximum distance between clicks for multi-click detection
    max_distance: u16,
}

impl Default for ClickDetector {
    fn default() -> Self {
        Self::new()
    }
}

impl ClickDetector {
    /// Create a new click detector with default thresholds
    ///
    /// Default thresholds:
    /// - Double click time: 500ms (platform standard)
    /// - Max distance: 5 pixels
    pub fn new() -> Self {
        Self {
            last_click: None,
            click_count: 0,
            double_click_threshold: DEFAULT_DOUBLE_CLICK_THRESHOLD,
            max_distance: DEFAULT_MAX_DISTANCE,
        }
    }

    /// Create with custom double-click threshold
    pub fn with_threshold(threshold: Duration) -> Self {
        Self {
            double_click_threshold: threshold,
            ..Self::new()
        }
    }

    /// Create with custom max distance
    pub fn with_max_distance(distance: u16) -> Self {
        Self {
            max_distance: distance,
            ..Self::new()
        }
    }

    /// Set the double-click threshold
    pub fn set_threshold(&mut self, threshold: Duration) {
        self.double_click_threshold = threshold;
    }

    /// Set the max distance between clicks
    pub fn set_max_distance(&mut self, distance: u16) {
        self.max_distance = distance;
    }

    /// Get the current click count (without triggering detection)
    pub fn click_count(&self) -> u8 {
        self.click_count
    }

    /// Reset the click detector
    pub fn reset(&mut self) {
        self.last_click = None;
        self.click_count = 0;
    }

    /// Handle a mouse click event and detect click type
    ///
    /// Returns the click type if a complete click sequence is detected,
    /// or `None` if still waiting for more clicks or if the click sequence
    /// has timed out.
    ///
    /// # Click Detection Logic
    ///
    /// - **Single click**: Detected after timeout with no subsequent click
    /// - **Double click**: Two clicks less than the threshold apart, within the distance
    /// - **Triple click**: Three clicks, each less than the threshold after the last, within the distance
    ///
    /// # Returns
    ///
    /// - `Some(ClickType::Single)` - Single click detected (timeout expired)
    /// - `Some(ClickType::Double)` - Double click detected (2nd click)
    /// - `Some(ClickType::Triple)` - Triple click detected (3rd click)
    /// - `None` - Waiting for more clicks or click sequence reset
    pub fn handle_click(&mut self, x: u16, y: u16) -> Option<ClickType> {
        let now = crate::utils::clock::now();

        if let Some((last_time, last_x, last_y)) = self.last_click {
            // The window is half-open, [0, threshold): at the threshold it
            // has closed, as `check_timeout` and `time_until_timeout` agree
            if now.duration_since(last_time) >= self.double_click_threshold {
                // Too much time elapsed, start new sequence
                self.click_count = 1;
                self.last_click = Some((now, x, y));
                return None;
            }

            // Check if within distance threshold
            let dx = x.abs_diff(last_x);
            let dy = y.abs_diff(last_y);

            if dx > self.max_distance || dy > self.max_distance {
                // Too far away, start new sequence
                self.click_count = 1;
                self.last_click = Some((now, x, y));
                return None;
            }

            // Within thresholds, increment count
            self.click_count += 1;
            self.last_click = Some((now, x, y));

            match self.click_count {
                1 => None,
                2 => Some(ClickType::Double),
                3 => {
                    // Reset after triple click
                    self.click_count = 0;
                    Some(ClickType::Triple)
                }
                _ => {
                    // More than 3 clicks, reset and treat as single
                    self.click_count = 1;
                    None
                }
            }
        } else {
            // First click
            self.click_count = 1;
            self.last_click = Some((now, x, y));
            None
        }
    }

    /// Check if a single click timeout has expired
    ///
    /// Call this periodically (e.g., on tick) to detect when a single click
    /// should be emitted after no subsequent clicks occur.
    ///
    /// Returns `Some(ClickType::Single)` if the timeout has expired, `None` otherwise.
    pub fn check_timeout(&mut self) -> Option<ClickType> {
        if self.click_count == 1 {
            if let Some((last_time, _, _)) = self.last_click {
                if crate::utils::clock::since(last_time) >= self.double_click_threshold {
                    // Timeout expired, emit single click
                    let result = Some(ClickType::Single);
                    self.reset();
                    return result;
                }
            }
        }
        None
    }

    /// Get the time until next click timeout
    ///
    /// Returns `Some(duration)` if waiting for timeout, `None` if not.
    pub fn time_until_timeout(&self) -> Option<Duration> {
        if self.click_count == 1 {
            if let Some((last_time, _, _)) = self.last_click {
                let elapsed = crate::utils::clock::since(last_time);
                if elapsed < self.double_click_threshold {
                    return Some(self.double_click_threshold - elapsed);
                }
            }
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::MockTime;

    #[test]
    fn test_single_click() {
        let time = MockTime::new();
        let _clock = time.install();
        let mut detector = ClickDetector::new();

        // First click returns None (waiting for potential double click)
        assert_eq!(detector.handle_click(10, 10), None);
        assert_eq!(detector.click_count(), 1);

        // After timeout, should detect single click
        time.advance(detector.double_click_threshold + Duration::from_millis(50));
        assert_eq!(detector.check_timeout(), Some(ClickType::Single));
    }

    #[test]
    fn test_double_click() {
        let time = MockTime::new();
        let _clock = time.install();
        let mut detector = ClickDetector::new();

        assert_eq!(detector.handle_click(10, 10), None);
        time.advance_ms(100);
        assert_eq!(detector.handle_click(10, 10), Some(ClickType::Double));
    }

    #[test]
    fn test_triple_click() {
        let time = MockTime::new();
        let _clock = time.install();
        let mut detector = ClickDetector::new();

        assert_eq!(detector.handle_click(10, 10), None);
        time.advance_ms(100);
        assert_eq!(detector.handle_click(10, 10), Some(ClickType::Double));
        time.advance_ms(100);
        assert_eq!(detector.handle_click(10, 10), Some(ClickType::Triple));
    }

    #[test]
    fn test_click_timeout_between_clicks() {
        let time = MockTime::new();
        let _clock = time.install();
        let mut detector = ClickDetector::with_threshold(Duration::from_millis(200));

        assert_eq!(detector.handle_click(10, 10), None);
        // Wait too long: the second click starts a new sequence
        time.advance_ms(250);
        assert_eq!(detector.handle_click(10, 10), None);
        assert_eq!(detector.click_count(), 1);
    }

    #[test]
    fn test_click_distance_limit() {
        let time = MockTime::new();
        let _clock = time.install();
        let mut detector = ClickDetector::with_max_distance(3);

        assert_eq!(detector.handle_click(10, 10), None);
        // Second click too far away
        assert_eq!(detector.handle_click(20, 20), None);
        assert_eq!(detector.click_count(), 1);
    }

    #[test]
    fn test_reset() {
        let time = MockTime::new();
        let _clock = time.install();
        let mut detector = ClickDetector::new();

        detector.handle_click(10, 10);
        assert_eq!(detector.click_count(), 1);

        detector.reset();
        assert_eq!(detector.click_count(), 0);
        assert!(detector.last_click.is_none());
    }

    #[test]
    fn test_click_type_count() {
        assert_eq!(ClickType::Single.count(), 1);
        assert_eq!(ClickType::Double.count(), 2);
        assert_eq!(ClickType::Triple.count(), 3);
    }

    /// After a triple click the next click starts a new sequence, which then
    /// counts up again.
    #[test]
    fn test_four_clicks_resets() {
        let time = MockTime::new();
        let _clock = time.install();
        let mut detector = ClickDetector::new();

        detector.handle_click(10, 10);
        time.advance_ms(50);
        detector.handle_click(10, 10);
        time.advance_ms(50);
        assert_eq!(detector.handle_click(10, 10), Some(ClickType::Triple));

        time.advance_ms(50);
        assert_eq!(detector.handle_click(10, 10), None);
        assert_eq!(detector.click_count(), 1);
        time.advance_ms(50);
        assert_eq!(detector.handle_click(10, 10), Some(ClickType::Double));
    }
}
