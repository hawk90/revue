//! Integration tests for Color and related style APIs

mod blend_properties;
mod properties;

use revue::style::Color;
use revue::testing::PipelineHarness;
use revue::utils::color::{
    adjust_hue, blend, blend_alpha, contrast_color, darken, fade, gradient, gradient_at, grayscale,
    hsl_to_rgb, invert, lighten, rgb_to_hsl,
};
use revue::widget::{ColorPicker, Text};
// =============================================================================
// Tests for revue::utils::color module
// =============================================================================

#[test]
fn test_utils_blend() {
    let white = Color::WHITE;
    let black = Color::BLACK;

    // 127.5 rounds up
    assert_eq!(blend(white, black, 0.5), Color::rgb(128, 128, 128));
    assert_eq!(blend(white, black, 1.0), white);
    assert_eq!(blend(white, black, 0.0), black);
    // The factor is clamped, and the foreground's alpha is kept
    assert_eq!(blend(white, black, 2.0), white);
    assert_eq!(
        blend(Color::rgba(255, 255, 255, 9), black, -1.0),
        Color::rgba(0, 0, 0, 9)
    );
}

#[test]
fn test_utils_darken() {
    let white = Color::WHITE;
    assert_eq!(darken(white, 0.5), Color::rgb(128, 128, 128));
    assert_eq!(
        darken(Color::rgb(200, 100, 50), 0.25),
        Color::rgb(150, 75, 38)
    );
    assert_eq!(darken(white, 1.0), Color::BLACK);
    assert_eq!(darken(white, 0.0), white);
}

#[test]
fn test_utils_lighten() {
    let black = Color::BLACK;
    assert_eq!(lighten(black, 0.5), Color::rgb(128, 128, 128));
    assert_eq!(
        lighten(Color::rgb(55, 155, 255), 0.25),
        Color::rgb(105, 180, 255)
    );
    assert_eq!(lighten(black, 1.0), Color::WHITE);
    assert_eq!(lighten(black, 0.0), black);
}

#[test]
fn test_contrast_color() {
    assert_eq!(contrast_color(Color::WHITE), Color::BLACK);
    assert_eq!(contrast_color(Color::BLACK), Color::WHITE);
}

#[test]
fn test_rgb_to_hsl() {
    assert_eq!(rgb_to_hsl(Color::RED), (0, 100, 50));
    assert_eq!(rgb_to_hsl(Color::GREEN), (120, 100, 50));
    assert_eq!(rgb_to_hsl(Color::BLUE), (240, 100, 50));
    // A gray has no hue and no saturation
    assert_eq!(rgb_to_hsl(Color::rgb(51, 51, 51)), (0, 0, 20));
}

#[test]
fn test_hsl_to_rgb() {
    let red = hsl_to_rgb(0, 100, 50);
    assert_eq!(red.r, 255);
    assert_eq!(red.g, 0);
    assert_eq!(red.b, 0);

    let green = hsl_to_rgb(120, 100, 50);
    assert_eq!(green.r, 0);
    assert_eq!(green.g, 255);
    assert_eq!(green.b, 0);
}

#[test]
fn test_grayscale() {
    // Luma weights 0.299, 0.587, 0.114, truncated
    assert_eq!(grayscale(Color::RED), Color::rgb(76, 76, 76));
    assert_eq!(grayscale(Color::GREEN), Color::rgb(149, 149, 149));
    assert_eq!(grayscale(Color::BLUE), Color::rgb(29, 29, 29));
}

#[test]
fn test_invert() {
    let inverted = invert(Color::BLACK);
    assert_eq!(inverted, Color::WHITE);

    let inverted = invert(Color::WHITE);
    assert_eq!(inverted, Color::BLACK);
}

#[test]
fn test_gradient() {
    assert_eq!(
        gradient(Color::BLACK, Color::WHITE, 5),
        vec![
            Color::BLACK,
            Color::rgb(64, 64, 64),
            Color::rgb(128, 128, 128),
            Color::rgb(191, 191, 191),
            Color::WHITE,
        ]
    );
    assert_eq!(gradient(Color::BLACK, Color::WHITE, 1), vec![Color::BLACK]);
    assert!(gradient(Color::BLACK, Color::WHITE, 0).is_empty());
}

#[test]
fn test_adjust_hue() {
    assert_eq!(adjust_hue(Color::RED, 120), Color::GREEN);
    // Negative degrees wrap around
    assert_eq!(adjust_hue(Color::RED, -120), Color::BLUE);
}

// Alpha channel tests

#[test]
fn test_alpha_preserved_darken() {
    let color = Color::rgba(255, 128, 64, 128);
    let darkened = darken(color, 0.5);
    assert_eq!(darkened.a, 128); // Alpha preserved
}

#[test]
fn test_alpha_preserved_lighten() {
    let color = Color::rgba(0, 0, 0, 200);
    let lightened = lighten(color, 0.5);
    assert_eq!(lightened.a, 200); // Alpha preserved
}

#[test]
fn test_alpha_preserved_grayscale() {
    let color = Color::rgba(255, 0, 0, 100);
    let gray = grayscale(color);
    assert_eq!(gray.a, 100); // Alpha preserved
}

#[test]
fn test_alpha_preserved_invert() {
    let color = Color::rgba(100, 100, 100, 50);
    let inverted = invert(color);
    assert_eq!(inverted.a, 50); // Alpha preserved
}

#[test]
fn test_blend_alpha() {
    // Semi-transparent red over opaque blue: about half of each
    let fg = Color::rgba(255, 0, 0, 128);
    let bg = Color::rgba(0, 0, 255, 255);
    assert_eq!(blend_alpha(fg, bg), Color::rgba(128, 0, 127, 255));
    // Two transparent colors stay transparent
    assert_eq!(
        blend_alpha(Color::TRANSPARENT, Color::TRANSPARENT),
        Color::TRANSPARENT
    );
}

#[test]
fn test_blend_alpha_transparent() {
    let fg = Color::TRANSPARENT;
    let bg = Color::RED;
    let result = blend_alpha(fg, bg);
    assert_eq!(result, Color::RED); // Background shows through
}

#[test]
fn test_fade() {
    let color = Color::rgba(255, 255, 255, 200);
    let faded = fade(color, 0.5);
    assert_eq!(faded.a, 100); // Alpha halved
    assert_eq!(faded.r, 255); // RGB unchanged
}

#[test]
fn test_gradient_alpha() {
    let from = Color::rgba(255, 0, 0, 255); // opaque red
    let to = Color::rgba(0, 0, 255, 0); // transparent blue
    assert_eq!(
        gradient(from, to, 3),
        vec![from, Color::rgba(128, 0, 128, 128), to]
    );
}

#[test]
fn test_gradient_at() {
    let from = Color::BLACK;
    let to = Color::WHITE;

    assert_eq!(gradient_at(from, to, 0.5), Color::rgb(128, 128, 128));
    assert_eq!(gradient_at(from, to, 0.0), from);
    assert_eq!(gradient_at(from, to, 1.0), to);
    // t is clamped
    assert_eq!(gradient_at(from, to, -1.0), from);
    assert_eq!(gradient_at(from, to, 2.0), to);
}

fn css_color(value: &str) -> Option<Color> {
    let css = format!(".a {{ color: {value}; }}");
    let mut h = PipelineHarness::with_css(&css, 10, 1);
    h.draw(&Text::new("x").element_id("a").class("a"));
    h.computed_color("a")
}

#[test]
fn css_ignores_a_short_hex_with_non_ascii_characters() {
    assert_eq!(css_color("#€"), None); // 3 bytes, 1 char
    assert_eq!(css_color("#é1"), None);
}

#[test]
fn css_ignores_a_hex_with_a_sign() {
    assert_eq!(css_color("#+fffff"), None);
}

#[test]
fn css_still_reads_hex_colors() {
    assert_eq!(css_color("#f00"), Some(Color::rgb(255, 0, 0)));
    assert_eq!(css_color("#00ff00"), Some(Color::rgb(0, 255, 0)));
}

#[test]
fn color_picker_rejects_non_ascii_hex() {
    let mut picker = ColorPicker::new();
    let before = picker.get_color();
    assert!(!picker.set_hex("1é345"));
    assert!(!picker.set_hex("+12345"));
    assert_eq!(picker.get_color(), before);
    assert!(picker.set_hex("#123456"));
}
