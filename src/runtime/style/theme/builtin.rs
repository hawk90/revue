//! Predefined popular themes (Dracula, Nord, Monokai, Solarized)

//!
//! Dracula, Nord and Monokai take their colors from [`crate::style::themes`],
//! the same constants the matching CSS files are written from.

use super::{Palette, Theme, ThemeColors, ThemeVariant};
use crate::style::properties::Color;
use crate::style::themes::{dracula, monokai, nord};

/// Predefined themes
pub struct Themes;

impl Themes {
    /// Dracula theme
    pub fn dracula() -> Theme {
        Theme {
            name: "Dracula".to_string(),
            variant: ThemeVariant::Dark,
            palette: Palette {
                primary: dracula::CYAN,
                secondary: dracula::PINK,
                success: dracula::SUCCESS,
                warning: dracula::YELLOW,
                error: dracula::ERROR,
                info: dracula::ACCENT,
            },
            colors: ThemeColors {
                background: dracula::BG_PRIMARY,
                surface: dracula::BG_SECONDARY,
                text: dracula::FG_PRIMARY,
                text_muted: dracula::FG_SECONDARY,
                border: dracula::BG_SECONDARY,
                divider: dracula::BG_SECONDARY,
                selection: dracula::BG_SECONDARY,
                selection_text: dracula::FG_PRIMARY,
                focus: dracula::CYAN,
            },
        }
    }

    /// Nord theme
    pub fn nord() -> Theme {
        Theme {
            name: "Nord".to_string(),
            variant: ThemeVariant::Dark,
            palette: Palette {
                primary: nord::FROST_1,
                secondary: nord::AURORA_PURPLE,
                success: nord::AURORA_GREEN,
                warning: nord::AURORA_YELLOW,
                error: nord::AURORA_RED,
                info: nord::FROST_2,
            },
            colors: ThemeColors {
                background: nord::POLAR_NIGHT_0,
                surface: nord::POLAR_NIGHT_1,
                text: nord::SNOW_STORM_0,
                text_muted: nord::TEXT_MUTED,
                border: nord::POLAR_NIGHT_3,
                divider: nord::POLAR_NIGHT_2,
                selection: nord::POLAR_NIGHT_3,
                selection_text: nord::SNOW_STORM_2,
                focus: nord::FROST_1,
            },
        }
    }

    /// Monokai theme
    pub fn monokai() -> Theme {
        Theme {
            name: "Monokai".to_string(),
            variant: ThemeVariant::Dark,
            palette: Palette {
                primary: monokai::CYAN,
                secondary: monokai::PURPLE,
                success: monokai::SUCCESS,
                warning: monokai::WARNING,
                error: monokai::ERROR,
                info: monokai::CYAN,
            },
            colors: ThemeColors {
                background: monokai::BG_PRIMARY,
                surface: monokai::BG_SECONDARY,
                text: monokai::FG_PRIMARY,
                text_muted: monokai::FG_SECONDARY,
                border: monokai::SELECTION,
                divider: monokai::SELECTION,
                selection: monokai::SELECTION,
                selection_text: monokai::FG_PRIMARY,
                focus: monokai::ACCENT,
            },
        }
    }

    /// Solarized Dark theme
    pub fn solarized_dark() -> Theme {
        Theme {
            name: "Solarized Dark".to_string(),
            variant: ThemeVariant::Dark,
            palette: Palette {
                primary: Color::rgb(38, 139, 210),    // Blue
                secondary: Color::rgb(108, 113, 196), // Violet
                success: Color::rgb(133, 153, 0),     // Green
                warning: Color::rgb(181, 137, 0),     // Yellow
                error: Color::rgb(220, 50, 47),       // Red
                info: Color::rgb(42, 161, 152),       // Cyan
            },
            colors: ThemeColors {
                background: Color::rgb(0, 43, 54),
                surface: Color::rgb(7, 54, 66),
                text: Color::rgb(131, 148, 150),
                text_muted: Color::rgb(88, 110, 117),
                border: Color::rgb(7, 54, 66),
                divider: Color::rgb(7, 54, 66),
                selection: Color::rgb(7, 54, 66),
                selection_text: Color::rgb(147, 161, 161),
                focus: Color::rgb(38, 139, 210),
            },
        }
    }

    /// Solarized Light theme
    pub fn solarized_light() -> Theme {
        Theme {
            name: "Solarized Light".to_string(),
            variant: ThemeVariant::Light,
            palette: Palette {
                primary: Color::rgb(38, 139, 210),    // Blue
                secondary: Color::rgb(108, 113, 196), // Violet
                success: Color::rgb(133, 153, 0),     // Green
                warning: Color::rgb(181, 137, 0),     // Yellow
                error: Color::rgb(220, 50, 47),       // Red
                info: Color::rgb(42, 161, 152),       // Cyan
            },
            colors: ThemeColors {
                background: Color::rgb(253, 246, 227),
                surface: Color::rgb(238, 232, 213),
                text: Color::rgb(101, 123, 131),
                text_muted: Color::rgb(147, 161, 161),
                border: Color::rgb(238, 232, 213),
                divider: Color::rgb(238, 232, 213),
                selection: Color::rgb(238, 232, 213),
                selection_text: Color::rgb(88, 110, 117),
                focus: Color::rgb(38, 139, 210),
            },
        }
    }
}
