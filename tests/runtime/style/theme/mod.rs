//! Theme tests

use revue::style::{
    cycle_theme, get_theme, register_theme, set_theme, set_theme_by_id, shared_theme, theme_ids,
    theme_manager, toggle_theme, use_theme, Color, Palette, SharedTheme, Theme, ThemeColors,
    ThemeManager, ThemeVariant, Themes,
};
use serial_test::serial;

#[test]
fn test_theme_dark() {
    let theme = Theme::dark();
    assert_eq!(theme.name, "Dark");
    assert!(theme.is_dark());
    assert!(!theme.is_light());
}

#[test]
fn test_theme_light() {
    let theme = Theme::light();
    assert_eq!(theme.name, "Light");
    assert!(theme.is_light());
    assert!(!theme.is_dark());
}

#[test]
fn test_theme_high_contrast() {
    let theme = Theme::high_contrast();
    assert_eq!(theme.name, "High Contrast");
    assert_eq!(theme.variant, ThemeVariant::HighContrast);
}

#[test]
fn test_theme_builder() {
    let theme = Theme::custom("My Theme")
        .variant(ThemeVariant::Dark)
        .primary(Color::RED)
        .build();

    assert_eq!(theme.name, "My Theme");
    assert_eq!(theme.palette.primary, Color::RED);
}

#[test]
fn test_palette_dark() {
    let palette = Palette::dark();
    assert_ne!(palette.primary, Color::BLACK);
}

#[test]
fn test_palette_light() {
    let palette = Palette::light();
    assert_ne!(palette.primary, Color::BLACK);
}

#[test]
fn test_theme_colors_dark() {
    let colors = ThemeColors::dark();
    assert_ne!(colors.background, Color::WHITE);
}

#[test]
fn test_theme_colors_light() {
    let colors = ThemeColors::light();
    assert_ne!(colors.text, Color::WHITE);
}

#[test]
fn test_themes_dracula() {
    let theme = Themes::dracula();
    assert_eq!(theme.name, "Dracula");
}

#[test]
fn test_themes_nord() {
    let theme = Themes::nord();
    assert_eq!(theme.name, "Nord");
}

#[test]
fn test_themes_monokai() {
    let theme = Themes::monokai();
    assert_eq!(theme.name, "Monokai");
}

#[test]
fn test_themes_solarized() {
    let dark = Themes::solarized_dark();
    let light = Themes::solarized_light();

    assert!(dark.is_dark());
    assert!(light.is_light());
}

#[test]
fn test_theme_manager_new() {
    let manager = ThemeManager::new();
    assert_eq!(manager.current_id(), "dark");
    assert!(manager.has_theme("dark"));
    assert!(manager.has_theme("light"));
    assert!(manager.has_theme("dracula"));
}

#[test]
fn test_theme_manager_set_theme() {
    let mut manager = ThemeManager::new();
    assert!(manager.set_theme("nord"));
    assert_eq!(manager.current_id(), "nord");
    assert_eq!(manager.current().name, "Nord");
}

#[test]
fn test_theme_manager_tells_each_listener_the_new_theme() {
    use std::sync::{Arc, Mutex};
    let mut manager = ThemeManager::new();
    let seen = Arc::new(Mutex::new(Vec::new()));
    for tag in ["a", "b"] {
        let seen = Arc::clone(&seen);
        manager.on_change(move |theme| seen.lock().unwrap().push(format!("{tag}:{}", theme.name)));
    }
    assert!(manager.set_theme("nord"));
    // An unknown id changes nothing, so nobody hears of it
    assert!(!manager.set_theme("nonexistent"));
    assert_eq!(*seen.lock().unwrap(), ["a:Nord", "b:Nord"]);
}

#[test]
fn test_theme_manager_keeps_the_current_theme_when_every_theme_is_unregistered() {
    let mut manager = ThemeManager::new();
    let ids: Vec<String> = manager
        .theme_ids()
        .iter()
        .map(|id| id.to_string())
        .collect();
    for id in &ids {
        let removed = manager.unregister(id);
        assert_eq!(removed.is_none(), id == "dark", "{id}");
    }
    // The current theme cannot go, so a manager is never empty
    assert_eq!(manager.theme_ids(), ["dark"]);
    assert_eq!(manager.len(), 1);
    assert!(!manager.is_empty());
}

#[test]
fn test_theme_manager_set_invalid() {
    let mut manager = ThemeManager::new();
    assert!(!manager.set_theme("nonexistent"));
    assert_eq!(manager.current_id(), "dark");
}

#[test]
fn test_theme_manager_toggle() {
    let mut manager = ThemeManager::new();
    assert!(manager.current().is_dark());

    manager.toggle_dark_light();
    assert!(manager.current().is_light());

    manager.toggle_dark_light();
    assert!(manager.current().is_dark());
}

#[test]
fn test_theme_manager_register() {
    let mut manager = ThemeManager::new();
    let custom = Theme::custom("Custom").primary(Color::MAGENTA).build();

    manager.register("custom", custom);
    assert!(manager.has_theme("custom"));
    manager.set_theme("custom");
    assert_eq!(manager.current().name, "Custom");
}

#[test]
fn test_theme_manager_unregister() {
    let mut manager = ThemeManager::new();
    assert!(manager.unregister("dracula").is_some());
    assert!(!manager.has_theme("dracula"));
}

#[test]
fn test_theme_manager_unregister_current() {
    let mut manager = ThemeManager::new();
    assert!(manager.unregister("dark").is_none());
    assert!(manager.has_theme("dark"));
}

#[test]
fn test_theme_manager_cycle() {
    let mut manager = ThemeManager::new();
    let initial = manager.current_id().to_string();

    manager.cycle();
    let after_cycle = manager.current_id().to_string();

    assert_ne!(initial, after_cycle);
}

#[test]
fn test_theme_manager_len() {
    let manager = ThemeManager::new();
    assert_eq!(manager.len(), 8);
    assert!(!manager.is_empty());
}

#[test]
fn test_theme_manager_with_theme() {
    let manager = ThemeManager::with_theme("dracula");
    assert_eq!(manager.current_id(), "dracula");
}

#[test]
fn test_shared_theme() {
    let shared = SharedTheme::new();
    assert_eq!(shared.current_id(), "dark");

    shared.set_theme("light");
    assert_eq!(shared.current_id(), "light");
}

#[test]
fn test_shared_theme_cycles_registers_and_lists_its_themes() {
    let shared = SharedTheme::new();
    let ids = shared.theme_ids();
    assert_eq!(ids.len(), 8);
    for id in ["dark", "light", "dracula", "nord"] {
        assert!(ids.iter().any(|i| i == id), "{id} in {ids:?}");
    }

    // cycle moves to the next id in that list
    let at = ids.iter().position(|i| *i == shared.current_id()).unwrap();
    shared.cycle();
    assert_eq!(shared.current_id(), ids[(at + 1) % ids.len()]);

    shared.register("mine", Theme::light());
    assert!(shared.theme_ids().iter().any(|i| i == "mine"));
    assert!(shared.set_theme("mine"));
    assert_eq!(shared.current_id(), "mine");
}

#[test]
fn test_each_palette_and_color_set_is_its_own() {
    // Default is the dark set; the others differ from it and each other
    assert_eq!(Palette::default(), Palette::dark());
    assert_ne!(Palette::light(), Palette::dark());
    assert_ne!(Palette::high_contrast(), Palette::dark());
    assert_ne!(Palette::high_contrast(), Palette::light());
    assert_eq!(ThemeColors::default(), ThemeColors::dark());
    assert_ne!(ThemeColors::light(), ThemeColors::dark());
    assert_ne!(ThemeColors::high_contrast(), ThemeColors::dark());
    assert_ne!(ThemeColors::high_contrast(), ThemeColors::light());
    // The built-in themes use them
    assert_eq!(Theme::light().palette, Palette::light());
    assert_eq!(Theme::high_contrast().palette, Palette::high_contrast());
    assert_eq!(Theme::high_contrast().colors, ThemeColors::high_contrast());
}

#[test]
fn test_shared_theme_toggle() {
    let shared = SharedTheme::new();
    assert!(shared.current().is_dark());

    shared.toggle_dark_light();
    assert!(shared.current().is_light());
}

#[test]
fn test_theme_manager_helper() {
    let manager = theme_manager();
    assert!(!manager.is_empty());
}

#[test]
fn test_shared_theme_helper() {
    let shared = shared_theme();
    assert_eq!(shared.current_id(), "dark");
}

// =========================================================================
// cycle_theme goes on from the theme use_theme holds (#1748)
// =========================================================================

/// The registered id after `id` in `theme_ids` order, wrapping
fn next_id(id: &str) -> String {
    let ids = theme_ids();
    let i = ids.iter().position(|x| x == id).unwrap();
    ids[(i + 1) % ids.len()].clone()
}

fn shown_is(id: &str) {
    assert_eq!(use_theme().get(), get_theme(id).unwrap(), "expected {id}");
}

#[test]
#[serial]
fn cycle_theme_goes_on_from_set_theme_by_id() {
    // Every registered id, the last one included (wraps to the first)
    for id in theme_ids() {
        assert!(set_theme_by_id(&id));
        cycle_theme();
        shown_is(&next_id(&id));
    }
    // An unknown id changes neither the theme nor where cycling goes on
    set_theme_by_id("nord");
    assert!(!set_theme_by_id("no-such-theme"));
    shown_is("nord");
    cycle_theme();
    shown_is(&next_id("nord"));
    set_theme_by_id("dark");
}

#[test]
#[serial]
fn cycle_theme_goes_on_from_set_theme_and_toggle_theme() {
    // set_theme with a registered theme's value
    set_theme(Themes::nord());
    cycle_theme();
    shown_is(&next_id("nord"));

    // toggle_theme from a dark theme shows Theme::light ("light")
    set_theme_by_id("dracula");
    toggle_theme();
    cycle_theme();
    shown_is(&next_id("light"));

    // Two ids with an equal theme: cycling goes on from the id that was set
    register_theme("zz-nord-copy", Themes::nord());
    set_theme_by_id("zz-nord-copy");
    cycle_theme();
    shown_is(&next_id("zz-nord-copy"));
    // set by value: the first such id in theme_ids order
    set_theme(Themes::nord());
    cycle_theme();
    shown_is(&next_id("nord"));
    set_theme_by_id("dark");
}

#[test]
#[serial]
fn cycle_theme_after_an_unregistered_theme_goes_on_from_the_last_registered_one() {
    set_theme_by_id("monokai");
    set_theme(Theme::custom("not registered").build());
    cycle_theme();
    shown_is(&next_id("monokai"));
    set_theme_by_id("dark");
}

#[test]
fn test_cycle_dark_without_dark_themes_stays() {
    let mut manager = ThemeManager::new();
    assert!(manager.set_theme("light"));
    for id in ["dark", "dracula", "monokai", "nord", "solarized_dark"] {
        assert!(manager.unregister(id).is_some(), "{id}");
    }
    manager.cycle_dark();
    assert_eq!(manager.current_id(), "light");
}

#[test]
fn test_cycle_light_without_light_themes_stays() {
    let mut manager = ThemeManager::new();
    assert_eq!(manager.current_id(), "dark");
    let lights: Vec<String> = manager
        .themes()
        .filter(|(_, t)| t.is_light())
        .map(|(id, _)| id.to_string())
        .collect();
    assert!(!lights.is_empty());
    for id in lights {
        assert!(manager.unregister(&id).is_some());
    }
    manager.cycle_light();
    assert_eq!(manager.current_id(), "dark");
}

#[test]
fn test_cycle_dark_and_light_go_on_within_their_kind() {
    let mut manager = ThemeManager::new();
    // From a theme of the same kind, the next one in id order
    manager.cycle_dark();
    assert_eq!(manager.current_id(), "dracula");
    manager.set_theme("solarized_dark");
    manager.cycle_dark();
    assert_eq!(manager.current_id(), "dark");
    manager.set_theme("light");
    manager.cycle_light();
    assert_eq!(manager.current_id(), "solarized_light");
    manager.cycle_light();
    assert_eq!(manager.current_id(), "light");
}

#[test]
fn test_cycle_into_the_other_kind_starts_at_its_first_theme() {
    let mut manager = ThemeManager::new();
    assert_eq!(manager.current_id(), "dark");
    manager.cycle_light();
    assert_eq!(manager.current_id(), "light");
    manager.cycle_dark();
    assert_eq!(manager.current_id(), "dark");
    // From a light theme other than the first one
    manager.set_theme("solarized_light");
    manager.cycle_dark();
    assert_eq!(manager.current_id(), "dark");
}

#[test]
#[serial]
fn test_toggle_theme_from_light_goes_dark() {
    set_theme(Theme::light());
    toggle_theme();
    assert!(use_theme().get().is_dark());
    assert_eq!(use_theme().get().name, Theme::dark().name);
    set_theme_by_id("dark");
}
