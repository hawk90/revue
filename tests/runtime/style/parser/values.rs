//! Values with structure in them: functions, lists and comments (#866, #1206)

use revue::style::{parse_css, Easing, KeyframeAnimation, Transition, Transitions};
use revue::testing::MockTime;
use serial_test::serial;
use std::time::Duration;

const BEZIER: Easing = Easing::CubicBezier(0.1, 0.7, 1.0, 0.1);

// ---------------------------------------------------------------------------
// Transitions
// ---------------------------------------------------------------------------

#[test]
fn a_cubic_bezier_stays_in_one_piece_in_a_transition() {
    let list = Transitions::parse("opacity 0.3s cubic-bezier(0.1, 0.7, 1.0, 0.1)");
    assert_eq!(list.items.len(), 1);
    assert_eq!(list.items[0].easing, BEZIER);
    assert_eq!(list.items[0].duration, Duration::from_millis(300));
}

#[test]
fn transitions_split_at_the_commas_between_them_only() {
    let list = Transitions::parse(
        "opacity 1s cubic-bezier(0.1, 0.7, 1.0, 0.1) 2s, color 3s, width 4s linear",
    );
    let names: Vec<_> = list.items.iter().map(|t| t.property.as_str()).collect();
    assert_eq!(names, ["opacity", "color", "width"]);
    assert_eq!(list.items[0].delay, Duration::from_secs(2));
}

#[test]
fn an_empty_entry_is_no_transition() {
    assert_eq!(Transitions::parse("opacity 1s, , color 1s,").items.len(), 2);
    assert!(Transitions::parse("").is_empty());
}

#[test]
fn the_later_transition_wins_in_either_order() {
    let list = Transitions::parse("all 1s, opacity 200ms");
    assert_eq!(
        list.get("opacity").unwrap().duration,
        Duration::from_millis(200)
    );
    assert_eq!(list.get("color").unwrap().duration, Duration::from_secs(1));

    let list = Transitions::parse("opacity 200ms, all 1s");
    assert_eq!(
        list.get("opacity").unwrap().duration,
        Duration::from_secs(1)
    );
}

#[test]
fn a_single_transition_parses_a_bezier_with_spaces() {
    let one = Transition::parse("opacity cubic-bezier( 0.1 , 0.7 , 1.0 , 0.1 ) 1s").unwrap();
    assert_eq!(one.easing, BEZIER);
    assert_eq!(one.duration, Duration::from_secs(1));
}

// ---------------------------------------------------------------------------
// The curve
// ---------------------------------------------------------------------------

fn close(got: f32, want: f32) {
    assert!((got - want).abs() < 0.001, "{got} is not {want}");
}

#[test]
fn a_bezier_follows_time_not_its_parameter() {
    // Both x control points at 0: x = s^3, y = 1 - (1 - s)^3.
    let curve = Easing::CubicBezier(0.0, 1.0, 0.0, 1.0);
    for t in [0.002_f32, 0.1, 0.5, 0.9] {
        let s = t.cbrt();
        close(curve.apply(t), 1.0 - (1.0 - s).powi(3));
    }
}

#[test]
fn the_straight_bezier_is_linear() {
    let curve = Easing::CubicBezier(0.25, 0.25, 0.75, 0.75);
    for t in [0.0, 0.1, 0.5, 0.77, 1.0] {
        close(curve.apply(t), t);
    }
}

#[test]
fn a_bezier_starts_at_0_and_ends_at_1_whatever_its_points() {
    let curve = Easing::CubicBezier(0.3, -2.0, 0.7, 3.0);
    assert_eq!(curve.apply(0.0), 0.0);
    assert_eq!(curve.apply(1.0), 1.0);
    assert_eq!(curve.apply(-1.0), 0.0);
    assert_eq!(curve.apply(2.0), 1.0);
}

#[test]
fn a_bezier_may_overshoot_in_both_directions() {
    let curve = Easing::CubicBezier(0.3, -1.0, 0.7, 2.0);
    assert!(curve.apply(0.15) < 0.0, "{}", curve.apply(0.15));
    assert!(curve.apply(0.85) > 1.0, "{}", curve.apply(0.85));
}

#[test]
fn a_bezier_with_x_outside_the_range_is_invalid_and_y_is_not() {
    assert!(Easing::parse("cubic-bezier(1.5, 0, 1, 1)").is_none());
    assert!(Easing::parse("cubic-bezier(0, 0, -0.1, 1)").is_none());
    assert!(Easing::parse("cubic-bezier(0, 0, NaN, 1)").is_none());
    assert!(Easing::parse("cubic-bezier(0, inf, 1, 1)").is_none());
    assert!(Easing::parse("cubic-bezier(0, 0, 1)").is_none());
    assert_eq!(
        Easing::parse("cubic-bezier(0, -3, 1, 3)"),
        Some(Easing::CubicBezier(0.0, -3.0, 1.0, 3.0))
    );
    assert!(
        Easing::parse("cubic-bezier(0, 0, 1, 1)").is_some(),
        "x at its limits"
    );
}

// ---------------------------------------------------------------------------
// Animations
// ---------------------------------------------------------------------------

/// The animation of `.a` given these declarations and a `fade` from 0 to 1.
fn animation(declarations: &str) -> Option<KeyframeAnimation> {
    let css = format!(
        "@keyframes fade {{ from {{ opacity: 0; }} to {{ opacity: 1; }} }} .a {{ {declarations} }}"
    );
    parse_css(&css).unwrap().animation(".a")
}

/// Opacity at this share of a 1000ms animation. Tests that call it are
/// serial: reduced motion, a global, would finish the animation at once.
fn opacity_at(declarations: &str, millis: u64) -> f32 {
    let time = MockTime::new();
    let _clock = time.install();
    let mut anim = animation(declarations).expect("an animation");
    anim.start();
    time.advance_ms(millis);
    anim.get("opacity")
}

/// `cubic-bezier(0, 1, 0, 1)` at 10%: linear gives 0.1, ease-in-out 0.02.
fn fast_start() -> f32 {
    let s = 0.1_f32.cbrt();
    1.0 - (1.0 - s).powi(3)
}

#[test]
#[serial]
fn the_timing_function_runs_the_curve_it_names() {
    let got = opacity_at(
        "animation-name: fade; animation-duration: 1s; \
         animation-timing-function: cubic-bezier(0, 1, 0, 1);",
        100,
    );
    close(got, fast_start());
}

#[test]
#[serial]
fn the_shorthand_runs_the_curve_it_names() {
    let got = opacity_at("animation: fade 1s cubic-bezier(0, 1, 0, 1);", 100);
    close(got, fast_start());
}

#[test]
#[serial]
fn an_overshooting_curve_stays_within_the_keyframes() {
    let css = "animation: fade 1s cubic-bezier(0.3, -1, 0.7, 2);";
    assert_eq!(opacity_at(css, 150), 0.0);
    assert_eq!(opacity_at(css, 850), 1.0);
}

#[test]
fn a_count_of_zero_runs_nothing_and_infinite_runs_forever() {
    let long = "animation-name: fade; animation-iteration-count:";
    assert!(animation(&format!("{long} 0;")).is_none());
    assert!(animation("animation: fade 1s 0;").is_none());

    assert_eq!(
        animation(&format!("{long} infinite;")).unwrap().iterations,
        0
    );
    assert_eq!(
        animation("animation: fade 1s infinite;")
            .unwrap()
            .iterations,
        0
    );
    assert_eq!(animation(&format!("{long} 1;")).unwrap().iterations, 1);
    assert_eq!(animation("animation: fade 1s 3;").unwrap().iterations, 3);
}

// ---------------------------------------------------------------------------
// Keyframe selector lists
// ---------------------------------------------------------------------------

#[test]
fn a_keyframe_selector_list_gives_each_stop_the_block() {
    let sheet = parse_css("@keyframes p { 0%, 100% { opacity: 1; } 50% { opacity: 0; } }").unwrap();
    let blocks = &sheet.keyframes_definition("p").unwrap().keyframes;
    let stops: Vec<_> = blocks.iter().map(|b| b.percent).collect();
    assert_eq!(stops, [0, 100, 50]);
    for block in &blocks[..2] {
        assert_eq!(block.declarations.len(), 1);
        assert_eq!(block.declarations[0].value, "1");
    }
}

#[test]
#[serial]
fn a_list_runs_in_time_order_whatever_order_it_is_written_in() {
    let css = "@keyframes p { 0%, 100% { opacity: 1; } 50% { opacity: 0; } } \
               .a { animation: p 1s linear; }";
    let time = MockTime::new();
    let _clock = time.install();
    let mut anim = parse_css(css).unwrap().animation(".a").unwrap();
    anim.start();
    time.advance_ms(500);
    close(anim.get("opacity"), 0.0);
    time.advance_ms(250);
    close(anim.get("opacity"), 0.5);
}

#[test]
fn a_keyframe_list_takes_spaces_comments_and_from_and_to() {
    let sheet = parse_css("@keyframes p { from , /* both */ to{ opacity: 1; } }").unwrap();
    let stops: Vec<_> = sheet
        .keyframes_definition("p")
        .unwrap()
        .keyframes
        .iter()
        .map(|b| b.percent)
        .collect();
    assert_eq!(stops, [0, 100]);
}

#[test]
fn a_keyframe_list_with_a_bad_or_missing_stop_is_an_error() {
    assert!(parse_css("@keyframes p { 0%, nope { opacity: 1; } }").is_err());
    assert!(parse_css("@keyframes p { 0%, { opacity: 1; } }").is_err());
}

// ---------------------------------------------------------------------------
// Comments in values
// ---------------------------------------------------------------------------

fn value(css: &str, property: &str) -> String {
    let sheet = parse_css(css).unwrap();
    let rule = sheet
        .rules
        .iter()
        .find(|r| r.selector == ".a")
        .expect("rule .a");
    rule.declarations
        .iter()
        .find(|d| d.property == property)
        .map(|d| d.value.clone())
        .expect("the declaration")
}

#[test]
fn a_comment_is_not_part_of_a_value() {
    assert_eq!(value(".a { color: /* brand */ red; }", "color"), "red");
    assert_eq!(value(".a { color: red /* brand */; }", "color"), "red");
}

#[test]
fn a_comment_separates_like_a_space() {
    assert_eq!(value(".a { margin: 1/* a */2; }", "margin"), "1 2");
}

#[test]
fn nothing_in_a_comment_ends_the_rule_or_the_value() {
    let css = ".a { color: /* } ; */ red; width: 1; } .b { color: blue; }";
    assert_eq!(value(css, "color"), "red");
    assert_eq!(value(css, "width"), "1");
    assert_eq!(parse_css(css).unwrap().rules.len(), 2);
}

#[test]
fn a_comment_inside_a_function_is_dropped_too() {
    assert_eq!(
        value(".a { color: rgb(1, /* g */ 2, 3); }", "color"),
        "rgb(1,   2, 3)"
    );
}

#[test]
fn comment_marks_in_a_string_are_the_string() {
    assert_eq!(
        value(r#".a { content: "/* x */"; }"#, "content"),
        r#""/* x */""#
    );
    assert_eq!(value(".a { content: '/* x */'; }", "content"), "'/* x */'");
}

#[test]
fn a_broken_string_ends_at_the_line_end() {
    // As in CSS, the broken declaration runs to the next `;` and the rest stands.
    let css = ".a { content: \"open;\n width: 1; color: red; }";
    assert_eq!(value(css, "color"), "red");
}

#[test]
fn an_unterminated_comment_in_a_value_is_an_error_not_a_hang() {
    assert!(parse_css(".a { color: red /* never closed").is_err());
}

#[test]
fn a_long_comment_keeps_the_rules_after_it() {
    // Longer than the 100 KB that used to drop the rest of the sheet
    let long = "x".repeat(200 * 1024);
    let css = format!(".b {{ color: red; }} /* {long} */ .a {{ color: red; }}");
    let sheet = parse_css(&css).unwrap();
    let selectors: Vec<_> = sheet.rules.iter().map(|r| r.selector.as_str()).collect();
    assert_eq!(selectors, [".b", ".a"]);
    // Inside a rule as well
    let css = format!(".a {{ color: red; /* {long} */ width: 3; }}");
    assert_eq!(value(&css, "width"), "3");
}

// ---------------------------------------------------------------------------
// Grid tracks
// ---------------------------------------------------------------------------

fn tracks(template: &str) -> usize {
    let css = format!(".a {{ grid-template-columns: {template}; }}");
    parse_css(&css)
        .unwrap()
        .apply(".a", &revue::style::Style::default())
        .layout
        .grid_template_columns
        .tracks
        .len()
}

#[test]
fn repeats_add_up_to_the_limit_and_no_further() {
    assert_eq!(tracks("repeat(10000, 1fr)"), 10_000);
    assert_eq!(tracks("repeat(9999, 1fr) 1fr"), 10_000);
    assert_eq!(tracks("repeat(5000, 1fr) repeat(5000, 1fr)"), 10_000);
    assert_eq!(tracks("repeat(5000, 1fr) repeat(5000, 1fr) 1fr"), 10_000);
    assert_eq!(tracks("repeat(10000, 1fr) minmax(1px, 1fr)"), 10_000);
}

#[test]
fn many_repeats_do_not_expand_past_the_limit() {
    let template = "repeat(10000, 1fr) ".repeat(2000);
    assert_eq!(tracks(&template), 10_000);
}

// ---------------------------------------------------------------------------
// Colors, grid tracks and placements: the rarely taken paths (#1861)
// ---------------------------------------------------------------------------

use revue::style::{Color, GridPlacement, GridTrack, Size, Style};

fn applied(declarations: &str) -> Style {
    parse_css(&format!(".a {{ {declarations} }}"))
        .unwrap()
        .apply(".a", &Style::default())
}

fn color(value: &str) -> Color {
    applied(&format!("color: {value};")).visual.color
}

/// Default color, meaning the declaration was dropped
const UNSET: Color = Color {
    r: 0,
    g: 0,
    b: 0,
    a: 0,
};

#[test]
fn hex_colors_of_other_lengths_are_dropped() {
    assert_eq!(color("#abc"), Color::rgb(0xaa, 0xbb, 0xcc));
    assert_eq!(color("#a0b1c2"), Color::rgb(0xa0, 0xb1, 0xc2));
    for value in ["#abcd", "#ab", "#", "#abcdef0", "#ggg"] {
        assert_eq!(color(value), UNSET, "{value}");
    }
}

#[test]
fn rgb_needs_three_bytes_and_at_most_an_alpha() {
    assert_eq!(color("rgb(1, 2, 3)"), Color::rgb(1, 2, 3));
    for value in [
        "rgb(1, 2)",
        "rgb(1, 2, 3, 4, 5)",
        "rgb(1, 2, 3, x)",
        "rgb(1, 2, 256)",
        "rgb(a, 2, 3)",
        "rgbx(1, 2, 3)",
    ] {
        assert_eq!(color(value), UNSET, "{value}");
    }
}

#[test]
fn hsl_covers_dark_light_and_every_hue_sector() {
    // Grey: no saturation
    assert_eq!(color("hsl(0, 0%, 50%)"), Color::rgb(128, 128, 128));
    // Lightness below one half
    assert_eq!(color("hsl(0, 100%, 25%)"), Color::rgb(128, 0, 0));
    assert_eq!(color("hsl(0, 100%, 50%)"), Color::rgb(255, 0, 0));
    assert_eq!(color("hsl(60, 100%, 50%)"), Color::rgb(255, 255, 0));
    assert_eq!(color("hsl(120, 100%, 50%)"), Color::rgb(0, 255, 0));
    assert_eq!(color("hsl(180, 100%, 50%)"), Color::rgb(0, 255, 255));
    assert_eq!(color("hsl(240, 100%, 50%)"), Color::rgb(0, 0, 255));
    // Hue past 240: the red channel wraps around past 1
    assert_eq!(color("hsl(300, 100%, 50%)"), Color::rgb(255, 0, 255));
    assert_eq!(color("hsla(120, 100%, 50%, 1)"), Color::rgb(0, 255, 0));
    // Partial saturation, lightness on both sides of one half, a hue in
    // every sixth of the circle; values from Python's colorsys, none within
    // a rounding error of .5.
    for (value, expected) in [
        ("hsl(15, 90%, 55%)", Color::rgb(244, 89, 37)),
        ("hsl(30, 80%, 25%)", Color::rgb(115, 64, 13)),
        ("hsl(90, 40%, 80%)", Color::rgb(204, 224, 184)),
        ("hsl(210, 50%, 40%)", Color::rgb(51, 102, 153)),
        ("hsl(270, 75%, 35%)", Color::rgb(89, 22, 156)),
        ("hsl(330, 60%, 65%)", Color::rgb(219, 112, 166)),
    ] {
        assert_eq!(color(value), expected, "{value}");
    }
}

#[test]
fn every_named_color_has_its_css_value() {
    // Values from CSS Color Level 4, except the eight basic names, which are
    // revue's own palette constants.
    for (name, expected) in [
        ("white", Color::WHITE),
        ("black", Color::BLACK),
        ("red", Color::RED),
        ("green", Color::GREEN),
        ("blue", Color::BLUE),
        ("cyan", Color::CYAN),
        ("aqua", Color::CYAN),
        ("yellow", Color::YELLOW),
        ("magenta", Color::MAGENTA),
        ("fuchsia", Color::MAGENTA),
        ("orange", Color::rgb(255, 165, 0)),
        ("orangered", Color::rgb(255, 69, 0)),
        ("tomato", Color::rgb(255, 99, 71)),
        ("coral", Color::rgb(255, 127, 80)),
        ("salmon", Color::rgb(250, 128, 114)),
        ("pink", Color::rgb(255, 192, 203)),
        ("hotpink", Color::rgb(255, 105, 180)),
        ("deeppink", Color::rgb(255, 20, 147)),
        ("purple", Color::rgb(128, 0, 128)),
        ("rebeccapurple", Color::rgb(102, 51, 153)),
        ("indigo", Color::rgb(75, 0, 130)),
        ("violet", Color::rgb(238, 130, 238)),
        ("orchid", Color::rgb(218, 112, 214)),
        ("plum", Color::rgb(221, 160, 221)),
        ("gold", Color::rgb(255, 215, 0)),
        ("khaki", Color::rgb(240, 230, 140)),
        ("lime", Color::rgb(0, 255, 0)),
        ("limegreen", Color::rgb(50, 205, 50)),
        ("forestgreen", Color::rgb(34, 139, 34)),
        ("darkgreen", Color::rgb(0, 100, 0)),
        ("olive", Color::rgb(128, 128, 0)),
        ("teal", Color::rgb(0, 128, 128)),
        ("navy", Color::rgb(0, 0, 128)),
        ("royalblue", Color::rgb(65, 105, 225)),
        ("dodgerblue", Color::rgb(30, 144, 255)),
        ("skyblue", Color::rgb(135, 206, 235)),
        ("steelblue", Color::rgb(70, 130, 180)),
        ("slateblue", Color::rgb(106, 90, 205)),
        ("darkblue", Color::rgb(0, 0, 139)),
        ("brown", Color::rgb(165, 42, 42)),
        ("maroon", Color::rgb(128, 0, 0)),
        ("sienna", Color::rgb(160, 82, 45)),
        ("chocolate", Color::rgb(210, 105, 30)),
        ("tan", Color::rgb(210, 180, 140)),
        ("beige", Color::rgb(245, 245, 220)),
        ("ivory", Color::rgb(255, 255, 240)),
        ("linen", Color::rgb(250, 240, 230)),
        ("gray", Color::rgb(128, 128, 128)),
        ("grey", Color::rgb(128, 128, 128)),
        ("darkgray", Color::rgb(169, 169, 169)),
        ("darkgrey", Color::rgb(169, 169, 169)),
        ("lightgray", Color::rgb(211, 211, 211)),
        ("lightgrey", Color::rgb(211, 211, 211)),
        ("dimgray", Color::rgb(105, 105, 105)),
        ("dimgrey", Color::rgb(105, 105, 105)),
        ("silver", Color::rgb(192, 192, 192)),
        ("whitesmoke", Color::rgb(245, 245, 245)),
        ("snow", Color::rgb(255, 250, 250)),
        ("crimson", Color::rgb(220, 20, 60)),
        ("firebrick", Color::rgb(178, 34, 34)),
        ("darkred", Color::rgb(139, 0, 0)),
        ("springgreen", Color::rgb(0, 255, 127)),
        ("turquoise", Color::rgb(64, 224, 208)),
        ("slategray", Color::rgb(112, 128, 144)),
        ("slategrey", Color::rgb(112, 128, 144)),
    ] {
        assert_eq!(color(name), expected, "{name}");
        assert_eq!(color(&name.to_uppercase()), expected, "{name} in capitals");
    }
}

#[test]
fn transparent_is_unset_not_black() {
    assert_eq!(color("transparent"), Color::TRANSPARENT);
    assert_eq!(color("TRANSPARENT"), Color::TRANSPARENT);
    let style = applied("background: blue; background: transparent;");
    assert!(style.visual.background.is_default());
}

#[test]
fn rgba_and_hsla_keep_their_alpha() {
    assert_eq!(color("rgba(1, 2, 3, 0.5)"), Color::rgba(1, 2, 3, 128));
    assert_eq!(color("rgb(1, 2, 3, 0.5)"), Color::rgba(1, 2, 3, 128));
    assert_eq!(color("rgba(1, 2, 3, 25%)"), Color::rgba(1, 2, 3, 64));
    assert_eq!(color("rgba(1, 2, 3)"), Color::rgb(1, 2, 3));
    assert_eq!(color("rgba(1, 2, 3, 0)"), Color::rgba(1, 2, 3, 0));
    assert_eq!(
        color("hsla(0, 100%, 50%, 0.5)"),
        Color::rgba(255, 0, 0, 128)
    );
    assert_eq!(color("hsl(0, 100%, 50%, 20%)"), Color::rgba(255, 0, 0, 51));
    // Out of range is clamped, as in CSS
    assert_eq!(color("rgba(1, 2, 3, 2)"), Color::rgb(1, 2, 3));
    assert_eq!(color("rgba(1, 2, 3, -1)"), Color::rgba(1, 2, 3, 0));
    assert_eq!(color("rgba(1, 2, 3, 150%)"), Color::rgb(1, 2, 3));
    for value in [
        "rgba(1, 2, 3, NaN)",
        "hsla(0, 1%, 1%, x)",
        "hsla(0, 1%, 1%, 1, 1)",
    ] {
        assert_eq!(color(value), UNSET, "{value}");
    }
}

#[test]
fn hsl_needs_three_numbers() {
    for value in [
        "hsl(0, 100%)",
        "hsl(x, 1%, 1%)",
        "hsl(0, x%, 1%)",
        "hsl(0, 1%, x%)",
    ] {
        assert_eq!(color(value), UNSET, "{value}");
    }
}

fn columns(template: &str) -> Vec<GridTrack> {
    applied(&format!("grid-template-columns: {template};"))
        .layout
        .grid_template_columns
        .tracks
}

#[test]
fn grid_tracks_of_every_kind() {
    assert_eq!(
        columns("auto min-content max-content 2fr 3px 4"),
        vec![
            GridTrack::Auto,
            GridTrack::MinContent,
            GridTrack::MaxContent,
            GridTrack::Fr(2.0),
            GridTrack::Fixed(3),
            GridTrack::Fixed(4),
        ]
    );
}

/// The columns after a valid template and then `template`: an invalid one
/// leaves the valid one in place
fn columns_over_7px(template: &str) -> Vec<GridTrack> {
    applied(&format!(
        "grid-template-columns: 7px; grid-template-columns: {template};"
    ))
    .layout
    .grid_template_columns
    .tracks
}

#[test]
fn a_template_with_a_track_that_does_not_parse_is_dropped_whole() {
    // 0fr and negative fr are not tracks; neither is a px value that is not a u16
    for template in ["0fr 1fr", "-1fr 1fr", "1fr xpx", "70000px 1fr", "wide", ""] {
        assert_eq!(
            columns_over_7px(template),
            vec![GridTrack::Fixed(7)],
            "{template}"
        );
    }
    assert_eq!(
        columns_over_7px("1fr 2"),
        vec![GridTrack::Fr(1.0), GridTrack::Fixed(2)]
    );
    assert_eq!(columns_over_7px("none"), vec![]);
    assert_eq!(
        applied("grid-template-rows: 7px; grid-template-rows: nope;")
            .layout
            .grid_template_rows
            .tracks,
        vec![GridTrack::Fixed(7)]
    );
}

#[test]
fn bad_repeats_are_dropped() {
    for template in [
        "repeat(0, 1fr)",
        "repeat(10001, 1fr)",
        "repeat(3)",
        "repeat(3, nope)",
        "repeat(2, minmax(1px))",
        "1fr repeat(3)",
    ] {
        assert_eq!(
            columns_over_7px(template),
            vec![GridTrack::Fixed(7)],
            "{template}"
        );
    }
    assert_eq!(
        columns("repeat(2, minmax(1px, 2fr))"),
        vec![GridTrack::Fr(2.0), GridTrack::Fr(2.0)]
    );
}

#[test]
fn bad_minmax_is_dropped() {
    for template in [
        "minmax(1px)",
        "minmax(x, 1fr)",
        "minmax(1px, x)",
        // A nested paren is not a track
        "minmax((1px), 1fr) 2fr",
    ] {
        assert_eq!(
            columns_over_7px(template),
            vec![GridTrack::Fixed(7)],
            "{template}"
        );
    }
}

fn column(value: &str) -> GridPlacement {
    applied(&format!("grid-column: {value};"))
        .layout
        .grid_column
}

#[test]
fn grid_placements() {
    assert_eq!(column("span 2"), GridPlacement::span(2));
    assert_eq!(column("1 / 3"), GridPlacement::from_to(1, 3));
    assert_eq!(column("2 / span 3"), GridPlacement { start: 2, end: -3 });
    assert_eq!(column("4"), GridPlacement::line(4));
    assert_eq!(column("auto"), GridPlacement::auto());
    assert_eq!(column("auto / 3"), GridPlacement::from_to(0, 3));
    assert_eq!(column("2 / auto"), GridPlacement::from_to(2, 0));
    // The extremes on the valid side
    assert_eq!(column("span 1"), GridPlacement::span(1));
    assert_eq!(column("span 32767"), GridPlacement::span(32767));
    assert_eq!(
        column("1 / span 32767"),
        GridPlacement {
            start: 1,
            end: -32767
        }
    );
    assert_eq!(
        column("32767 / 32767"),
        GridPlacement::from_to(32767, 32767)
    );
    assert_eq!(column("1"), GridPlacement::line(1));
}

#[test]
fn a_placement_that_does_not_parse_is_dropped() {
    for value in [
        "span x",
        "2 / span x",
        "1 / 2 / 3",
        "x / 2",
        "2 / x",
        "first",
        "",
        // A span must be positive (#1986)
        "span 0",
        "span -3",
        "span -32768",
        "1 / span 0",
        "1 / span -3",
        "1 / span -32768",
        // Line 0 does not exist
        "0",
        "0 / 2",
        "1 / 0",
        // Negative lines count from the end in CSS; the placement cannot
        // hold one, since a negative end means a span (#1986)
        "-1",
        "-32768",
        "1 / -1",
        "1 / -32768",
        "-1 / 2",
        "-1 / span 2",
    ] {
        let style = applied(&format!("grid-column: 5; grid-column: {value};"));
        assert_eq!(style.layout.grid_column, GridPlacement::line(5), "{value}");
        let style = applied(&format!("grid-row: 5; grid-row: {value};"));
        assert_eq!(style.layout.grid_row, GridPlacement::line(5), "{value}");
    }
}

fn width(value: &str) -> Size {
    applied(&format!("width: {value};")).sizing.width
}

#[test]
fn calc_operators_and_operands() {
    assert_eq!(width("calc(50% + 2px)"), Size::Fixed(42));
    assert_eq!(width("calc(10 * 3)"), Size::Fixed(30));
    assert_eq!(width("calc(100% / 4)"), Size::Fixed(20));
    assert_eq!(width("calc(100% / 0)"), Size::Fixed(0));
    // Operands that do not parse
    for value in [
        "calc(x + 1)",
        "calc(1 + y)",
        "calc(1x% + 1)",
        "calc(1xpx + 1)",
        "calc(1 * x)",
        "calc(1 / x)",
        "calc(1)",
    ] {
        assert_eq!(width_over_9(value), Size::Fixed(9), "{value}");
    }
}

/// The width after `width: 9` and then `value`: an invalid one leaves 9
fn width_over_9(value: &str) -> Size {
    applied(&format!("width: 9; width: {value};")).sizing.width
}

#[test]
fn a_size_that_does_not_parse_is_dropped() {
    for value in ["wide", "10em", "x%", "-1", "70000", "calc(oops)", ""] {
        assert_eq!(width_over_9(value), Size::Fixed(9), "{value}");
    }
    assert_eq!(width_over_9("auto"), Size::Auto);
    assert_eq!(width_over_9("50%"), Size::Percent(50.0));
    // Every sizing property, and across rules as well as within one
    for property in [
        "height",
        "min-width",
        "max-width",
        "min-height",
        "max-height",
    ] {
        let style = applied(&format!("{property}: 9; {property}: wide;"));
        let got = match property {
            "height" => style.sizing.height,
            "min-width" => style.sizing.min_width,
            "max-width" => style.sizing.max_width,
            "min-height" => style.sizing.min_height,
            _ => style.sizing.max_height,
        };
        assert_eq!(got, Size::Fixed(9), "{property}");
    }
    let sheet = parse_css(".a { width: 10; } .a { width: 10em; }").unwrap();
    assert_eq!(
        sheet.apply(".a", &Style::default()).sizing.width,
        Size::Fixed(10)
    );
}

// ---------------------------------------------------------------------------
// Hue modulo 360, numbers that are not finite, negative percentages (#1988)
// ---------------------------------------------------------------------------

#[test]
fn hsl_hue_is_taken_modulo_360() {
    for (hue, expected) in [
        ("360", Color::rgb(255, 0, 0)),
        ("720", Color::rgb(255, 0, 0)),
        ("-360", Color::rgb(255, 0, 0)),
        ("-720", Color::rgb(255, 0, 0)),
        ("480", Color::rgb(0, 255, 0)),
        ("-400", Color::rgb(255, 0, 170)),
        ("-40", Color::rgb(255, 0, 170)),
        ("3600.5", color("hsl(0.5, 100%, 50%)")),
    ] {
        assert_eq!(color(&format!("hsl({hue}, 100%, 50%)")), expected, "{hue}");
    }
}

#[test]
fn hsl_saturation_and_lightness_are_clamped() {
    assert_eq!(color("hsl(0, 150%, 50%)"), Color::rgb(255, 0, 0));
    assert_eq!(color("hsl(0, -20%, 50%)"), Color::rgb(128, 128, 128));
    assert_eq!(color("hsl(0, 100%, 200%)"), Color::rgb(255, 255, 255));
    assert_eq!(color("hsl(0, 100%, -10%)"), Color::rgb(0, 0, 0));
}

#[test]
fn colors_with_numbers_that_are_not_finite_are_dropped() {
    for value in [
        "hsl(NaN, 100%, 50%)",
        "hsl(inf, 100%, 50%)",
        "hsl(-infinity, 100%, 50%)",
        "hsl(1e400, 100%, 50%)",
        "hsl(0, NaN%, 50%)",
        "hsl(0, 100%, inf%)",
        "hsla(0, 100%, 50%, inf)",
        "rgba(1, 2, 3, inf)",
        "rgba(1, 2, 3, -inf)",
        "rgba(1, 2, 3, NaN%)",
        "rgba(1, 2, 3, 1e400%)",
    ] {
        assert_eq!(color(value), UNSET, "{value}");
    }
}

#[test]
fn numbers_that_are_not_finite_keep_the_earlier_value() {
    for value in ["NaN", "inf", "-inf", "infinity", "1e400", "-1e400"] {
        let style = applied(&format!("opacity: 0.5; opacity: {value};"));
        assert_eq!(style.visual.opacity, 0.5, "opacity: {value}");
        let style = applied(&format!("flex-grow: 2; flex-grow: {value};"));
        assert_eq!(style.layout.flex_grow, 2.0, "flex-grow: {value}");
        let style = applied(&format!("flex: 2; flex: {value};"));
        assert_eq!(style.layout.flex_grow, 2.0, "flex: {value}");
        assert_eq!(
            columns_over_7px(&format!("{value}fr")),
            vec![GridTrack::Fixed(7)],
            "{value}fr"
        );
        assert_eq!(width(&format!("{value}%")), Size::Auto, "{value}%");
        assert_eq!(
            width(&format!("calc({value}% - 2)")),
            Size::Auto,
            "calc {value}%"
        );
        assert_eq!(
            width(&format!("calc(10 * {value})")),
            Size::Auto,
            "calc * {value}"
        );
        assert_eq!(
            width(&format!("calc(10 / {value})")),
            Size::Auto,
            "calc / {value}"
        );
    }
    // The finite extremes still parse
    assert_eq!(applied("opacity: 1e30;").visual.opacity, 1.0);
    assert_eq!(applied("opacity: -1e30;").visual.opacity, 0.0);
    assert_eq!(applied("flex-grow: 1e30;").layout.flex_grow, 1e30);
}

#[test]
fn a_negative_percentage_size_is_dropped() {
    for value in ["-50%", "-0.5%", "-1e30%"] {
        assert_eq!(width(value), Size::Auto, "{value}");
    }
    assert_eq!(width("0%"), Size::Percent(0.0));
    assert_eq!(width("-0%"), Size::Percent(0.0));
    assert_eq!(width("150%"), Size::Percent(150.0));
}
