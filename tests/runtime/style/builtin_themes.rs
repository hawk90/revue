//! The high-contrast themes show which widget has focus (#1758).
//!
//! They used to do it with `outline`, which the parser ignores, and only on
//! classes (`.button`) that built-in widgets do not carry - so a focused
//! widget looked the same as an unfocused one.

use revue::event::Key;
use revue::prelude::*;
use revue::style::{themes, Color};
use revue::testing::PipelineHarness;
use revue::widget::{Link, Select, Switch};

struct Theme {
    name: &'static str,
    css: &'static str,
    focus: Color,
    bg: Color,
}

fn high_contrast_themes() -> [Theme; 2] {
    [
        Theme {
            name: "high-contrast-dark",
            css: themes::high_contrast_dark::css(),
            focus: themes::high_contrast_dark::FOCUS,
            bg: themes::high_contrast_dark::BG_PRIMARY,
        },
        Theme {
            name: "high-contrast-light",
            css: themes::high_contrast_light::css(),
            focus: themes::high_contrast_light::FOCUS,
            bg: themes::high_contrast_light::BG_PRIMARY,
        },
    ]
}

type MakeWidget = fn() -> Box<dyn View>;

/// One focusable widget, then a line of text that never takes focus.
struct Form {
    widget: MakeWidget,
}

impl View for Form {
    fn render(&self, ctx: &mut RenderContext) {
        vstack()
            .child((self.widget)())
            .child(Text::new("hint"))
            .render(ctx);
    }
}

fn widgets() -> [(&'static str, MakeWidget); 6] {
    [
        ("Button", || Box::new(Button::new("Save"))),
        // With a value: the placeholder keeps a fixed gray (#1826).
        ("Input", || Box::new(Input::new().value("name"))),
        ("Checkbox", || Box::new(Checkbox::new("Agree"))),
        ("Select", || Box::new(Select::new().options(vec!["a", "b"]))),
        ("Switch", || Box::new(Switch::new().label("Wifi"))),
        ("Link", || {
            Box::new(Link::new("https://example.com").text("site"))
        }),
    ]
}

/// Cells on `row` painted with the given background.
fn cells_with_bg(h: &PipelineHarness, row: u16, bg: Color) -> usize {
    (0..h.buffer().width())
        .filter(|&x| h.buffer().get(x, row).is_some_and(|c| c.bg == Some(bg)))
        .count()
}

#[test]
fn a_focused_widget_is_painted_in_the_focus_color() {
    for theme in high_contrast_themes() {
        for (name, widget) in widgets() {
            let mut h = PipelineHarness::with_css(theme.css, 20, 4)
                .dom_from_render(true)
                .tab_navigation(true);
            let mut view = Form { widget };
            h.draw(&view);
            assert_eq!(
                cells_with_bg(&h, 0, theme.focus),
                0,
                "{}: {name} shows focus before it has it",
                theme.name
            );

            h.send(Event::Key(KeyEvent::new(Key::Tab)), &mut view);
            h.draw(&view);
            assert!(
                cells_with_bg(&h, 0, theme.focus) > 0,
                "{}: focused {name} is not painted in the focus color",
                theme.name
            );
            // The text on the focus color uses the page background, the pair
            // the contrast test below checks.
            let x = (0..h.buffer().width())
                .find(|&x| {
                    h.buffer()
                        .get(x, 0)
                        .is_some_and(|c| c.bg == Some(theme.focus) && c.symbol != ' ')
                })
                .unwrap_or_else(|| panic!("{}: no glyph on focused {name}", theme.name));
            assert_eq!(
                h.buffer().get(x, 0).and_then(|c| c.fg),
                Some(theme.bg),
                "{}: focused {name} text color",
                theme.name
            );
            // Only the focused widget: the hint row keeps the page color.
            assert_eq!(
                cells_with_bg(&h, 1, theme.focus),
                0,
                "{}: focus color leaked past {name}",
                theme.name
            );
        }
    }
}

/// A class the app puts on its own widget still gets the focus color, and
/// keeps it over the theme's plain `.button` rule.
#[test]
fn a_class_tagged_button_shows_focus() {
    struct Tagged;
    impl View for Tagged {
        fn render(&self, ctx: &mut RenderContext) {
            vstack()
                .child(Button::new("Save").class("button"))
                .render(ctx);
        }
    }
    for theme in high_contrast_themes() {
        let mut h = PipelineHarness::with_css(theme.css, 20, 3)
            .dom_from_render(true)
            .tab_navigation(true);
        h.draw(&Tagged);
        assert_eq!(cells_with_bg(&h, 0, theme.focus), 0, "{}", theme.name);
        h.send(Event::Key(KeyEvent::new(Key::Tab)), &mut Tagged);
        h.draw(&Tagged);
        assert!(cells_with_bg(&h, 0, theme.focus) > 0, "{}", theme.name);
    }
}

/// WCAG relative luminance.
fn luminance(c: Color) -> f64 {
    let lin = |v: u8| {
        let v = f64::from(v) / 255.0;
        if v <= 0.04045 {
            v / 12.92
        } else {
            ((v + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * lin(c.r) + 0.7152 * lin(c.g) + 0.0722 * lin(c.b)
}

fn contrast(a: Color, b: Color) -> f64 {
    let (hi, lo) = {
        let (x, y) = (luminance(a), luminance(b));
        if x > y {
            (x, y)
        } else {
            (y, x)
        }
    };
    (hi + 0.05) / (lo + 0.05)
}

/// The themes claim WCAG AAA, so text on the focus color needs 7:1.
#[test]
fn focused_text_meets_aaa_contrast() {
    for theme in high_contrast_themes() {
        let ratio = contrast(theme.focus, theme.bg);
        assert!(ratio >= 7.0, "{}: {ratio:.2}:1", theme.name);
    }
}

/// The `--focus` variable and the `FOCUS` constant name the same color.
#[test]
fn the_focus_constant_matches_the_css() {
    for theme in high_contrast_themes() {
        let hex = format!(
            "--focus: #{:02x}{:02x}{:02x};",
            theme.focus.r, theme.focus.g, theme.focus.b
        );
        assert!(theme.css.contains(&hex), "{}: {hex}", theme.name);
    }
}

fn hex(c: Color) -> String {
    format!("#{:02x}{:02x}{:02x}", c.r, c.g, c.b)
}

/// Each theme: its enum value, name, the first `:root` variable of its CSS
/// and the color constant that variable mirrors, and whether it is dark.
fn every_builtin_theme() -> [(
    themes::BuiltinTheme,
    &'static str,
    &'static str,
    Color,
    bool,
); 7] {
    use themes::*;
    [
        (
            BuiltinTheme::Dracula,
            "dracula",
            "--bg-primary",
            dracula::BG_PRIMARY,
            true,
        ),
        (
            BuiltinTheme::Nord,
            "nord",
            "--polar-night-0",
            nord::BG_PRIMARY,
            true,
        ),
        (
            BuiltinTheme::Monokai,
            "monokai",
            "--bg-primary",
            monokai::BG_PRIMARY,
            true,
        ),
        (
            BuiltinTheme::Gruvbox,
            "gruvbox",
            "--bg",
            gruvbox::BG_PRIMARY,
            true,
        ),
        (
            BuiltinTheme::Catppuccin,
            "catppuccin",
            "--base",
            catppuccin::BG_PRIMARY,
            true,
        ),
        (
            BuiltinTheme::HighContrastDark,
            "high-contrast-dark",
            "--bg-primary",
            high_contrast_dark::BG_PRIMARY,
            true,
        ),
        (
            BuiltinTheme::HighContrastLight,
            "high-contrast-light",
            "--bg-primary",
            high_contrast_light::BG_PRIMARY,
            false,
        ),
    ]
}

#[test]
fn each_builtin_theme_has_its_own_css_name_and_kind() {
    use revue::style::parse_css;

    let all = themes::BuiltinTheme::all();
    assert_eq!(all.len(), 7);
    for (theme, name, var, bg, dark) in every_builtin_theme() {
        assert!(all.contains(&theme), "{name} missing from all()");
        assert_eq!(theme.name(), name);
        assert_eq!(theme.is_dark(), dark, "{name}");
        let accessibility = name.starts_with("high-contrast");
        assert_eq!(theme.is_accessibility(), accessibility, "{name}");
        assert_eq!(
            themes::BuiltinTheme::accessibility().contains(&theme),
            accessibility,
            "{name}"
        );

        // The CSS is the theme's own file: its background variable holds the
        // same color as the theme's constant.
        let sheet = parse_css(theme.css()).unwrap_or_else(|e| panic!("{name}: {e}"));
        assert_eq!(sheet.variable(var), Some(hex(bg).as_str()), "{name} {var}");
    }
    assert_eq!(themes::BuiltinTheme::accessibility().len(), 2);
}

#[test]
fn each_theme_module_returns_the_css_its_enum_value_returns() {
    use themes::*;
    let pairs = [
        (dracula::css(), BuiltinTheme::Dracula),
        (nord::css(), BuiltinTheme::Nord),
        (monokai::css(), BuiltinTheme::Monokai),
        (gruvbox::css(), BuiltinTheme::Gruvbox),
        (catppuccin::css(), BuiltinTheme::Catppuccin),
        (high_contrast_dark::css(), BuiltinTheme::HighContrastDark),
        (high_contrast_light::css(), BuiltinTheme::HighContrastLight),
    ];
    for (css, theme) in pairs {
        assert!(css.contains(":root {"), "{}", theme.name());
        assert_eq!(css, theme.css(), "{}", theme.name());
    }
}

#[test]
fn theme_to_css_variables_writes_every_color_of_the_theme() {
    use revue::style::{parse_css, theme_to_css_variables, Themes};

    for theme in [Themes::dracula(), Themes::nord(), Themes::monokai()] {
        let css = theme_to_css_variables(&theme);
        let sheet = parse_css(&css).unwrap_or_else(|e| panic!("{}: {e}", theme.name));
        let name = format!("\"{}\"", theme.name);
        assert_eq!(sheet.variable("--theme-name"), Some(name.as_str()));
        let c = &theme.colors;
        let p = &theme.palette;
        for (var, color) in [
            ("--theme-bg", c.background),
            ("--theme-surface", c.surface),
            ("--theme-text", c.text),
            ("--theme-text-muted", c.text_muted),
            ("--theme-border", c.border),
            ("--theme-divider", c.divider),
            ("--theme-selection", c.selection),
            ("--theme-selection-text", c.selection_text),
            ("--theme-focus", c.focus),
            ("--theme-primary", p.primary),
            ("--theme-secondary", p.secondary),
            ("--theme-success", p.success),
            ("--theme-warning", p.warning),
            ("--theme-error", p.error),
            ("--theme-info", p.info),
        ] {
            assert_eq!(
                sheet.variable(var),
                Some(hex(color).as_str()),
                "{} {var}",
                theme.name
            );
        }
    }
}

/// `Themes::dracula()`, `nord()` and `monokai()` paint what the CSS file of the
/// same name paints: text, background, and the `.input` surface (#1931)
#[test]
fn a_theme_and_its_css_file_agree_on_text_background_and_surface() {
    use revue::style::Themes;
    for (name, css, theme) in [
        ("dracula", themes::dracula::css(), Themes::dracula()),
        ("nord", themes::nord::css(), Themes::nord()),
        ("monokai", themes::monokai::css(), Themes::monokai()),
    ] {
        let mut h = PipelineHarness::with_css(css, 10, 2);
        h.draw(
            &vstack()
                .child(Text::new("text").element_id("t"))
                .child(Text::new("input").element_id("i").class("input")),
        );
        let c = &theme.colors;
        assert_eq!(h.computed_color("t"), Some(c.text), "{name} text");
        let bg = |y| h.buffer().get(0, y).unwrap().bg;
        assert_eq!(bg(0), Some(c.background), "{name} background");
        assert_eq!(bg(1), Some(c.surface), "{name} surface");
    }
}

/// Nord's muted text is Nord's own comment gray, not Solarized's base1
#[test]
fn nord_muted_text_is_a_nord_color() {
    let nord = revue::style::Themes::nord();
    assert_eq!(nord.colors.text_muted, Color::rgb(0x61, 0x6e, 0x88));
    assert_eq!(nord.colors.text, themes::nord::SNOW_STORM_0);
}

/// The body of a CSS string with its quotes, unescaped as CSS does: `\` and
/// up to six hex digits, then one optional space, is that code point; `\`
/// and any other character is the character.
fn css_unquote(value: &str) -> String {
    let body = value
        .strip_prefix('"')
        .and_then(|v| v.strip_suffix('"'))
        .unwrap_or_else(|| panic!("not a string: {value}"));
    let mut out = String::new();
    let mut chars = body.chars().peekable();
    while let Some(c) = chars.next() {
        if c != '\\' {
            out.push(c);
            continue;
        }
        let mut hex = String::new();
        while hex.len() < 6 && chars.peek().is_some_and(|c| c.is_ascii_hexdigit()) {
            hex.push(chars.next().unwrap());
        }
        if hex.is_empty() {
            out.extend(chars.next());
        } else {
            out.push(char::from_u32(u32::from_str_radix(&hex, 16).unwrap()).unwrap());
            if chars.peek() == Some(&' ') {
                chars.next();
            }
        }
    }
    out
}

/// #1975: a name with a quote, a backslash, a newline or the characters
/// that end a declaration or a rule stays one string value
#[test]
fn theme_to_css_variables_escapes_the_name() {
    use revue::style::{parse_css, theme_to_css_variables, Themes};

    for name in [
        "say \"hi\"",
        "back\\slash",
        "two\nlines",
        "x\"; } .evil { color: red; } :root { --theme-bg: #000; --a: \"",
        "tab\tand\u{7f}del",
        "end\\",
        "plain name; with {braces}",
        "",
    ] {
        let mut theme = Themes::nord();
        theme.name = name.to_string();
        let css = theme_to_css_variables(&theme);
        let sheet = parse_css(&css).unwrap_or_else(|e| panic!("{name:?}: {e}"));
        let got = sheet.variable("--theme-name").unwrap();
        assert_eq!(css_unquote(got), name, "{css}");
        // Nothing got out of the string: no rule, and the colors as written
        assert!(sheet.rules.is_empty(), "{name:?}");
        assert_eq!(
            sheet.variable("--theme-bg"),
            Some(hex(theme.colors.background).as_str()),
            "{name:?}"
        );
    }
    // A NUL becomes U+FFFD, as CSS reads it
    let mut theme = Themes::nord();
    theme.name = "a\0b".to_string();
    let sheet = parse_css(&theme_to_css_variables(&theme)).unwrap();
    assert_eq!(
        css_unquote(sheet.variable("--theme-name").unwrap()),
        "a\u{FFFD}b"
    );
}

/// #1975: a color that is not opaque keeps its alpha; an opaque one stays
/// `#rrggbb`
#[test]
fn theme_to_css_variables_keeps_the_alpha() {
    use revue::style::{parse_css, theme_to_css_variables, Style, Themes};

    for alpha in 0..=u8::MAX {
        let mut theme = Themes::nord();
        theme.colors.selection = Color::rgba(10, 20, 30, alpha);
        let css = theme_to_css_variables(&theme) + " .x { background: var(--theme-selection); }";
        let sheet = parse_css(&css).unwrap();
        let value = sheet.variable("--theme-selection").unwrap();
        let style = sheet.apply(".x", &Style::default());
        assert_eq!(
            style.visual.background,
            Color::rgba(10, 20, 30, alpha),
            "{alpha}: {value}"
        );
        if alpha == 255 {
            assert_eq!(value, "#0a141e");
        }
    }
    let mut theme = Themes::nord();
    theme.colors.selection = Color::TRANSPARENT;
    let css = theme_to_css_variables(&theme);
    assert!(
        css.contains("--theme-selection: rgba(0, 0, 0, 0);"),
        "{css}"
    );
}
