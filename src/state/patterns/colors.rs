//! GitHub Dark theme color constants
//!
//! Provides a consistent color palette based on GitHub's dark theme.
//! These colors have been tested for readability in terminal environments.
//!
//! # Which color type
//!
//! The constants and helpers at the top of this module are
//! `crossterm::style::Color` values, for code that writes to the terminal
//! with crossterm itself. The same colors as
//! [`revue::style::Color`](crate::style::Color) values, which
//! `RenderContext` drawing calls, widgets and styles take, are in
//! [`palette`] (#826).
//!
//! # Example
//!
//! ```
//! use revue::patterns::colors::*;
//!
//! // The constants here are `crossterm::style::Color` values
//! let color = if 3 > 2 { GREEN } else { RED };
//! assert_eq!(color, GREEN);
//! assert_eq!(status_color(false), ERROR);
//!
//! // `palette` has them as revue colors, for widgets and styles
//! let text = revue::widget::Text::new("ok").fg(palette::GREEN);
//! assert_eq!(palette::GREEN, revue::style::Color::rgb(63, 185, 80));
//! ```

use crossterm::style::Color;

// ============================================================================
// Primary Colors
// ============================================================================

/// Cyan - For highlights, borders, titles
/// RGB(118, 217, 224) - GitHub Dark accent color
pub const CYAN: Color = Color::Rgb {
    r: 118,
    g: 217,
    b: 224,
};

/// Green - For success states, checkmarks, positive indicators
/// RGB(63, 185, 80) - GitHub success green
pub const GREEN: Color = Color::Rgb {
    r: 63,
    g: 185,
    b: 80,
};

/// Yellow - For warnings, in-progress states, messages
/// RGB(210, 153, 34) - GitHub warning yellow
pub const YELLOW: Color = Color::Rgb {
    r: 210,
    g: 153,
    b: 34,
};

/// Red - For errors, failures, destructive actions
/// RGB(248, 81, 73) - GitHub danger red
pub const RED: Color = Color::Rgb {
    r: 248,
    g: 81,
    b: 73,
};

/// Blue - For info, links, secondary highlights
/// RGB(88, 166, 255) - GitHub info blue
pub const BLUE: Color = Color::Rgb {
    r: 88,
    g: 166,
    b: 255,
};

/// Purple - For special states, tertiary highlights
/// RGB(163, 113, 247) - GitHub done purple
pub const PURPLE: Color = Color::Rgb {
    r: 163,
    g: 113,
    b: 247,
};

/// Orange - For attention, moderate warnings
/// RGB(219, 109, 40) - GitHub attention orange
pub const ORANGE: Color = Color::Rgb {
    r: 219,
    g: 109,
    b: 40,
};

// ============================================================================
// Foreground Colors
// ============================================================================

/// Primary foreground - For main text content
/// RGB(230, 237, 243) - GitHub foreground default
pub const FG: Color = Color::Rgb {
    r: 230,
    g: 237,
    b: 243,
};

/// Dimmed foreground - For secondary text, hints, disabled items
/// RGB(139, 148, 158) - GitHub foreground muted
pub const FG_DIM: Color = Color::Rgb {
    r: 139,
    g: 148,
    b: 158,
};

/// Subtle foreground - For very low emphasis text
/// RGB(88, 96, 105) - GitHub foreground subtle
pub const FG_SUBTLE: Color = Color::Rgb {
    r: 88,
    g: 96,
    b: 105,
};

// ============================================================================
// Background Colors
// ============================================================================

/// Primary background - For main canvas
/// RGB(13, 17, 23) - GitHub canvas default
pub const BG: Color = Color::Rgb {
    r: 13,
    g: 17,
    b: 23,
};

/// Subtle background - For panels, cards
/// RGB(22, 27, 34) - GitHub canvas subtle
pub const BG_SUBTLE: Color = Color::Rgb {
    r: 22,
    g: 27,
    b: 34,
};

/// Inset background - For inset/recessed areas
/// RGB(1, 4, 9) - GitHub canvas inset
pub const BG_INSET: Color = Color::Rgb { r: 1, g: 4, b: 9 };

// ============================================================================
// Border Colors
// ============================================================================

/// Default border - For standard borders
/// RGB(48, 54, 61) - GitHub border default
pub const BORDER: Color = Color::Rgb {
    r: 48,
    g: 54,
    b: 61,
};

/// Muted border - For subtle dividers
/// RGB(33, 38, 45) - GitHub border muted
pub const BORDER_MUTED: Color = Color::Rgb {
    r: 33,
    g: 38,
    b: 45,
};

// ============================================================================
// Semantic Colors
// ============================================================================

/// Success color (alias for GREEN)
pub const SUCCESS: Color = GREEN;

/// Error color (alias for RED)
pub const ERROR: Color = RED;

/// Warning color (alias for YELLOW)
pub const WARNING: Color = YELLOW;

/// Info color (alias for BLUE)
pub const INFO: Color = BLUE;

// ============================================================================
// Helper Functions
// ============================================================================

/// Get color for success/failure states
///
/// # Example
///
/// ```
/// use revue::patterns::colors::status_color;
///
/// use revue::patterns::colors::{ERROR, SUCCESS};
///
/// assert_eq!(status_color(true), SUCCESS);
/// assert_eq!(status_color(false), ERROR);
/// ```
pub fn status_color(success: bool) -> Color {
    if success {
        SUCCESS
    } else {
        ERROR
    }
}

/// Get color for build/job status
///
/// # Arguments
///
/// * `building` - Whether currently building/in-progress
/// * `success` - Whether last build/action succeeded
///
/// # Example
///
/// ```
/// use revue::patterns::colors::build_color;
///
/// use revue::patterns::colors::{GREEN, RED, YELLOW};
///
/// // Building wins over the last result
/// assert_eq!(build_color(true, false), YELLOW);
/// assert_eq!(build_color(false, true), GREEN);
/// assert_eq!(build_color(false, false), RED);
/// ```
pub fn build_color(building: bool, success: bool) -> Color {
    if building {
        YELLOW
    } else if success {
        GREEN
    } else {
        RED
    }
}

/// Get color for priority levels (0=highest, 4=lowest)
///
/// # Example
///
/// ```
/// use revue::patterns::colors::priority_color;
///
/// use revue::patterns::colors::{FG_DIM, RED};
///
/// assert_eq!(priority_color(0), RED);
/// // Anything past 3 counts as "none"
/// assert_eq!(priority_color(9), FG_DIM);
/// ```
pub fn priority_color(level: u8) -> Color {
    match level {
        0 => RED,    // Highest
        1 => ORANGE, // High
        2 => YELLOW, // Medium
        3 => BLUE,   // Low
        _ => FG_DIM, // Lowest/None
    }
}

/// The same palette as `revue::style::Color` values
///
/// For [`RenderContext`](crate::widget::traits::RenderContext) drawing calls,
/// widget builders and styles. Each constant and helper matches the
/// crossterm one of the same name in the parent module.
///
/// ```
/// use revue::patterns::colors::palette;
/// use revue::style::Color;
///
/// assert_eq!(palette::CYAN, Color::rgb(118, 217, 224));
/// assert_eq!(palette::status_color(false), palette::ERROR);
/// ```
pub mod palette {
    use crate::style::Color;

    /// Cyan - For highlights, borders, titles; RGB(118, 217, 224)
    pub const CYAN: Color = Color::rgb(118, 217, 224);
    /// Green - For success states, checkmarks; RGB(63, 185, 80)
    pub const GREEN: Color = Color::rgb(63, 185, 80);
    /// Yellow - For warnings, in-progress states; RGB(210, 153, 34)
    pub const YELLOW: Color = Color::rgb(210, 153, 34);
    /// Red - For errors, failures, destructive actions; RGB(248, 81, 73)
    pub const RED: Color = Color::rgb(248, 81, 73);
    /// Blue - For info, links, secondary highlights; RGB(88, 166, 255)
    pub const BLUE: Color = Color::rgb(88, 166, 255);
    /// Purple - For special states; RGB(163, 113, 247)
    pub const PURPLE: Color = Color::rgb(163, 113, 247);
    /// Orange - For attention, moderate warnings; RGB(219, 109, 40)
    pub const ORANGE: Color = Color::rgb(219, 109, 40);

    /// Primary foreground - For main text content; RGB(230, 237, 243)
    pub const FG: Color = Color::rgb(230, 237, 243);
    /// Dimmed foreground - For secondary text, hints; RGB(139, 148, 158)
    pub const FG_DIM: Color = Color::rgb(139, 148, 158);
    /// Subtle foreground - For very low emphasis text; RGB(88, 96, 105)
    pub const FG_SUBTLE: Color = Color::rgb(88, 96, 105);

    /// Primary background - For main canvas; RGB(13, 17, 23)
    pub const BG: Color = Color::rgb(13, 17, 23);
    /// Subtle background - For panels, cards; RGB(22, 27, 34)
    pub const BG_SUBTLE: Color = Color::rgb(22, 27, 34);
    /// Inset background - For inset/recessed areas; RGB(1, 4, 9)
    pub const BG_INSET: Color = Color::rgb(1, 4, 9);

    /// Default border - For standard borders; RGB(48, 54, 61)
    pub const BORDER: Color = Color::rgb(48, 54, 61);
    /// Muted border - For subtle dividers; RGB(33, 38, 45)
    pub const BORDER_MUTED: Color = Color::rgb(33, 38, 45);

    /// Success color (alias for GREEN)
    pub const SUCCESS: Color = GREEN;
    /// Error color (alias for RED)
    pub const ERROR: Color = RED;
    /// Warning color (alias for YELLOW)
    pub const WARNING: Color = YELLOW;
    /// Info color (alias for BLUE)
    pub const INFO: Color = BLUE;

    /// Color for success/failure states
    pub fn status_color(success: bool) -> Color {
        if success {
            SUCCESS
        } else {
            ERROR
        }
    }

    /// Color for build/job status: building wins over the last result
    pub fn build_color(building: bool, success: bool) -> Color {
        if building {
            YELLOW
        } else if success {
            GREEN
        } else {
            RED
        }
    }

    /// Color for priority levels (0=highest, 4 and past it=lowest)
    pub fn priority_color(level: u8) -> Color {
        match level {
            0 => RED,
            1 => ORANGE,
            2 => YELLOW,
            3 => BLUE,
            _ => FG_DIM,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_status_color() {
        assert_eq!(status_color(true), SUCCESS);
        assert_eq!(status_color(false), ERROR);
    }

    #[test]
    fn test_build_color() {
        assert_eq!(build_color(true, false), YELLOW);
        assert_eq!(build_color(false, true), GREEN);
        assert_eq!(build_color(false, false), RED);
    }

    #[test]
    fn test_priority_color() {
        assert_eq!(priority_color(0), RED);
        assert_eq!(priority_color(1), ORANGE);
        assert_eq!(priority_color(2), YELLOW);
        assert_eq!(priority_color(3), BLUE);
        assert_eq!(priority_color(4), FG_DIM);
    }

    #[test]
    fn test_priority_color_high_values() {
        // Values > 4 should return FG_DIM
        assert_eq!(priority_color(5), FG_DIM);
        assert_eq!(priority_color(100), FG_DIM);
        assert_eq!(priority_color(255), FG_DIM);
    }

    #[test]
    fn test_primary_colors() {
        // Verify primary colors are RGB
        assert!(matches!(CYAN, Color::Rgb { .. }));
        assert!(matches!(GREEN, Color::Rgb { .. }));
        assert!(matches!(YELLOW, Color::Rgb { .. }));
        assert!(matches!(RED, Color::Rgb { .. }));
        assert!(matches!(BLUE, Color::Rgb { .. }));
        assert!(matches!(PURPLE, Color::Rgb { .. }));
        assert!(matches!(ORANGE, Color::Rgb { .. }));
    }

    #[test]
    fn test_foreground_colors() {
        assert!(matches!(FG, Color::Rgb { .. }));
        assert!(matches!(FG_DIM, Color::Rgb { .. }));
        assert!(matches!(FG_SUBTLE, Color::Rgb { .. }));
    }

    #[test]
    fn test_background_colors() {
        assert!(matches!(BG, Color::Rgb { .. }));
        assert!(matches!(BG_SUBTLE, Color::Rgb { .. }));
        assert!(matches!(BG_INSET, Color::Rgb { .. }));
    }

    #[test]
    fn test_border_colors() {
        assert!(matches!(BORDER, Color::Rgb { .. }));
        assert!(matches!(BORDER_MUTED, Color::Rgb { .. }));
    }

    #[test]
    fn test_semantic_color_aliases() {
        assert_eq!(SUCCESS, GREEN);
        assert_eq!(ERROR, RED);
        assert_eq!(WARNING, YELLOW);
        assert_eq!(INFO, BLUE);
    }

    #[test]
    fn test_build_color_building_overrides() {
        // When building=true, always returns YELLOW regardless of success
        assert_eq!(build_color(true, true), YELLOW);
        assert_eq!(build_color(true, false), YELLOW);
    }
}
