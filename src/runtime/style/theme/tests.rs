//! Theme system tests

use super::*;
use crate::style::Color;

// ThemeVariant tests
#[test]
fn test_theme_variant_default() {
    assert_eq!(ThemeVariant::default(), ThemeVariant::Dark);
}

// Palette tests
#[test]
fn test_palette_dark() {
    let palette = Palette::dark();
    assert_eq!(palette.primary, Color::rgb(66, 133, 244));
    assert_eq!(palette.secondary, Color::rgb(156, 39, 176));
    assert_eq!(palette.success, Color::rgb(76, 175, 80));
    assert_eq!(palette.warning, Color::rgb(255, 193, 7));
    assert_eq!(palette.error, Color::rgb(244, 67, 54));
    assert_eq!(palette.info, Color::rgb(33, 150, 243));
}

#[test]
fn test_palette_light() {
    let palette = Palette::light();
    assert_eq!(palette.primary, Color::rgb(25, 118, 210));
    assert_eq!(palette.secondary, Color::rgb(123, 31, 162));
    assert_eq!(palette.success, Color::rgb(56, 142, 60));
    assert_eq!(palette.warning, Color::rgb(255, 160, 0));
    assert_eq!(palette.error, Color::rgb(211, 47, 47));
    assert_eq!(palette.info, Color::rgb(2, 136, 209));
}

#[test]
fn test_palette_high_contrast() {
    let palette = Palette::high_contrast();
    assert_eq!(palette.primary, Color::CYAN);
    assert_eq!(palette.secondary, Color::MAGENTA);
    assert_eq!(palette.success, Color::GREEN);
    assert_eq!(palette.warning, Color::YELLOW);
    assert_eq!(palette.error, Color::RED);
    assert_eq!(palette.info, Color::BLUE);
}

// ThemeColors tests
#[test]
fn test_theme_colors_dark() {
    let colors = ThemeColors::dark();
    assert_eq!(colors.background, Color::rgb(18, 18, 18));
    assert_eq!(colors.surface, Color::rgb(30, 30, 30));
    assert_eq!(colors.text, Color::rgb(255, 255, 255));
    assert_eq!(colors.text_muted, Color::rgb(158, 158, 158));
    assert_eq!(colors.border, Color::rgb(66, 66, 66));
    assert_eq!(colors.divider, Color::rgb(48, 48, 48));
    assert_eq!(colors.selection, Color::rgb(66, 133, 244));
    assert_eq!(colors.selection_text, Color::WHITE);
    assert_eq!(colors.focus, Color::rgb(66, 133, 244));
}

#[test]
fn test_theme_colors_light() {
    let colors = ThemeColors::light();
    assert_eq!(colors.background, Color::rgb(255, 255, 255));
    assert_eq!(colors.surface, Color::rgb(250, 250, 250));
    assert_eq!(colors.text, Color::rgb(33, 33, 33));
    assert_eq!(colors.text_muted, Color::rgb(117, 117, 117));
    assert_eq!(colors.border, Color::rgb(224, 224, 224));
    assert_eq!(colors.divider, Color::rgb(238, 238, 238));
    assert_eq!(colors.selection, Color::rgb(25, 118, 210));
    assert_eq!(colors.selection_text, Color::WHITE);
    assert_eq!(colors.focus, Color::rgb(25, 118, 210));
}

#[test]
fn test_theme_colors_high_contrast() {
    let colors = ThemeColors::high_contrast();
    assert_eq!(colors.background, Color::BLACK);
    assert_eq!(colors.surface, Color::BLACK);
    assert_eq!(colors.text, Color::WHITE);
    assert_eq!(colors.border, Color::WHITE);
    assert_eq!(colors.divider, Color::WHITE);
    assert_eq!(colors.selection, Color::YELLOW);
    assert_eq!(colors.selection_text, Color::BLACK);
    assert_eq!(colors.focus, Color::CYAN);
}

// Theme tests
#[test]
fn test_theme_default() {
    let theme = Theme::default();
    assert_eq!(theme, Theme::dark());
}

#[test]
fn test_theme_dark() {
    let theme = Theme::dark();
    assert_eq!(theme.name, "Dark");
    assert_eq!(theme.variant, ThemeVariant::Dark);
    assert_eq!(theme.palette, Palette::dark());
    assert_eq!(theme.colors, ThemeColors::dark());
}

#[test]
fn test_theme_light() {
    let theme = Theme::light();
    assert_eq!(theme.name, "Light");
    assert_eq!(theme.variant, ThemeVariant::Light);
    assert_eq!(theme.palette, Palette::light());
    assert_eq!(theme.colors, ThemeColors::light());
}

#[test]
fn test_theme_high_contrast() {
    let theme = Theme::high_contrast();
    assert_eq!(theme.name, "High Contrast");
    assert_eq!(theme.variant, ThemeVariant::HighContrast);
    assert_eq!(theme.palette, Palette::high_contrast());
    assert_eq!(theme.colors, ThemeColors::high_contrast());
}

#[test]
fn test_theme_is_dark() {
    let dark = Theme::dark();
    assert!(dark.is_dark());
    assert!(!dark.is_light());
}

#[test]
fn test_theme_is_light() {
    let light = Theme::light();
    assert!(light.is_light());
    assert!(!light.is_dark());
}

// ThemeBuilder tests
#[test]
fn test_theme_builder_starts_from_the_dark_theme() {
    let theme = ThemeBuilder::new("Custom").build();
    assert_eq!(
        theme,
        Theme {
            name: "Custom".to_string(),
            ..Theme::dark()
        }
    );
    // Theme::custom is the same builder
    assert_eq!(Theme::custom("Custom").build(), theme);
}

#[test]
fn test_theme_builder_chain() {
    let primary = Color::rgb(1, 2, 3);
    let background = Color::rgb(4, 5, 6);
    let text = Color::rgb(7, 8, 9);
    let theme = Theme::custom("Chained")
        .variant(ThemeVariant::Light)
        .palette(Palette::high_contrast())
        .colors(ThemeColors::light())
        .primary(primary)
        .background(background)
        .text(text)
        .build();

    assert_eq!(theme.name, "Chained");
    assert_eq!(theme.variant, ThemeVariant::Light);
    // Each color setter changes only its own color of the set given before
    assert_eq!(
        theme.palette,
        Palette {
            primary,
            ..Palette::high_contrast()
        }
    );
    assert_eq!(
        theme.colors,
        ThemeColors {
            background,
            text,
            ..ThemeColors::light()
        }
    );

    // A whole set given later replaces a color set before it
    let theme = Theme::custom("Later")
        .primary(primary)
        .palette(Palette::light())
        .background(background)
        .colors(ThemeColors::high_contrast())
        .build();
    assert_eq!(theme.palette, Palette::light());
    assert_eq!(theme.colors, ThemeColors::high_contrast());
}

// Themes (predefined) tests
#[test]
fn test_themes_dracula() {
    let theme = Themes::dracula();
    assert_eq!(theme.name, "Dracula");
    assert_eq!(theme.variant, ThemeVariant::Dark);
    assert_eq!(theme.palette.primary, Color::rgb(139, 233, 253));
}

#[test]
fn test_themes_nord() {
    let theme = Themes::nord();
    assert_eq!(theme.name, "Nord");
    assert_eq!(theme.variant, ThemeVariant::Dark);
    assert_eq!(theme.palette.primary, Color::rgb(136, 192, 208));
}

#[test]
fn test_themes_monokai() {
    let theme = Themes::monokai();
    assert_eq!(theme.name, "Monokai");
    assert_eq!(theme.variant, ThemeVariant::Dark);
    assert_eq!(theme.palette.primary, Color::rgb(102, 217, 239));
}

#[test]
fn test_themes_solarized_dark() {
    let theme = Themes::solarized_dark();
    assert_eq!(theme.name, "Solarized Dark");
    assert_eq!(theme.variant, ThemeVariant::Dark);
    assert_eq!(theme.palette.primary, Color::rgb(38, 139, 210));
}

#[test]
fn test_themes_solarized_light() {
    let theme = Themes::solarized_light();
    assert_eq!(theme.name, "Solarized Light");
    assert_eq!(theme.variant, ThemeVariant::Light);
    assert_eq!(theme.palette.primary, Color::rgb(38, 139, 210));
}

// ThemeManager tests
#[test]
fn test_theme_manager_default_is_new() {
    let manager = ThemeManager::default();
    assert_eq!(manager.current_id(), "dark");
    assert_eq!(manager.theme_ids(), ThemeManager::new().theme_ids());
}

#[test]
fn test_theme_manager_with_theme_invalid() {
    let manager = ThemeManager::with_theme("nonexistent");
    // Should fall back to default
    assert_eq!(manager.current_id(), "dark");
}

#[test]
fn test_theme_manager_toggle_dark_light() {
    let mut manager = ThemeManager::new();
    assert_eq!(manager.current_id(), "dark");
    manager.toggle_dark_light();
    assert_eq!(manager.current_id(), "light");
    manager.toggle_dark_light();
    assert_eq!(manager.current_id(), "dark");
}

#[test]
fn test_theme_manager_set_dark_light_theme() {
    let mut manager = ThemeManager::new();
    manager.register("custom_dark", Theme::dark());
    manager.register("custom_light", Theme::light());
    manager.set_dark_theme("custom_dark");
    manager.set_light_theme("custom_light");

    manager.toggle_dark_light();
    assert_eq!(manager.current_id(), "custom_light");
    manager.toggle_dark_light();
    assert_eq!(manager.current_id(), "custom_dark");
}

#[test]
fn test_theme_manager_cycle_goes_to_the_next_id() {
    let mut manager = ThemeManager::new();
    // Ids in sorted order: dark, dracula, high_contrast, light, ...
    manager.cycle();
    assert_eq!(manager.current_id(), "dracula");
    manager.cycle();
    assert_eq!(manager.current_id(), "high_contrast");
}

#[test]
fn test_theme_manager_cycle_wraps() {
    let mut manager = ThemeManager::new();
    let first = manager.current_id().to_string();
    // Cycle through all themes
    for _ in 0..manager.len() {
        manager.cycle();
    }
    // Should be back to the first theme
    assert_eq!(manager.current_id(), first);
}

// SharedTheme tests
#[test]
fn test_shared_theme_default() {
    let shared = SharedTheme::default();
    assert_eq!(shared.current_id(), "dark");
    assert_eq!(shared.current(), Theme::dark());
}

#[test]
fn test_shared_theme_with_theme() {
    let shared = SharedTheme::with_theme("light");
    assert_eq!(shared.current_id(), "light");
    assert_eq!(shared.current(), Theme::light());
    // An unknown id falls back to dark
    assert_eq!(SharedTheme::with_theme("nonexistent").current_id(), "dark");
}

#[test]
fn test_shared_theme_set_theme_invalid_keeps_the_theme() {
    let shared = SharedTheme::with_theme("nord");
    assert!(!shared.set_theme("nonexistent"));
    assert_eq!(shared.current_id(), "nord");
}

#[test]
fn test_shared_theme_toggle_dark_light() {
    let shared = SharedTheme::new();
    assert_eq!(shared.current_id(), "dark");
    shared.toggle_dark_light();
    assert_eq!(shared.current_id(), "light");
    shared.toggle_dark_light();
    assert_eq!(shared.current_id(), "dark");
}

#[test]
fn test_shared_theme_clones_share_one_manager() {
    let shared = SharedTheme::new();
    let cloned = shared.clone();
    assert!(cloned.set_theme("nord"));
    assert_eq!(shared.current_id(), "nord");
    shared.register("mine", Theme::light());
    assert!(cloned.theme_ids().iter().any(|id| id == "mine"));
}
