//! CSS animation declarations resolved against `@keyframes`

use super::value_parsers::parse_number;
use crate::style::{AnimationDirection, AnimationFillMode};

/// `animation-iteration-count`
///
/// Its own type because `KeyframeAnimation` spells "infinite" as 0, and in CSS
/// a count of 0 means the animation does not run at all.
#[derive(Clone, Copy)]
enum Iterations {
    Count(u32),
    Infinite,
}

/// CSS animation properties parsed from declarations
#[derive(Default)]
struct CssAnimationProperties {
    name: Option<String>,
    duration: Option<std::time::Duration>,
    easing: Option<crate::style::Easing>,
    delay: Option<std::time::Duration>,
    iterations: Option<Iterations>,
    direction: Option<AnimationDirection>,
    fill_mode: Option<AnimationFillMode>,
}

/// Parse an animation shorthand value like "fadeIn 0.3s ease-in-out infinite alternate"
fn parse_animation_shorthand(value: &str) -> CssAnimationProperties {
    let mut props = CssAnimationProperties::default();
    let mut found_duration = false;

    for part in crate::style::transition::split_outside_parens(value, char::is_whitespace) {
        // Keywords and units in any ASCII case; the name stays as written
        let name = part;
        let part = &part.to_ascii_lowercase();
        // Try parsing as duration
        if let Some(dur) = crate::style::transition::parse_duration(part) {
            if !found_duration {
                props.duration = Some(dur);
                found_duration = true;
            } else {
                props.delay = Some(dur);
            }
            continue;
        }

        // Try parsing as easing
        if let Some(easing) = crate::style::Easing::parse(part) {
            props.easing = Some(easing);
            continue;
        }

        if let Some(iterations) = parse_iterations(part) {
            props.iterations = Some(iterations);
            continue;
        }
        if let Some(direction) = parse_direction(part) {
            props.direction = Some(direction);
            continue;
        }
        // "none" is a fill mode only after the name: before it, it is the name
        match parse_fill_mode(part) {
            Some(AnimationFillMode::None) if props.name.is_none() => {}
            Some(fill_mode) => {
                props.fill_mode = Some(fill_mode);
                continue;
            }
            None => {}
        }

        // Otherwise treat as animation name (first unrecognized token)
        if props.name.is_none() {
            props.name = Some(name.to_string());
        }
    }

    props
}

/// `infinite` or a count
fn parse_iterations(value: &str) -> Option<Iterations> {
    match value.trim() {
        "infinite" => Some(Iterations::Infinite),
        count => count.parse().ok().map(Iterations::Count),
    }
}

/// An `animation-direction` keyword
fn parse_direction(value: &str) -> Option<AnimationDirection> {
    match value.trim() {
        "normal" => Some(AnimationDirection::Normal),
        "reverse" => Some(AnimationDirection::Reverse),
        "alternate" => Some(AnimationDirection::Alternate),
        "alternate-reverse" => Some(AnimationDirection::AlternateReverse),
        _ => None,
    }
}

/// An `animation-fill-mode` keyword
fn parse_fill_mode(value: &str) -> Option<AnimationFillMode> {
    match value.trim() {
        "none" => Some(AnimationFillMode::None),
        "forwards" => Some(AnimationFillMode::Forwards),
        "backwards" => Some(AnimationFillMode::Backwards),
        "both" => Some(AnimationFillMode::Both),
        _ => None,
    }
}

/// Convert a CSS value to f32 for keyframe interpolation; `None` when it is
/// not a finite number, with or without `px` or `%`
fn css_value_to_f32(value: &str) -> Option<f32> {
    let value = value.trim();
    // Direct number
    if let Some(v) = parse_number(value) {
        return Some(v);
    }
    // px values
    if let Some(num) = value.strip_suffix("px") {
        return parse_number(num.trim());
    }
    // percentage
    if let Some(num) = value.strip_suffix('%') {
        return parse_number(num.trim()).map(|v| v / 100.0);
    }
    None
}

/// Resolve animation for a selector by looking up declarations and @keyframes
pub(super) fn resolve_animation(
    sheet: &super::types::StyleSheet,
    selector: &str,
) -> Option<crate::style::animation::KeyframeAnimation> {
    let anim_props = collect_animation_properties(sheet, selector);

    // A count of 0 runs nothing, as in CSS
    if matches!(anim_props.iterations, Some(Iterations::Count(0))) {
        return None;
    }

    // Need at least an animation name
    let anim_name = anim_props.name.as_ref()?;

    // Look up @keyframes definition
    let keyframes_def = sheet.keyframes_definition(anim_name)?;

    Some(build_animation(anim_name, keyframes_def, &anim_props))
}

/// The animation properties of a selector's rules, in order: a later
/// shorthand resets the earlier longhands, as in CSS
fn collect_animation_properties(
    sheet: &super::types::StyleSheet,
    selector: &str,
) -> CssAnimationProperties {
    use crate::style::transition::parse_duration;

    let mut props = CssAnimationProperties::default();
    for decl in sheet
        .rules(selector)
        .into_iter()
        .flat_map(|rule| &rule.declarations)
    {
        // Keywords and units in any ASCII case (#1990); the name stays as
        // written
        let lowercase = decl.value.to_ascii_lowercase();
        let value = lowercase.as_str();
        match decl.property.as_str() {
            "animation" => props = parse_animation_shorthand(&decl.value),
            "animation-name" => props.name = Some(decl.value.clone()),
            "animation-duration" => props.duration = parse_duration(value),
            "animation-timing-function" => props.easing = crate::style::Easing::parse(value),
            "animation-delay" => props.delay = parse_duration(value),
            "animation-iteration-count" => props.iterations = parse_iterations(value),
            "animation-direction" => props.direction = parse_direction(value),
            "animation-fill-mode" => props.fill_mode = parse_fill_mode(value),
            _ => {}
        }
    }
    props
}

/// The `KeyframeAnimation` for a `@keyframes` definition and the properties
/// that name it
fn build_animation(
    name: &str,
    keyframes_def: &crate::style::KeyframesDefinition,
    anim_props: &CssAnimationProperties,
) -> crate::style::animation::KeyframeAnimation {
    use crate::style::animation::{easing as easing_fns, KeyframeAnimation};

    let mut anim = KeyframeAnimation::new(name);

    // Add keyframes
    for block in &keyframes_def.keyframes {
        anim = anim.keyframe(block.percent, |mut kf| {
            for decl in &block.declarations {
                if let Some(val) = css_value_to_f32(&decl.value) {
                    kf = kf.set(&decl.property, val);
                }
            }
            kf
        });
    }

    // Apply animation properties
    if let Some(duration) = anim_props.duration {
        anim = anim.duration(duration);
    }
    if let Some(delay) = anim_props.delay {
        anim = anim.delay(delay);
    }
    // As in CSS, an animation that names no timing function runs `ease`
    let easing = anim_props
        .easing
        .unwrap_or(crate::style::transition::CSS_EASE);
    anim = match easing {
        crate::style::Easing::Linear => anim.easing(easing_fns::linear),
        crate::style::Easing::EaseIn => anim.easing(easing_fns::ease_in),
        crate::style::Easing::EaseOut => anim.easing(easing_fns::ease_out),
        crate::style::Easing::EaseInOut => anim.easing(easing_fns::ease_in_out),
        crate::style::Easing::CubicBezier(x1, y1, x2, y2) => anim.cubic_bezier(x1, y1, x2, y2),
    };
    match anim_props.iterations {
        Some(Iterations::Infinite) => anim = anim.infinite(),
        Some(Iterations::Count(count)) => anim = anim.iterations(count),
        None => {}
    }
    if let Some(direction) = anim_props.direction {
        anim = anim.direction(direction);
    }
    if let Some(fill_mode) = anim_props.fill_mode {
        anim = anim.fill_mode(fill_mode);
    }
    anim
}

#[cfg(test)]
mod tests {
    use crate::testing::MockTime;
    use serial_test::serial;

    /// `opacity` a quarter of the way through a 1s fade with `timing`
    fn opacity_at_a_quarter(timing: &str) -> f32 {
        let css = format!(
            "@keyframes fade {{ from {{ opacity: 0; }} to {{ opacity: 1; }} }}
             .a {{ animation: fade 1s {timing}; }}"
        );
        let sheet = crate::style::parse_css(&css).unwrap();
        let time = MockTime::new();
        let _clock = time.install();
        let mut anim = sheet.animation(".a").unwrap();
        anim.start();
        time.advance_ms(250);
        anim.get("opacity")
    }

    /// Serial: reduced motion, a global, would finish the animation at once
    #[test]
    #[serial]
    fn a_css_animation_without_a_timing_function_runs_ease() {
        let close = |a: f32, b: f32| (a - b).abs() < 0.03;
        let ease = opacity_at_a_quarter("");
        assert!(close(ease, 0.41), "ease: {ease}");
        assert!(close(opacity_at_a_quarter("ease"), ease));
        let linear = opacity_at_a_quarter("linear");
        assert!(close(linear, 0.25), "linear: {linear}");
        let in_out = opacity_at_a_quarter("ease-in-out");
        assert!(close(in_out, 0.13), "ease-in-out: {in_out}");
    }
}
