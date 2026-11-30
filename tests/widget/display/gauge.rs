//! Gauge widget tests

use revue::layout::Rect;
use revue::render::Buffer;
use revue::style::Color;
use revue::widget::battery;
use revue::widget::gauge;
use revue::widget::percentage;
use revue::widget::traits::RenderContext;
use revue::widget::traits::View;
use revue::widget::Gauge;
use revue::widget::GaugeStyle;
use revue::widget::LabelPosition;

/// Foreground color of the first (filled) bar cell.
fn fill_color(g: &Gauge) -> Option<Color> {
    let mut buffer = Buffer::new(20, 1);
    let mut ctx = RenderContext::new(&mut buffer, Rect::new(0, 0, 20, 1));
    g.render(&mut ctx);
    buffer.get(0, 0).unwrap().fg
}

fn gauge_at(value: f64) -> Gauge {
    Gauge::new()
        .fill_color(Color::GREEN)
        .warning_color(Color::YELLOW)
        .critical_color(Color::RED)
        .value(value)
}

#[test]
fn test_value_range_equal_min_max() {
    // An empty range has no position in it: no division by zero
    let g = Gauge::new().value_range(50.0, 50.0, 50.0);
    assert_eq!(g.get_value(), 0.0);
}

#[test]
fn test_gauge_thresholds() {
    assert_eq!(
        fill_color(&gauge_at(0.3).thresholds(0.5, 0.8)),
        Some(Color::GREEN)
    );
    assert_eq!(
        fill_color(&gauge_at(0.6).thresholds(0.5, 0.8)),
        Some(Color::YELLOW)
    );
    assert_eq!(
        fill_color(&gauge_at(0.95).thresholds(0.5, 0.8)),
        Some(Color::RED)
    );

    let _g = Gauge::new().thresholds(0.7, 0.9);
    // Private fields - just verify it compiles
}

#[test]
fn test_gauge_thresholds_inclusive() {
    assert_eq!(
        fill_color(&gauge_at(0.5).thresholds(0.5, 0.8)),
        Some(Color::YELLOW)
    );
    assert_eq!(
        fill_color(&gauge_at(0.8).thresholds(0.5, 0.8)),
        Some(Color::RED)
    );
}

#[test]
fn test_thresholds_validation() {
    // Swapped thresholds are put back in order
    for v in [0.3, 0.6, 0.95] {
        assert_eq!(
            fill_color(&gauge_at(v).thresholds(0.8, 0.5)),
            fill_color(&gauge_at(v).thresholds(0.5, 0.8)),
        );
    }
}

#[test]
fn test_gauge_without_thresholds_uses_fill_color() {
    assert_eq!(fill_color(&gauge_at(0.99)), Some(Color::GREEN));
}

// ==================== Constructor Tests ====================

#[test]
fn test_gauge_new() {
    let g = Gauge::new();
    assert_eq!(g.get_value(), 0.0);
}

#[test]
fn test_gauge_default() {
    let g = Gauge::default();
    assert_eq!(g.get_value(), 0.0);
}

#[test]
fn test_gauge_helper() {
    let g = gauge().percent(50.0);
    assert_eq!(g.get_value(), 0.5);
}

#[test]
fn test_percentage_helper() {
    let g = percentage(75.0);
    assert_eq!(g.get_value(), 0.75);
}

#[test]
fn test_battery_helper() {
    let g = battery(80.0);
    assert_eq!(g.get_value(), 0.8);
}

// ==================== Value Tests ====================

#[test]
fn test_gauge_set_get_value() {
    let mut g = Gauge::new();
    g.set_value(0.8);
    assert_eq!(g.get_value(), 0.8);
}

#[test]
fn test_gauge_value() {
    let g = Gauge::new().value(0.5);
    assert_eq!(g.get_value(), 0.5);
}

#[test]
fn test_gauge_value_clamp() {
    // Values above 1.0 are clamped
    let g = Gauge::new().value(1.5);
    assert_eq!(g.get_value(), 1.0);

    // Values below 0.0 are clamped
    let g = Gauge::new().value(-0.5);
    assert_eq!(g.get_value(), 0.0);
}

#[test]
fn test_gauge_percent() {
    let g = Gauge::new().percent(50.0);
    assert_eq!(g.get_value(), 0.5);
}

#[test]
fn test_gauge_percent_clamp() {
    // Percent above 100 is clamped
    let g = Gauge::new().percent(150.0);
    assert_eq!(g.get_value(), 1.0);

    // Percent below 0 is clamped
    let g = Gauge::new().percent(-50.0);
    assert_eq!(g.get_value(), 0.0);
}

#[test]
fn test_gauge_value_range() {
    let g = Gauge::new().value_range(50.0, 0.0, 100.0);
    assert!((g.get_value() - 0.5).abs() < 0.001);
}

#[test]
fn test_gauge_value_range_bounds() {
    // At min
    let g = Gauge::new().value_range(0.0, 0.0, 100.0);
    assert_eq!(g.get_value(), 0.0);

    // At max
    let g = Gauge::new().value_range(100.0, 0.0, 100.0);
    assert_eq!(g.get_value(), 1.0);

    // Below min (clamped)
    let g = Gauge::new().value_range(-10.0, 0.0, 100.0);
    assert_eq!(g.get_value(), 0.0);

    // Above max (clamped)
    let g = Gauge::new().value_range(150.0, 0.0, 100.0);
    assert_eq!(g.get_value(), 1.0);
}

#[test]
fn test_gauge_value_range_swapped() {
    // If min > max, they should be swapped
    let g = Gauge::new().value_range(50.0, 100.0, 0.0);
    assert!((g.get_value() - 0.5).abs() < 0.001);
}

// ==================== Style Tests ====================

#[test]
fn test_gauge_style_default() {
    let style = GaugeStyle::default();
    assert_eq!(style, GaugeStyle::Bar);
}

#[test]
fn test_gauge_style_all_variants() {
    let _ = GaugeStyle::Bar;
    let _ = GaugeStyle::Battery;
    let _ = GaugeStyle::Thermometer;
    let _ = GaugeStyle::Arc;
    let _ = GaugeStyle::Circle;
    let _ = GaugeStyle::Vertical;
    let _ = GaugeStyle::Segments;
    let _ = GaugeStyle::Dots;
}

#[test]
fn test_gauge_style_builder() {
    let _g = Gauge::new().style(GaugeStyle::Battery);
    // Private field - just verify it compiles
}

// ==================== LabelPosition Tests ====================

#[test]
fn test_label_position_default() {
    let pos = LabelPosition::default();
    assert_eq!(pos, LabelPosition::Inside);
}

#[test]
fn test_label_position_all_variants() {
    let _ = LabelPosition::None;
    let _ = LabelPosition::Inside;
    let _ = LabelPosition::Left;
    let _ = LabelPosition::Right;
    let _ = LabelPosition::Above;
    let _ = LabelPosition::Below;
}

// ==================== Builder Tests ====================

#[test]
fn test_gauge_width() {
    let _g = Gauge::new().width(15);
    // Private field - just verify it compiles
}

#[test]
fn test_gauge_width_minimum() {
    let _g = Gauge::new().width(2);
    // Width should be clamped to min 4
}

#[test]
fn test_gauge_height() {
    let _g = Gauge::new().height(10);
    // Private field - just verify it compiles
}

#[test]
fn test_gauge_height_minimum() {
    let _g = Gauge::new().height(0);
    // Height should be clamped to min 1
}

#[test]
fn test_gauge_label() {
    let _g = Gauge::new().label("Custom Label");
    // Private field - just verify it compiles
}

#[test]
fn test_gauge_label_position() {
    let _g = Gauge::new().label_position(LabelPosition::Right);
    // Private field - just verify it compiles
}

#[test]
fn test_gauge_show_percent() {
    let _g = Gauge::new().show_percent(false);
    // Private field - just verify it compiles
}

#[test]
fn test_gauge_fill_color() {
    let _g = Gauge::new().fill_color(Color::CYAN);
    // Private field - just verify it compiles
}

#[test]
fn test_gauge_empty_color() {
    let _g = Gauge::new().empty_color(Color::rgb(80, 80, 80));
    // Private field - just verify it compiles
}

#[test]
fn test_gauge_border() {
    let _g = Gauge::new().border(Color::WHITE);
    // Private field - just verify it compiles
}

#[test]
fn test_gauge_warning_color() {
    let _g = Gauge::new().warning_color(Color::YELLOW);
    // Private field - just verify it compiles
}

#[test]
fn test_gauge_critical_color() {
    let _g = Gauge::new().critical_color(Color::RED);
    // Private field - just verify it compiles
}

#[test]
fn test_gauge_segments() {
    let _g = Gauge::new().segments(15);
    // Private field - just verify it compiles
}

#[test]
fn test_gauge_segments_minimum() {
    let _g = Gauge::new().segments(1);
    // Segments should be clamped to min 2
}

#[test]
fn test_gauge_title() {
    let _g = Gauge::new().title("CPU Usage");
    // Private field - just verify it compiles
}

#[test]
fn test_gauge_builder_chain() {
    let _g = Gauge::new()
        .value(0.75)
        .style(GaugeStyle::Battery)
        .width(20)
        .height(5)
        .label("75%")
        .label_position(LabelPosition::Right)
        .show_percent(false)
        .fill_color(Color::GREEN)
        .empty_color(Color::rgb(60, 60, 60))
        .border(Color::WHITE)
        .thresholds(0.5, 0.2)
        .warning_color(Color::YELLOW)
        .critical_color(Color::RED)
        .segments(12)
        .title("Battery");
    // Just verify it compiles
}

// ==================== Rendering Tests ====================

#[test]
fn test_gauge_render_all_styles() {
    let styles = [
        GaugeStyle::Bar,
        GaugeStyle::Battery,
        GaugeStyle::Thermometer,
        GaugeStyle::Arc,
        GaugeStyle::Circle,
        GaugeStyle::Vertical,
        GaugeStyle::Segments,
        GaugeStyle::Dots,
    ];

    for style in styles {
        let mut buffer = Buffer::new(30, 5);
        let area = Rect::new(0, 0, 30, 5);
        let mut ctx = RenderContext::new(&mut buffer, area);

        let g = Gauge::new().style(style).percent(50.0);
        g.render(&mut ctx);
    }
}

#[test]
fn test_gauge_with_title() {
    let mut buffer = Buffer::new(30, 3);
    let area = Rect::new(0, 0, 30, 3);
    let mut ctx = RenderContext::new(&mut buffer, area);

    let g = Gauge::new().title("CPU Usage").percent(75.0);
    g.render(&mut ctx);

    assert_eq!(buffer.get(0, 0).unwrap().symbol, 'C');
}

#[test]
fn test_gauge_with_label() {
    let mut buffer = Buffer::new(30, 3);
    let area = Rect::new(0, 0, 30, 3);
    let mut ctx = RenderContext::new(&mut buffer, area);

    let g = Gauge::new().label(format!("{}%", 75));
    g.render(&mut ctx);
    // Should render with custom label
}

// ==================== Edge Case Tests ====================

#[test]
fn test_gauge_zero_percent() {
    let g = Gauge::new().percent(0.0);
    assert_eq!(g.get_value(), 0.0);

    // Should render without panicking
    let mut buffer = Buffer::new(20, 3);
    let area = Rect::new(0, 0, 20, 3);
    let mut ctx = RenderContext::new(&mut buffer, area);
    g.render(&mut ctx);
}

#[test]
fn test_gauge_hundred_percent() {
    let g = Gauge::new().percent(100.0);
    assert_eq!(g.get_value(), 1.0);

    let mut buffer = Buffer::new(20, 3);
    let area = Rect::new(0, 0, 20, 3);
    let mut ctx = RenderContext::new(&mut buffer, area);
    g.render(&mut ctx);
}

#[test]
fn test_gauge_negative_value_clamped() {
    // Negative values should be clamped to 0
    let g = Gauge::new().percent(-50.0);
    assert_eq!(g.get_value(), 0.0);
}

#[test]
fn test_gauge_over_100_clamped() {
    // Values over 100 should be clamped to 1.0
    let g = Gauge::new().percent(150.0);
    assert_eq!(g.get_value(), 1.0);
}

#[test]
fn test_gauge_fractional_percent() {
    // Test fractional percentages
    let g = Gauge::new().percent(37.5);
    assert!((g.get_value() - 0.375).abs() < 0.001);

    let g = Gauge::new().percent(0.1);
    assert!((g.get_value() - 0.001).abs() < 0.0001);

    let g = Gauge::new().percent(99.9);
    assert!((g.get_value() - 0.999).abs() < 0.001);
}

#[test]
fn test_gauge_very_small_area() {
    // Test rendering in minimal space
    let mut buffer = Buffer::new(3, 1);
    let area = Rect::new(0, 0, 3, 1);
    let mut ctx = RenderContext::new(&mut buffer, area);

    let g = Gauge::new().percent(50.0);
    g.render(&mut ctx); // Should not panic
}

#[test]
fn test_gauge_zero_width() {
    // Test handling of zero width area
    let mut buffer = Buffer::new(0, 5);
    let area = Rect::new(0, 0, 0, 5);
    let mut ctx = RenderContext::new(&mut buffer, area);

    let g = Gauge::new().percent(50.0);
    g.render(&mut ctx); // Should handle gracefully
}

#[test]
fn test_gauge_zero_height() {
    // Test handling of zero height area
    let mut buffer = Buffer::new(20, 0);
    let area = Rect::new(0, 0, 20, 0);
    let mut ctx = RenderContext::new(&mut buffer, area);

    let g = Gauge::new().percent(50.0);
    g.render(&mut ctx); // Should handle gracefully
}

#[test]
fn test_gauge_long_title_truncation() {
    // Very long title should be handled
    let long_title = "This is a very long gauge title that might get truncated";
    let mut buffer = Buffer::new(20, 3);
    let area = Rect::new(0, 0, 20, 3);
    let mut ctx = RenderContext::new(&mut buffer, area);

    let g = Gauge::new().title(long_title).percent(50.0);
    g.render(&mut ctx); // Should handle without panic
}

#[test]
fn test_gauge_unicode_title() {
    // Test unicode characters in title
    let unicode_title = "📊 CPU 使用率";
    let mut buffer = Buffer::new(30, 3);
    let area = Rect::new(0, 0, 30, 3);
    let mut ctx = RenderContext::new(&mut buffer, area);

    let g = Gauge::new().title(unicode_title).percent(50.0);
    g.render(&mut ctx);
}

#[test]
fn test_gauge_set_value_boundary() {
    let mut g = Gauge::new();

    // Test setting values at boundaries
    g.set_value(0.0);
    assert_eq!(g.get_value(), 0.0);

    g.set_value(0.5);
    assert_eq!(g.get_value(), 0.5);

    g.set_value(1.0);
    assert_eq!(g.get_value(), 1.0);

    // Test clamping
    g.set_value(-0.5);
    assert_eq!(g.get_value(), 0.0);

    g.set_value(1.5);
    assert_eq!(g.get_value(), 1.0);
}

#[test]
fn test_gauge_value_boundary() {
    // Test value() method at boundaries (0.0 - 1.0 range)
    let g = Gauge::new().value(0.0);
    assert_eq!(g.get_value(), 0.0);

    let g = Gauge::new().value(0.5);
    assert_eq!(g.get_value(), 0.5);

    let g = Gauge::new().value(1.0);
    assert_eq!(g.get_value(), 1.0);

    // Test clamping
    let g = Gauge::new().value(-0.5);
    assert_eq!(g.get_value(), 0.0);

    let g = Gauge::new().value(1.5);
    assert_eq!(g.get_value(), 1.0);
}

#[test]
fn test_gauge_all_styles_at_boundaries() {
    let styles = [
        GaugeStyle::Bar,
        GaugeStyle::Battery,
        GaugeStyle::Thermometer,
        GaugeStyle::Arc,
        GaugeStyle::Circle,
        GaugeStyle::Vertical,
        GaugeStyle::Segments,
        GaugeStyle::Dots,
    ];

    for style in styles {
        // Test at 0%
        let mut buffer = Buffer::new(20, 3);
        let area = Rect::new(0, 0, 20, 3);
        let mut ctx = RenderContext::new(&mut buffer, area);
        Gauge::new().style(style).percent(0.0).render(&mut ctx);

        // Test at 100%
        let mut buffer = Buffer::new(20, 3);
        let area = Rect::new(0, 0, 20, 3);
        let mut ctx = RenderContext::new(&mut buffer, area);
        Gauge::new().style(style).percent(100.0).render(&mut ctx);

        // Test at 50%
        let mut buffer = Buffer::new(20, 3);
        let area = Rect::new(0, 0, 20, 3);
        let mut ctx = RenderContext::new(&mut buffer, area);
        Gauge::new().style(style).percent(50.0).render(&mut ctx);
    }
}

#[test]
fn test_gauge_with_label_at_boundaries() {
    // Test gauge with label at different values
    for value in [0.0, 25.0, 50.0, 75.0, 100.0] {
        let mut buffer = Buffer::new(30, 3);
        let area = Rect::new(0, 0, 30, 3);
        let mut ctx = RenderContext::new(&mut buffer, area);

        let g = Gauge::new().label(format!("{}%", value)).percent(value);
        g.render(&mut ctx);
    }
}

#[test]
fn test_gauge_empty_title() {
    // Empty title should be handled
    let mut buffer = Buffer::new(20, 3);
    let area = Rect::new(0, 0, 20, 3);
    let mut ctx = RenderContext::new(&mut buffer, area);

    let g = Gauge::new().title("").percent(50.0);
    g.render(&mut ctx);
}

#[test]
fn test_gauge_whitespace_title() {
    // Whitespace-only title should be handled
    let mut buffer = Buffer::new(20, 3);
    let area = Rect::new(0, 0, 20, 3);
    let mut ctx = RenderContext::new(&mut buffer, area);

    let g = Gauge::new().title("   ").percent(50.0);
    g.render(&mut ctx);
}

#[test]
fn test_gauge_thresholds_swapped() {
    // If warning >= critical, they should be swapped
    let _g = Gauge::new().thresholds(0.9, 0.5);
    // Just verify it compiles - thresholds are swapped internally
}

// =============================================================================
// CSS Integration Tests
// =============================================================================

#[test]
fn test_gauge_element_id() {
    let g = Gauge::new().element_id("cpu-gauge");
    assert_eq!(View::id(&g), Some("cpu-gauge"));
}

#[test]
fn test_gauge_single_class() {
    let g = Gauge::new().class("metric");
    assert!(View::classes(&g).contains(&"metric".to_string()));
}

#[test]
fn test_gauge_multiple_classes() {
    let g = Gauge::new().class("primary").class("gauge").class("cpu");
    let classes = View::classes(&g);
    assert!(classes.contains(&"primary".to_string()));
    assert!(classes.contains(&"gauge".to_string()));
    assert!(classes.contains(&"cpu".to_string()));
}

#[test]
fn test_gauge_classes_vec() {
    let g = Gauge::new().classes(vec!["metric", "widget", "colored"]);
    let classes = View::classes(&g);
    assert!(classes.contains(&"metric".to_string()));
    assert!(classes.contains(&"widget".to_string()));
    assert!(classes.contains(&"colored".to_string()));
}

#[test]
fn test_gauge_meta() {
    let g = Gauge::new()
        .element_id("test-gauge")
        .class("primary")
        .title("Test");

    let meta = g.meta();
    assert_eq!(meta.id, Some("test-gauge".to_string()));
    assert!(meta.classes.contains("primary"));
    assert_eq!(meta.widget_type, "Gauge");
}

#[test]
fn test_gauge_view_children() {
    let g = Gauge::new();
    assert!(View::children(&g).is_empty());
}

#[test]
fn test_gauge_view_widget_type() {
    let g = Gauge::new();
    assert_eq!(g.widget_type(), "Gauge");
}

// =============================================================================
// Color Tests
// =============================================================================

#[test]
fn test_gauge_fill_color_variants() {
    let colors = [
        Color::RED,
        Color::GREEN,
        Color::BLUE,
        Color::YELLOW,
        Color::CYAN,
        Color::MAGENTA,
        Color::WHITE,
        Color::BLACK,
    ];

    for color in colors {
        let g = Gauge::new().fill_color(color);
        let mut buffer = Buffer::new(20, 3);
        let area = Rect::new(0, 0, 20, 3);
        let mut ctx = RenderContext::new(&mut buffer, area);
        g.render(&mut ctx);
    }
}

#[test]
fn test_gauge_empty_color_variants() {
    let colors = [
        Color::rgb(50, 50, 50),
        Color::rgb(100, 100, 100),
        Color::rgb(150, 150, 150),
    ];

    for color in colors {
        let g = Gauge::new().empty_color(color);
        let mut buffer = Buffer::new(20, 3);
        let area = Rect::new(0, 0, 20, 3);
        let mut ctx = RenderContext::new(&mut buffer, area);
        g.render(&mut ctx);
    }
}

// =============================================================================
// Label Edge Cases
// =============================================================================

#[test]
fn test_gauge_label_emoji() {
    let g = Gauge::new().label("🔥 100%");
    let mut buffer = Buffer::new(20, 3);
    let area = Rect::new(0, 0, 20, 3);
    let mut ctx = RenderContext::new(&mut buffer, area);

    g.render(&mut ctx);
}

#[test]
fn test_gauge_label_unicode() {
    let g = Gauge::new().label("進行中 50%");
    let mut buffer = Buffer::new(20, 3);
    let area = Rect::new(0, 0, 20, 3);
    let mut ctx = RenderContext::new(&mut buffer, area);

    g.render(&mut ctx);
}

#[test]
fn test_gauge_label_rtl() {
    let g = Gauge::new().label("مرحبا"); // Arabic
    let mut buffer = Buffer::new(20, 3);
    let area = Rect::new(0, 0, 20, 3);
    let mut ctx = RenderContext::new(&mut buffer, area);

    g.render(&mut ctx);
}

#[test]
fn test_gauge_label_special_chars() {
    let g = Gauge::new().label("Test@#$%^&*()");
    let mut buffer = Buffer::new(20, 3);
    let area = Rect::new(0, 0, 20, 3);
    let mut ctx = RenderContext::new(&mut buffer, area);

    g.render(&mut ctx);
}

#[test]
fn test_gauge_label_with_newline() {
    let g = Gauge::new().label("Line1\nLine2");
    let mut buffer = Buffer::new(20, 5);
    let area = Rect::new(0, 0, 20, 5);
    let mut ctx = RenderContext::new(&mut buffer, area);

    g.render(&mut ctx);
}

// =============================================================================
// GaugeStyle Enum Tests
// =============================================================================

#[test]
fn test_gauge_style_eq() {
    assert_eq!(GaugeStyle::Bar, GaugeStyle::Bar);
    assert_eq!(GaugeStyle::Battery, GaugeStyle::Battery);
}

#[test]
fn test_gauge_style_ne() {
    assert_ne!(GaugeStyle::Bar, GaugeStyle::Battery);
    assert_ne!(GaugeStyle::Circle, GaugeStyle::Vertical);
}

#[test]
fn test_gauge_all_styles_unique() {
    let styles = [
        GaugeStyle::Bar,
        GaugeStyle::Battery,
        GaugeStyle::Thermometer,
        GaugeStyle::Arc,
        GaugeStyle::Circle,
        GaugeStyle::Vertical,
        GaugeStyle::Segments,
        GaugeStyle::Dots,
    ];

    for i in 0..styles.len() {
        for j in (i + 1)..styles.len() {
            assert_ne!(styles[i], styles[j]);
        }
    }
}

// =============================================================================
// LabelPosition Enum Tests
// =============================================================================

#[test]
fn test_label_position_eq() {
    assert_eq!(LabelPosition::None, LabelPosition::None);
    assert_eq!(LabelPosition::Inside, LabelPosition::Inside);
}

#[test]
fn test_label_position_ne() {
    assert_ne!(LabelPosition::None, LabelPosition::Inside);
    assert_ne!(LabelPosition::Left, LabelPosition::Right);
}

#[test]
fn test_all_label_positions_unique() {
    let positions = [
        LabelPosition::None,
        LabelPosition::Inside,
        LabelPosition::Left,
        LabelPosition::Right,
        LabelPosition::Above,
        LabelPosition::Below,
    ];

    for i in 0..positions.len() {
        for j in (i + 1)..positions.len() {
            assert_ne!(positions[i], positions[j]);
        }
    }
}

// =============================================================================
// Render with Offset Tests
// =============================================================================

#[test]
fn test_gauge_render_with_offset() {
    let g = Gauge::new().percent(50.0);
    let mut buffer = Buffer::new(50, 10);
    let area = Rect::new(10, 5, 20, 3);
    let mut ctx = RenderContext::new(&mut buffer, area);

    g.render(&mut ctx);
    // Should render at offset
}

#[test]
fn test_gauge_render_multiple_positions() {
    let g = Gauge::new().percent(75.0);
    let mut buffer = Buffer::new(50, 10);

    let positions = [
        Rect::new(0, 0, 20, 3),
        Rect::new(5, 3, 20, 3),
        Rect::new(15, 6, 20, 3),
    ];

    for area in positions {
        buffer.clear();
        let mut ctx = RenderContext::new(&mut buffer, area);
        g.render(&mut ctx);
    }
}

// =============================================================================
// Multiple Render Calls
// =============================================================================

#[test]
fn test_gauge_multiple_renders() {
    let g = Gauge::new().percent(50.0);
    let mut buffer = Buffer::new(20, 3);
    let area = Rect::new(0, 0, 20, 3);

    for _ in 0..5 {
        buffer.clear();
        let mut ctx = RenderContext::new(&mut buffer, area);
        g.render(&mut ctx);
    }
}

#[test]
fn test_gauge_render_after_value_change() {
    let mut g = Gauge::new();
    let mut buffer = Buffer::new(20, 3);
    let area = Rect::new(0, 0, 20, 3);

    // Render at 0%
    {
        let mut ctx = RenderContext::new(&mut buffer, area);
        g.render(&mut ctx);
    }

    g.set_value(0.5);
    buffer.clear();

    // Render at 50%
    {
        let mut ctx = RenderContext::new(&mut buffer, area);
        g.render(&mut ctx);
    }

    g.set_value(1.0);
    buffer.clear();

    // Render at 100%
    {
        let mut ctx = RenderContext::new(&mut buffer, area);
        g.render(&mut ctx);
    }
}

// =============================================================================
// Special Value Tests
// =============================================================================

#[test]
fn test_gauge_nan_value() {
    let g = Gauge::new().value(f64::NAN);
    // Gauge stores NaN as-is
    let value = g.get_value();
    assert!(value.is_nan());
}

#[test]
fn test_gauge_infinity_value() {
    let g1 = Gauge::new().value(f64::INFINITY);
    // Infinity should be clamped to 1.0
    assert_eq!(g1.get_value(), 1.0);

    let g2 = Gauge::new().value(f64::NEG_INFINITY);
    // Negative infinity should be clamped to 0.0
    assert_eq!(g2.get_value(), 0.0);
}

#[test]
fn test_gauge_very_small_positive() {
    let g = Gauge::new().value(0.0001);
    assert!((g.get_value() - 0.0001).abs() < 0.00001);
}

#[test]
fn test_gauge_very_close_to_one() {
    let g = Gauge::new().value(0.9999);
    assert!((g.get_value() - 0.9999).abs() < 0.00001);
}

// =============================================================================
// Combination Tests
// =============================================================================

#[test]
fn test_gauge_all_colors() {
    let g = Gauge::new()
        .fill_color(Color::GREEN)
        .empty_color(Color::rgb(50, 50, 50))
        .border(Color::YELLOW);

    let mut buffer = Buffer::new(20, 3);
    let area = Rect::new(0, 0, 20, 3);
    let mut ctx = RenderContext::new(&mut buffer, area);
    g.render(&mut ctx);
}

#[test]
fn test_gauge_with_all_options() {
    let g = Gauge::new()
        .value(0.67)
        .style(GaugeStyle::Segments)
        .width(20)
        .height(3)
        .label("67%")
        .label_position(LabelPosition::Right)
        .show_percent(false)
        .fill_color(Color::GREEN)
        .empty_color(Color::rgb(60, 60, 60))
        .border(Color::WHITE)
        .thresholds(0.5, 0.2)
        .warning_color(Color::YELLOW)
        .critical_color(Color::RED)
        .segments(10)
        .title("Progress")
        .element_id("test-gauge")
        .class("primary");

    let mut buffer = Buffer::new(30, 5);
    let area = Rect::new(0, 0, 30, 5);
    let mut ctx = RenderContext::new(&mut buffer, area);
    g.render(&mut ctx);

    assert_eq!(View::id(&g), Some("test-gauge"));
    assert!(View::classes(&g).contains(&"primary".to_string()));
}

#[test]
fn test_gauge_battery_style_all_levels() {
    let levels = [0.0, 0.25, 0.5, 0.75, 1.0];

    for level in levels {
        let g = Gauge::new().style(GaugeStyle::Battery).value(level);
        let mut buffer = Buffer::new(20, 3);
        let area = Rect::new(0, 0, 20, 3);
        let mut ctx = RenderContext::new(&mut buffer, area);
        g.render(&mut ctx);
    }
}

// =============================================================================
// Width and Height Edge Cases
// =============================================================================

#[test]
fn test_gauge_very_large_width() {
    let g = Gauge::new().width(1000);
    let mut buffer = Buffer::new(100, 3);
    let area = Rect::new(0, 0, 100, 3);
    let mut ctx = RenderContext::new(&mut buffer, area);
    g.render(&mut ctx);
}

#[test]
fn test_gauge_very_large_height() {
    let g = Gauge::new().height(100);
    let mut buffer = Buffer::new(20, 100);
    let area = Rect::new(0, 0, 20, 100);
    let mut ctx = RenderContext::new(&mut buffer, area);
    g.render(&mut ctx);
}

#[test]
fn test_gauge_single_pixel_width() {
    let g = Gauge::new().width(1);
    let mut buffer = Buffer::new(5, 3);
    let area = Rect::new(0, 0, 5, 3);
    let mut ctx = RenderContext::new(&mut buffer, area);
    g.render(&mut ctx);
}

#[test]
fn test_gauge_single_pixel_height() {
    let g = Gauge::new().height(1);
    let mut buffer = Buffer::new(20, 1);
    let area = Rect::new(0, 0, 20, 1);
    let mut ctx = RenderContext::new(&mut buffer, area);
    g.render(&mut ctx);
}

// =============================================================================

mod snapshots {
    use revue::prelude::*;
    use revue::testing::{Pilot, TestApp};
    use revue::widget::Gauge;

    #[test]
    fn test_gauge_basic() {
        let view = vstack()
            .gap(1)
            .child(Gauge::new().value(0.25).label("CPU"))
            .child(Gauge::new().value(0.75).label("Memory"))
            .child(Gauge::new().value(0.50).label("Disk"));

        let mut app = TestApp::new(view);
        let mut pilot = Pilot::new(&mut app);

        pilot.snapshot("gauge_basic");
    }
}

/// An inside label of 65536 columns is not measured as 0 and centered at
/// the middle: over the bar it starts at the bar's left edge and is cut at
/// its end; beside a circle it runs to the area's edge; inside an area at
/// an offset (#1596)
#[test]
fn test_gauge_inside_label_wider_than_u16() {
    let render_row = |style: GaugeStyle| {
        let g = Gauge::new()
            .style(style)
            .value(0.5)
            .label("g".repeat(65_536))
            .label_position(LabelPosition::Inside);
        let mut buffer = Buffer::new(35, 5);
        g.render(&mut RenderContext::new(&mut buffer, Rect::new(3, 2, 30, 1)));
        let rows: Vec<String> = (0..5)
            .map(|y| (0..35).map(|x| buffer.get(x, y).unwrap().symbol).collect())
            .collect();
        assert!(
            rows.iter()
                .enumerate()
                .all(|(y, r)| y == 2 || r.trim().is_empty()),
            "{rows:#?}"
        );
        (buffer, rows[2].clone())
    };
    let (buffer, row) = render_row(GaugeStyle::Bar);
    assert_eq!(row, format!("   {}{}", "g".repeat(20), " ".repeat(12)));
    for x in 3..23 {
        assert!(
            buffer
                .get(x, 2)
                .unwrap()
                .modifier
                .contains(revue::render::Modifier::BOLD),
            "{x}"
        );
    }
    let (_, row) = render_row(GaugeStyle::Circle);
    assert_eq!(row, format!("   (●●●○○) {}  ", "g".repeat(22)));
}

/// The Arc's middle row in a 34x5 buffer, the gauge 12 wide in an area at
/// (2, 1): the row's symbols and the columns whose cell is bold
fn arc_middle_row(label: &str) -> (String, Vec<u16>) {
    let g = Gauge::new()
        .style(GaugeStyle::Arc)
        .width(12)
        .value(0.5)
        .label(label)
        .label_position(LabelPosition::Inside);
    let mut buffer = Buffer::new(34, 5);
    g.render(&mut RenderContext::new(&mut buffer, Rect::new(2, 1, 30, 3)));
    let row = (0..34).map(|x| buffer.get(x, 2).unwrap().symbol).collect();
    let bold = (0..34)
        .filter(|&x| {
            buffer
                .get(x, 2)
                .unwrap()
                .modifier
                .contains(revue::render::Modifier::BOLD)
        })
        .collect();
    (row, bold)
}

/// An inside label as wide as the arc's 10 inner cells is drawn whole
/// between the borders (#1605)
#[test]
fn test_gauge_arc_inside_label_that_fits() {
    let (row, bold) = arc_middle_row("0123456789");
    assert_eq!(row, format!("  │0123456789│{}", " ".repeat(20)));
    assert_eq!(bold, (3..13).collect::<Vec<_>>());
}

/// A label one cell wider than the arc is cut with `…` to its inner width,
/// leaving both borders (#1605)
#[test]
fn test_gauge_arc_inside_label_one_too_long() {
    let (row, bold) = arc_middle_row("abcdefghijk");
    assert_eq!(row, format!("  │abcdefghi…│{}", " ".repeat(20)));
    assert_eq!(bold, (3..13).collect::<Vec<_>>());

    let (row, _) = arc_middle_row(&"g".repeat(40));
    assert_eq!(row, format!("  │ggggggggg…│{}", " ".repeat(20)));
}

/// A wide label is cut at a whole glyph: four Hangul (8 cells) and `…` fit
/// in 10, centered one cell in from the left border (#1605)
#[test]
fn test_gauge_arc_inside_label_hangul() {
    let (row, bold) = arc_middle_row("가나다라마바");
    // A wide glyph's second cell holds '\0'
    assert_eq!(row, format!("  │가\0나\0다\0라\0… │{}", " ".repeat(20)));
    assert_eq!(bold, (3..12).collect::<Vec<_>>());
}

/// The Arc (value 0.5, label inside) drawn in a `width` x 3 area at (2, 1)
/// of a buffer two columns wider and taller on each side: each row's symbols
fn narrow_arc(width: u16) -> (Buffer, Vec<String>) {
    let g = Gauge::new()
        .style(GaugeStyle::Arc)
        .value(0.5)
        .label_position(LabelPosition::Inside);
    let mut buffer = Buffer::new(width + 4, 5);
    g.render(&mut RenderContext::new(
        &mut buffer,
        Rect::new(2, 1, width, 3),
    ));
    let rows = (0..5)
        .map(|y| {
            (0..width + 4)
                .map(|x| buffer.get(x, y).unwrap().symbol)
                .collect()
        })
        .collect();
    (buffer, rows)
}

/// In an area narrower than its 8 columns the Arc shrinks to the area, as
/// Bar does, instead of being cut at the area's edge without its right
/// corners: both borders are in the area's last column, colored (#1618)
#[test]
fn test_gauge_arc_narrower_than_8_shrinks_to_the_area() {
    let (buffer, rows) = narrow_arc(5);
    assert_eq!(
        rows,
        [
            "         ",
            "  ╭━━─╮  ",
            "  │50%│  ",
            "  ╰───╯  ",
            "         ",
        ]
    );
    for y in 1..4 {
        for x in [2, 6] {
            assert_eq!(buffer.get(x, y).unwrap().fg, Some(Color::GREEN), "{x},{y}");
        }
    }
    for x in [1, 7] {
        for y in 0..5 {
            assert_eq!(buffer.get(x, y).unwrap().fg, None, "{x},{y}");
        }
    }

    // The smallest arc: one cell between the corners, the label cut to `…`
    let (_, rows) = narrow_arc(3);
    assert_eq!(
        rows,
        ["       ", "  ╭━╮  ", "  │…│  ", "  ╰─╯  ", "       "]
    );

    // At 8 it keeps its minimum width
    let (_, rows) = narrow_arc(8);
    assert_eq!(rows[1], "  ╭━━━───╮  ");
}

/// Below 3 columns no cell is left between the corners for the reading:
/// nothing is drawn
#[test]
fn test_gauge_arc_narrower_than_3_draws_nothing() {
    for width in [1, 2] {
        let (buffer, _) = narrow_arc(width);
        let blank = revue::render::Cell::default();
        for y in 0..5 {
            for x in 0..width + 4 {
                assert_eq!(*buffer.get(x, y).unwrap(), blank, "{width}: {x},{y}");
            }
        }
    }
}

/// `g` drawn in a `width` x `height` area at (2, 1) of a buffer two columns
/// wider and a row taller on each side: the buffer and each row's symbols
fn drawn_at_offset(g: &Gauge, width: u16, height: u16) -> (Buffer, Vec<String>) {
    let mut buffer = Buffer::new(width + 4, height + 2);
    g.render(&mut RenderContext::new(
        &mut buffer,
        Rect::new(2, 1, width, height),
    ));
    let rows = (0..height + 2)
        .map(|y| {
            (0..width + 4)
                .map(|x| buffer.get(x, y).unwrap().symbol)
                .collect()
        })
        .collect();
    (buffer, rows)
}

/// Each row's foreground colors as letters: `w` white, `g` green, `e` the
/// empty color, `.` none
fn fg_rows(buffer: &Buffer) -> Vec<String> {
    let empty = Color::rgb(60, 60, 60);
    (0..buffer.height())
        .map(|y| {
            (0..buffer.width())
                .map(|x| match buffer.get(x, y).unwrap().fg {
                    None => '.',
                    Some(Color::WHITE) => 'w',
                    Some(Color::GREEN) => 'g',
                    Some(c) if c == empty => 'e',
                    Some(_) => '?',
                })
                .collect()
        })
        .collect()
}

fn assert_blank(buffer: &Buffer, what: &str) {
    let blank = revue::render::Cell::default();
    for y in 0..buffer.height() {
        for x in 0..buffer.width() {
            assert_eq!(*buffer.get(x, y).unwrap(), blank, "{what}: {x},{y}");
        }
    }
}

fn styled(style: GaugeStyle, value: f64) -> Gauge {
    Gauge::new()
        .style(style)
        .value(value)
        .fill_color(Color::GREEN)
        .empty_color(Color::rgb(60, 60, 60))
        .label_position(LabelPosition::None)
}

/// In an area narrower than its 6 columns the battery shrinks to the area,
/// keeping `]` and its cap, instead of being cut at the edge (#1626)
#[test]
fn test_gauge_battery_shrinks_to_a_narrow_area() {
    let g = styled(GaugeStyle::Battery, 0.5);
    let (buffer, rows) = drawn_at_offset(&g, 5, 1);
    assert_eq!(rows, ["         ", "  [█ ]▌  ", "         "]);
    assert_eq!(fg_rows(&buffer), [".........", "..wgeww..", "........."]);

    // The smallest: one cell of charge
    let (buffer, rows) = drawn_at_offset(&g, 4, 1);
    assert_eq!(rows, ["        ", "  [█]▌  ", "        "]);
    assert_eq!(fg_rows(&buffer), ["........", "..wgww..", "........"]);

    // At its minimum of 6 it keeps that width in a wider area
    let (_, rows) = drawn_at_offset(&g.clone().width(3), 10, 1);
    assert_eq!(rows[1], "  [██ ]▌      ");

    // A label to the right leaves the battery the rest: it shrinks to that
    let right = g.clone().label_position(LabelPosition::Right);
    let (_, rows) = drawn_at_offset(&right, 8, 1);
    assert_eq!(rows[1], "  [█]▌ 50%  ");
}

/// Below 4 columns no cell of charge fits between `[` and `]`: nothing
#[test]
fn test_gauge_battery_narrower_than_4_draws_nothing() {
    for width in [1, 2, 3] {
        let (buffer, _) = drawn_at_offset(&styled(GaugeStyle::Battery, 0.5), width, 1);
        assert_blank(&buffer, &format!("battery in {width}"));
    }
}

/// In an area shorter than its 3 rows the thermometer shrinks to the area,
/// keeping its bulb on the last row, instead of losing it (#1626)
#[test]
fn test_gauge_thermometer_shrinks_to_a_short_area() {
    let g = styled(GaugeStyle::Thermometer, 0.5);
    let (buffer, rows) = drawn_at_offset(&g, 1, 2);
    assert_eq!(rows, ["     ", "  █  ", "  ●  ", "     "]);
    assert_eq!(fg_rows(&buffer), [".....", "..g..", "..g..", "....."]);

    let (buffer, rows) = drawn_at_offset(&g.clone().height(2), 1, 3);
    assert_eq!(rows, ["     ", "  │  ", "  █  ", "  ●  ", "     "]);
    assert_eq!(
        fg_rows(&buffer),
        [".....", "..e..", "..g..", "..g..", "....."]
    );

    // A label below leaves the thermometer the rest: it shrinks to that
    let below = g.clone().label_position(LabelPosition::Below);
    let (_, rows) = drawn_at_offset(&below, 3, 3);
    assert_eq!(
        rows,
        ["       ", "  █    ", "  ●    ", "  50%  ", "       "]
    );
}

/// One row holds only the bulb and no tube to read: nothing
#[test]
fn test_gauge_thermometer_in_one_row_draws_nothing() {
    let (buffer, _) = drawn_at_offset(&styled(GaugeStyle::Thermometer, 0.5), 3, 1);
    assert_blank(&buffer, "thermometer in 1 row");
}

/// In an area narrower than its 7 columns the circle draws as many dots as
/// fit between `(` and `)`, instead of being cut without `)` (#1626)
#[test]
fn test_gauge_circle_shrinks_to_a_narrow_area() {
    let g = styled(GaugeStyle::Circle, 0.6);
    let (_, rows) = drawn_at_offset(&g, 7, 1);
    assert_eq!(rows[1], "  (●●●○○)  ");

    let (buffer, rows) = drawn_at_offset(&g, 5, 1);
    assert_eq!(rows, ["         ", "  (●●○)  ", "         "]);
    assert_eq!(fg_rows(&buffer), [".........", "..wggew..", "........."]);

    // The smallest: one dot
    let (buffer, rows) = drawn_at_offset(&g, 3, 1);
    assert_eq!(rows, ["       ", "  (●)  ", "       "]);
    assert_eq!(fg_rows(&buffer), [".......", "..wgw..", "......."]);
}

/// Below 3 columns not one dot fits between `(` and `)`: nothing
#[test]
fn test_gauge_circle_narrower_than_3_draws_nothing() {
    for width in [1, 2] {
        let (buffer, _) = drawn_at_offset(&styled(GaugeStyle::Circle, 0.6), width, 1);
        assert_blank(&buffer, &format!("circle in {width}"));
    }
}

/// The symbols of row `y`, one per cell
fn row_symbols(buffer: &Buffer, y: u16) -> String {
    (0..buffer.width())
        .map(|x| buffer.get(x, y).unwrap().symbol)
        .collect()
}

#[test]
fn percent_label_reads_done_and_empty_only_at_the_ends() {
    // (value, label): 100% only when full, 0% only when empty (#1665)
    for (value, label) in [(0.996, "99%"), (1.0, "100%"), (0.004, "1%"), (0.0, "0%")] {
        let mut buffer = Buffer::new(20, 1);
        let mut ctx = RenderContext::new(&mut buffer, Rect::new(0, 0, 20, 1));
        Gauge::new()
            .value(value)
            .width(10)
            .label_position(LabelPosition::Right)
            .render(&mut ctx);
        let row = row_symbols(&buffer, 0);
        // The bar takes columns 0-9, the label starts at 11
        assert_eq!(
            &row[..].chars().skip(11).collect::<String>(),
            &format!("{label:<9}"),
            "{value}: {row:?}"
        );
    }
}
