//! Signal-based theme system for reactive theme switching
//!
//! Provides a reactive theme system where theme changes automatically
//! trigger UI updates through the Signal system.
//!
//! # Example
//!
//! ```rust
//! use revue::prelude::effect;
//! use revue::style::{set_theme, use_theme, Themes};
//! use std::sync::{Arc, Mutex};
//!
//! // Get the current theme as a reactive signal
//! let theme = use_theme();
//!
//! // Theme changes trigger reactive updates
//! let seen = Arc::new(Mutex::new(Vec::new()));
//! let _on_theme = {
//!     let seen = seen.clone();
//!     effect(move || {
//!         let current = theme.get();
//!         println!("Theme changed to: {}", current.name);
//!         seen.lock().unwrap().push(current.name.clone());
//!     })
//! };
//!
//! // Change theme (triggers all effects)
//! set_theme(Themes::nord());
//! assert_eq!(seen.lock().unwrap().last(), Some(&Themes::nord().name));
//! ```

use super::theme::{Theme, ThemeManager};
use crate::reactive::{signal, Signal};
use crate::utils::lock::lock_or_recover;
use std::cell::RefCell;
use std::sync::{Arc, Mutex, OnceLock};

// ─────────────────────────────────────────────────────────────────────────────
// Thread-local Theme Signal
// ─────────────────────────────────────────────────────────────────────────────

thread_local! {
    /// Thread-local theme signal (Signal uses Rc internally, so not Send+Sync)
    static THEME_SIGNAL: RefCell<Option<Signal<Theme>>> = const { RefCell::new(None) };
}

/// Global theme manager for registration (this IS Send+Sync safe)
static THEME_MANAGER: OnceLock<Arc<Mutex<ThemeManager>>> = OnceLock::new();

/// Get or create the thread-local theme signal
fn get_theme_signal() -> Signal<Theme> {
    THEME_SIGNAL.with(|cell| {
        let mut opt = cell.borrow_mut();
        if opt.is_none() {
            *opt = Some(signal(Theme::dark()));
        }
        opt.as_ref().unwrap().clone()
    })
}

/// Get or create the global theme manager
fn get_theme_manager() -> Arc<Mutex<ThemeManager>> {
    THEME_MANAGER
        .get_or_init(|| Arc::new(Mutex::new(ThemeManager::new())))
        .clone()
}

// ─────────────────────────────────────────────────────────────────────────────
// Public API
// ─────────────────────────────────────────────────────────────────────────────

/// Get the current theme as a reactive signal
///
/// The returned signal automatically updates when the theme changes,
/// triggering any effects or computed values that depend on it.
///
/// # Example
///
/// ```rust
/// use revue::prelude::effect;
/// use revue::style::{set_theme, use_theme, Themes};
///
/// let theme = use_theme();
///
/// // Read current theme
/// let current = theme.get();
/// println!("Using theme: {}", current.name);
///
/// // React to theme changes
/// let _on_theme = effect(move || {
///     let t = theme.get();
///     println!("Background is now {:?}", t.colors.background);
/// });
/// set_theme(Themes::nord());
/// assert_eq!(use_theme().get().name, Themes::nord().name);
/// ```
pub fn use_theme() -> Signal<Theme> {
    get_theme_signal()
}

/// Set the current theme
///
/// This triggers reactive updates to all components using `use_theme()`.
///
/// # Example
///
/// ```rust
/// use revue::style::{set_theme, use_theme, Themes};
///
/// set_theme(Themes::dracula());
/// assert_eq!(use_theme().get().name, Themes::dracula().name);
/// ```
pub fn set_theme(theme: Theme) {
    get_theme_signal().set(theme);
}

/// Set theme by ID
///
/// Uses the theme manager to look up a registered theme by ID.
/// Returns `true` if the theme was found and set.
///
/// # Example
///
/// ```rust
/// use revue::style::{set_theme_by_id, use_theme, Themes};
///
/// assert!(set_theme_by_id("nord"));
/// assert_eq!(use_theme().get().name, Themes::nord().name);
/// assert!(!set_theme_by_id("no-such-theme"));
/// ```
pub fn set_theme_by_id(id: &str) -> bool {
    let manager = get_theme_manager();
    let mut guard = lock_or_recover(&manager);

    if let Some(theme) = guard.get(id) {
        let theme = theme.clone();
        // Keep the manager on this id too, so `cycle_theme` goes on from it
        guard.set_theme(id);
        drop(guard); // Release lock before setting signal
        get_theme_signal().set(theme);
        true
    } else {
        false
    }
}

/// Toggle between dark and light themes
///
/// Switches to light theme if currently dark, and vice versa.
///
/// # Example
///
/// ```rust
/// use revue::style::{toggle_theme, use_theme};
///
/// assert!(use_theme().get().is_dark()); // the default theme is dark
/// toggle_theme(); // Dark -> Light
/// assert!(use_theme().get().is_light());
/// toggle_theme(); // Light -> Dark
/// assert!(use_theme().get().is_dark());
/// ```
pub fn toggle_theme() {
    let signal = get_theme_signal();
    let current = signal.get();

    let new_theme = if current.is_dark() {
        Theme::light()
    } else {
        Theme::dark()
    };

    signal.set(new_theme);
}

/// Cycle through available themes
///
/// Cycles to the next registered theme, in [`theme_ids`] order (sorted by
/// id), back to the first after the last.
///
/// It goes on from the theme [`use_theme`] holds, however it was set
/// ([`set_theme`], [`set_theme_by_id`], [`toggle_theme`]): from the id set by
/// [`set_theme_by_id`], or else from the first id (in [`theme_ids`] order)
/// registered with an equal theme. A theme that is not registered has no
/// place in the order; cycling then goes on from the last registered theme
/// reached by `set_theme_by_id` or `cycle_theme` (`"dark"` before either).
///
/// # Example
///
/// ```rust
/// use revue::style::{cycle_theme, theme_ids, use_theme, Themes};
///
/// // Registered ids are sorted: "dark", "dracula", ...
/// assert_eq!(&theme_ids()[..2], ["dark", "dracula"]);
/// cycle_theme(); // Switches to next registered theme
/// assert_eq!(use_theme().get().name, Themes::dracula().name);
/// ```
pub fn cycle_theme() {
    let shown = get_theme_signal().get();
    let manager = get_theme_manager();
    let mut guard = lock_or_recover(&manager);

    // `set_theme` and `toggle_theme` set only the signal: find the shown
    // theme's id so the cycle goes on from it
    if *guard.current() != shown {
        let id = guard
            .themes()
            .filter(|(_, theme)| **theme == shown)
            .map(|(id, _)| id)
            .min()
            .map(str::to_string);
        if let Some(id) = id {
            guard.set_theme(id);
        }
    }
    guard.cycle();
    let theme = guard.current().clone();
    drop(guard);

    get_theme_signal().set(theme);
}

/// Get list of available theme IDs, sorted by id (the same order on every
/// run)
///
/// # Example
///
/// ```rust
/// use revue::style::theme_ids;
///
/// for id in theme_ids() {
///     println!("Available: {}", id);
/// }
/// assert!(theme_ids().iter().any(|id| id == "nord"));
/// ```
pub fn theme_ids() -> Vec<String> {
    let manager = get_theme_manager();
    let guard = lock_or_recover(&manager);
    guard
        .theme_ids()
        .into_iter()
        .map(|s| s.to_string())
        .collect()
}

/// Register a custom theme
///
/// # Example
///
/// ```rust
/// use revue::style::{register_theme, set_theme_by_id, use_theme, Color, Theme};
///
/// let custom = Theme::custom("my-theme")
///     .primary(Color::rgb(255, 100, 100))
///     .build();
///
/// register_theme("my-theme", custom);
/// assert!(set_theme_by_id("my-theme"));
/// assert_eq!(use_theme().get().palette.primary, Color::rgb(255, 100, 100));
/// ```
pub fn register_theme(id: impl Into<String>, theme: Theme) {
    let manager = get_theme_manager();
    let mut guard = lock_or_recover(&manager);
    guard.register(id, theme);
}

/// Get a theme by ID without setting it
pub fn get_theme(id: &str) -> Option<Theme> {
    let manager = get_theme_manager();
    let guard = lock_or_recover(&manager);
    guard.get(id).cloned()
}

// ─────────────────────────────────────────────────────────────────────────────
// Theme CSS Variables
// ─────────────────────────────────────────────────────────────────────────────

/// Generate CSS variables for a theme
///
/// Returns a CSS string with `:root` variables that can be merged
/// into a stylesheet for theming support. Colors are `#rrggbb`, or
/// `rgba(r, g, b, a)` when not opaque; the name is a CSS string, with `"`,
/// `\`, `;`, `{`, `}` and control characters escaped (`\22 `).
///
/// # Example
///
/// ```rust
/// use revue::style::{theme_to_css_variables, Themes};
///
/// let css = theme_to_css_variables(&Themes::dracula());
/// // Returns:
/// // :root {
/// //   --theme-bg: #282a36;
/// //   --theme-surface: #44475a;
/// //   ...
/// // }
/// assert!(css.starts_with(":root {"));
/// assert!(css.contains("--theme-bg: #282a36;"));
/// assert!(css.contains("--theme-surface: #44475a;"));
/// ```
pub fn theme_to_css_variables(theme: &Theme) -> String {
    use crate::style::Color;

    // `#rrggbb` when opaque; `rgba()` keeps the alpha otherwise, with three
    // places, which round back to the same byte
    fn color_to_css(color: &Color) -> String {
        if color.a == u8::MAX {
            format!("#{:02x}{:02x}{:02x}", color.r, color.g, color.b)
        } else {
            let alpha = (f32::from(color.a) / 255.0 * 1000.0).round() / 1000.0;
            format!("rgba({}, {}, {}, {alpha})", color.r, color.g, color.b)
        }
    }

    // A CSS string body: `"`, `\` and control characters as hex escapes
    // (`\22 `), so no character of the name ends the string. `;`, `{` and
    // `}` too: the `:root` parser ends a variable at them even in a string
    fn css_string(text: &str) -> String {
        let mut out = String::with_capacity(text.len());
        for c in text.chars() {
            match c {
                '\0' => out.push('\u{FFFD}'),
                '"' | '\\' | ';' | '{' | '}' | '\u{1}'..='\u{1f}' | '\u{7f}' => {
                    out.push_str(&format!("\\{:x} ", u32::from(c)));
                }
                c => out.push(c),
            }
        }
        out
    }

    format!(
        r#":root {{
  --theme-name: "{}";
  --theme-bg: {};
  --theme-surface: {};
  --theme-text: {};
  --theme-text-muted: {};
  --theme-border: {};
  --theme-divider: {};
  --theme-selection: {};
  --theme-selection-text: {};
  --theme-focus: {};
  --theme-primary: {};
  --theme-secondary: {};
  --theme-success: {};
  --theme-warning: {};
  --theme-error: {};
  --theme-info: {};
}}"#,
        css_string(&theme.name),
        color_to_css(&theme.colors.background),
        color_to_css(&theme.colors.surface),
        color_to_css(&theme.colors.text),
        color_to_css(&theme.colors.text_muted),
        color_to_css(&theme.colors.border),
        color_to_css(&theme.colors.divider),
        color_to_css(&theme.colors.selection),
        color_to_css(&theme.colors.selection_text),
        color_to_css(&theme.colors.focus),
        color_to_css(&theme.palette.primary),
        color_to_css(&theme.palette.secondary),
        color_to_css(&theme.palette.success),
        color_to_css(&theme.palette.warning),
        color_to_css(&theme.palette.error),
        color_to_css(&theme.palette.info),
    )
}
