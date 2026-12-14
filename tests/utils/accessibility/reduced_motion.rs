//! With reduced motion on, nothing built in moves (#1760): one-shot motion
//! ends at its final value, looping motion holds one still frame, and motion
//! already running stops on the next frame.
//!
//! Reduced motion is one process-wide setting, so every test is `#[serial]`
//! and turns it off again when it ends, even on a failed assertion.

use std::time::Duration;

use revue::layout::Rect;
use revue::render::Buffer;
use revue::style::Color;
use revue::style::{
    Animations, KeyframeAnimation, Transition as CssTransition, TransitionManager, Tween,
};
use revue::utils::animation::{blink, fade_in, pulse, AnimatedValue, Sequence, Spring};
use revue::utils::set_reduced_motion;
use revue::widget::traits::{RenderContext, View};
use revue::widget::{
    AiStream, Animation, AnimationTransition, GradientBox, Presentation, Skeleton, Slide, Spinner,
    SpinnerStyle, StatusIndicator, Transition as SlideTransition, TransitionPhase, TypingStyle,
};
use serial_test::serial;

/// Turns reduced motion on or off for one test, and off again on drop
struct Motion;

impl Motion {
    fn reduced() -> Self {
        set_reduced_motion(true);
        Motion
    }

    fn full() -> Self {
        set_reduced_motion(false);
        Motion
    }
}

impl Drop for Motion {
    fn drop(&mut self) {
        set_reduced_motion(false);
    }
}

fn draw(view: &dyn View, w: u16, h: u16) -> Buffer {
    let mut buffer = Buffer::new(w, h);
    view.render(&mut RenderContext::new(&mut buffer, Rect::new(0, 0, w, h)));
    buffer
}

fn symbol(buffer: &Buffer, x: u16, y: u16) -> char {
    buffer.get(x, y).unwrap().symbol
}

fn row(buffer: &Buffer, y: u16) -> String {
    (0..buffer.width()).map(|x| symbol(buffer, x, y)).collect()
}

const LONG: Duration = Duration::from_secs(60);

// --- style: Tween, keyframes, CSS transitions ---

#[test]
#[serial]
fn a_tween_started_with_reduced_motion_is_at_its_end() {
    let _motion = Motion::reduced();
    let mut tween = Tween::new(0.0, 10.0, LONG);
    tween.start();
    assert!(tween.is_completed());
    assert_eq!(tween.progress(), 1.0);
    assert_eq!(tween.value(), 10.0);

    // It completed when it started: turning motion back on before anything
    // reads it does not run it
    let mut unread = Tween::new(0.0, 10.0, LONG);
    unread.start();
    set_reduced_motion(false);
    assert!(unread.is_completed());
    assert_eq!(unread.value(), 10.0);
}

#[test]
#[serial]
fn an_endless_ping_pong_tween_rests_where_it_started() {
    let _motion = Motion::reduced();
    let mut pulse = Animations::pulse(LONG);
    pulse.start();
    assert_eq!(pulse.value(), 1.0);

    // An odd number of reverse repeats ends back at `from`, an even one at `to`
    let mut odd = Tween::new(0.0, 10.0, LONG).reverse(true).repeat(3);
    odd.start();
    assert_eq!(odd.value(), 0.0);
    let mut even = Tween::new(0.0, 10.0, LONG).reverse(true).repeat(2);
    even.start();
    assert_eq!(even.value(), 10.0);
}

#[test]
#[serial]
fn a_running_tween_stops_when_reduced_motion_turns_on() {
    let _motion = Motion::full();
    let mut tween = Tween::new(0.0, 10.0, LONG);
    tween.start();
    assert!(tween.value() < 1.0);
    assert!(!tween.is_completed());

    set_reduced_motion(true);
    assert!(tween.is_completed());
    assert_eq!(tween.progress(), 1.0);
    assert_eq!(tween.value(), 10.0);
}

#[test]
#[serial]
fn a_running_keyframe_animation_stops_when_reduced_motion_turns_on() {
    let _motion = Motion::full();
    let mut fade = KeyframeAnimation::new("fade")
        .keyframe(0, |kf| kf.set("opacity", 0.0))
        .keyframe(100, |kf| kf.set("opacity", 1.0))
        .duration(LONG)
        .fill_mode(revue::style::AnimationFillMode::Forwards);
    fade.start();
    assert!(fade.get("opacity") < 0.5);

    set_reduced_motion(true);
    assert_eq!(fade.get("opacity"), 1.0);
    assert!(fade.is_completed());
}

#[test]
#[serial]
fn a_keyframe_animation_ended_by_reduced_motion_applies_only_with_a_forwards_fill() {
    use revue::style::AnimationFillMode;
    let _motion = Motion::reduced();
    let fade = |fill| {
        KeyframeAnimation::new("fade")
            .keyframe(0, |kf| kf.set("opacity", 0.0))
            .keyframe(100, |kf| kf.set("opacity", 1.0))
            .duration(LONG)
            .fill_mode(fill)
    };
    for (fill, applies) in [
        (AnimationFillMode::None, None),
        (AnimationFillMode::Backwards, None),
        (AnimationFillMode::Forwards, Some(1.0)),
        (AnimationFillMode::Both, Some(1.0)),
    ] {
        let mut anim = fade(fill);
        anim.start();
        assert_eq!(anim.get_if_in_effect("opacity"), applies, "{fill:?}");
    }
}

/// #1973: `progress` agrees with `get` once reduced motion ended the
/// animation: at its end with a forwards fill, at its start without
#[test]
#[serial]
fn a_keyframe_animation_ended_by_reduced_motion_reports_the_progress_it_shows() {
    use revue::style::AnimationFillMode;
    let _motion = Motion::reduced();
    for (fill, progress, opacity) in [
        (AnimationFillMode::None, 0.0, 0.0),
        (AnimationFillMode::Backwards, 0.0, 0.0),
        (AnimationFillMode::Forwards, 1.0, 1.0),
        (AnimationFillMode::Both, 1.0, 1.0),
    ] {
        let mut anim = KeyframeAnimation::new("fade")
            .keyframe(0, |kf| kf.set("opacity", 0.0))
            .keyframe(100, |kf| kf.set("opacity", 1.0))
            .duration(LONG)
            .fill_mode(fill);
        assert_eq!(anim.progress(), 0.0, "{fill:?} before start");
        anim.start();
        assert!(anim.is_completed(), "{fill:?}");
        assert_eq!(anim.progress(), progress, "{fill:?}");
        assert_eq!(anim.get("opacity"), opacity, "{fill:?}");
    }
}

#[test]
#[serial]
fn a_running_keyframe_animation_stopped_by_reduced_motion_reports_its_end() {
    let _motion = Motion::full();
    let mut fade = KeyframeAnimation::new("fade")
        .keyframe(0, |kf| kf.set("opacity", 0.0))
        .keyframe(100, |kf| kf.set("opacity", 1.0))
        .duration(LONG)
        .fill_mode(revue::style::AnimationFillMode::Forwards);
    fade.start();
    set_reduced_motion(true);
    assert_eq!(fade.get("opacity"), 1.0);
    assert_eq!(fade.progress(), 1.0);
}

#[test]
#[serial]
fn an_endless_blink_keyframe_rests_on() {
    let _motion = Motion::reduced();
    let mut blink = KeyframeAnimation::new("blink")
        .keyframe(0, |kf| kf.set("opacity", 1.0))
        .keyframe(50, |kf| kf.set("opacity", 0.0))
        .keyframe(100, |kf| kf.set("opacity", 1.0))
        .duration(LONG)
        .infinite();
    blink.start();
    assert_eq!(blink.get("opacity"), 1.0);
    assert!(!blink.is_running());
}

#[test]
#[serial]
fn running_css_transitions_end_when_reduced_motion_turns_on() {
    let _motion = Motion::full();
    let slow = CssTransition::new("opacity", LONG);
    let mut manager = TransitionManager::new();
    manager.start("opacity", 0.0, 1.0, &slow);
    manager.start_for_node("btn", "opacity", 0.0, 1.0, &slow);
    manager.update(Duration::from_millis(16));
    manager.update_nodes(Duration::from_millis(16));
    assert!(manager.get("opacity").is_some());
    assert!(manager.get_for_node("btn", "opacity").is_some());

    set_reduced_motion(true);
    manager.update(Duration::from_millis(16));
    manager.update_nodes(Duration::from_millis(16));
    // No transition value left: each property takes its final value
    assert_eq!(manager.get("opacity"), None);
    assert_eq!(manager.get_for_node("btn", "opacity"), None);
    assert!(!manager.has_active());
}

// --- utils::animation ---

#[test]
#[serial]
fn an_animated_value_is_at_its_target() {
    let _motion = Motion::full();
    let mut value = AnimatedValue::new(0.0_f64, LONG);
    value.animate_to(10.0);
    assert!(*value.value() < 1.0);
    assert!(!value.is_complete());

    set_reduced_motion(true);
    assert!(value.is_complete());
    assert_eq!(*value.value(), 10.0);
}

#[test]
#[serial]
fn a_spring_snaps_to_its_target() {
    let _motion = Motion::reduced();
    let mut spring = Spring::new(0.0, 10.0);
    assert_eq!(spring.tick(), 10.0);
    assert_eq!(spring.velocity(), 0.0);
    assert!(spring.is_settled());
}

#[test]
#[serial]
fn a_one_shot_sequence_ends_at_its_last_target() {
    let _motion = Motion::reduced();
    let mut fade = fade_in(60_000);
    fade.start();
    assert_eq!(fade.value(), 1.0);
    assert!(fade.is_complete());
    // It completed when it started: turning motion back on before anything
    // reads it does not run it
    let mut unread = fade_in(60_000);
    unread.start();
    set_reduced_motion(false);
    assert!(unread.is_complete());
    assert_eq!(unread.value(), 1.0);
    set_reduced_motion(true);

    let mut steps = Sequence::new().then(LONG, 0.8).then(LONG, 0.3);
    steps.start();
    assert_eq!(steps.value(), 0.3);
}

#[test]
#[serial]
fn a_repeating_sequence_holds_its_first_target() {
    let _motion = Motion::full();
    // Blink: on for the first half, off for the second
    let mut blinking = blink(120_000);
    blinking.start();
    let _ = blinking.value();
    assert!(blinking.is_running());

    set_reduced_motion(true);
    assert_eq!(blinking.value(), 1.0);
    assert!(blinking.is_complete());

    let mut pulsing = pulse(120_000);
    pulsing.start();
    assert_eq!(pulsing.value(), 1.0);
}

// --- widgets ---

#[test]
#[serial]
fn a_spinner_holds_its_first_frame() {
    let _motion = Motion::reduced();
    let mut spinner = Spinner::new();
    let first = SpinnerStyle::Dots.frames()[0].chars().next().unwrap();
    for _ in 0..5 {
        spinner.tick();
        assert_eq!(symbol(&draw(&spinner, 4, 1), 0, 0), first);
    }
    // The frame still counts, so it moves on when motion is back
    set_reduced_motion(false);
    assert_ne!(symbol(&draw(&spinner, 4, 1), 0, 0), first);
}

#[test]
#[serial]
fn a_pulsing_status_dot_stays_shown() {
    let _motion = Motion::full();
    // Frames 6 and 7 of the 8-frame cycle hide the dot
    let hidden_frame = StatusIndicator::online().pulsing(true).frame(6);
    assert_eq!(symbol(&draw(&hidden_frame, 2, 1), 0, 0), ' ');

    set_reduced_motion(true);
    for frame in 0..8 {
        let dot = StatusIndicator::online().pulsing(true).frame(frame);
        assert_ne!(symbol(&draw(&dot, 2, 1), 0, 0), ' ', "frame {frame}");
    }
}

#[test]
#[serial]
fn a_skeleton_is_drawn_still() {
    let _motion = Motion::full();
    let shading = |frame| symbol(&draw(&Skeleton::new().width(4).frame(frame), 4, 1), 0, 0);
    assert_eq!(shading(2), '▓');

    set_reduced_motion(true);
    let still = symbol(&draw(&Skeleton::new().width(4).no_animate(), 4, 1), 0, 0);
    for frame in 0..4 {
        assert_eq!(shading(frame), still, "frame {frame}");
    }
}

#[test]
#[serial]
fn an_animated_gradient_box_is_drawn_still() {
    let _motion = Motion::full();
    let colors = |b: &GradientBox| -> Vec<Option<Color>> {
        let buffer = draw(b, 6, 1);
        (0..6).map(|x| buffer.get(x, 0).unwrap().bg).collect()
    };
    let still = colors(&GradientBox::horizontal(Color::BLUE, Color::RED, 6, 1));
    let mut moving = GradientBox::horizontal(Color::BLUE, Color::RED, 6, 1).animate(true);
    moving.update_animation(Duration::from_secs(1));
    assert_ne!(colors(&moving), still);

    let before = colors(&moving);

    set_reduced_motion(true);
    assert_eq!(colors(&moving), still);
    moving.update_animation(Duration::from_secs(1));
    assert_eq!(colors(&moving), still);

    // The offset held: with motion back it goes on from where it was
    set_reduced_motion(false);
    assert_eq!(colors(&moving), before);
}

#[test]
#[serial]
fn ai_stream_text_appears_at_once() {
    let _motion = Motion::reduced();
    let mut stream = AiStream::new()
        .typing_style(TypingStyle::Character)
        .typing_speed(60_000)
        .wrap(false)
        .content("hello there");
    stream.tick();
    assert!(row(&draw(&stream, 20, 1), 0).starts_with("hello there"));
}

#[test]
#[serial]
fn ai_stream_cursor_and_thinking_glyph_hold_still() {
    let _motion = Motion::full();
    let mut stream = AiStream::new()
        .typing_style(TypingStyle::Character)
        .typing_speed(60_000)
        .wrap(false)
        .content("hi");
    // An odd frame hides the blinking cursor
    stream.tick();
    let cursor_cell = |s: &AiStream| symbol(&draw(s, 10, 1), 0, 0);
    assert_eq!(cursor_cell(&stream), ' ');

    set_reduced_motion(true);
    assert_ne!(cursor_cell(&stream), ' ');

    // The thinking glyph, before any text, holds its first frame
    let thinking = AiStream::new().content("");
    let first = symbol(&draw(&thinking, 20, 1), 0, 0);
    let mut later = AiStream::new().content("");
    set_reduced_motion(false);
    later.tick();
    assert_ne!(symbol(&draw(&later, 20, 1), 0, 0), first);
    set_reduced_motion(true);
    assert_eq!(symbol(&draw(&later, 20, 1), 0, 0), first);
}

#[test]
#[serial]
fn a_slide_change_shows_the_new_slide_in_place() {
    let _motion = Motion::full();
    let deck = || {
        Presentation::new()
            .slide(Slide::new("First"))
            .slide(Slide::new("Second"))
            .transition(SlideTransition::SlideLeft)
    };
    let mut settled = deck();
    settled.next_slide();
    settled.tick(10.0);
    let settled = draw(&settled, 30, 8);

    let mut moving = deck();
    moving.next_slide();
    let mid = draw(&moving, 30, 8);
    assert_ne!(
        (0..8).map(|y| row(&mid, y)).collect::<Vec<_>>(),
        (0..8).map(|y| row(&settled, y)).collect::<Vec<_>>()
    );

    set_reduced_motion(true);
    let now = draw(&moving, 30, 8);
    assert_eq!(
        (0..8).map(|y| row(&now, y)).collect::<Vec<_>>(),
        (0..8).map(|y| row(&settled, y)).collect::<Vec<_>>()
    );
}

#[test]
#[serial]
fn a_transition_shows_and_hides_at_once() {
    let _motion = Motion::reduced();
    let slow = Animation::fade().duration(60_000);
    let mut t = AnimationTransition::new("hello").animations(slow.clone(), slow.clone());
    t.hide();
    t.show();
    assert_eq!(t.phase(), TransitionPhase::Visible);
    assert_eq!(row(&draw(&t, 5, 1), 0), "hello");

    t.hide();
    assert_eq!(t.phase(), TransitionPhase::Hidden);
    assert!(!t.is_visible());
}

#[test]
#[serial]
fn a_running_transition_ends_when_reduced_motion_turns_on() {
    let _motion = Motion::full();
    let slow = Animation::fade().duration(60_000);
    let mut t = AnimationTransition::new("hello").animations(slow.clone(), slow);
    t.hide();
    t.update();
    t.show();
    assert_eq!(t.phase(), TransitionPhase::Entering);

    set_reduced_motion(true);
    // Drawn whole before the next update
    assert_eq!(row(&draw(&t, 5, 1), 0), "hello");
    t.update();
    assert_eq!(t.phase(), TransitionPhase::Visible);
}

#[test]
#[serial]
fn css_transitions_started_with_reduced_motion_never_run() {
    let _motion = Motion::full();
    let slow = CssTransition::new("opacity", Duration::from_secs(1));
    let mut manager = TransitionManager::new();
    manager.start("opacity", 0.0, 1.0, &slow);
    assert_eq!(manager.get("opacity"), Some(0.0));

    set_reduced_motion(true);
    // Starting again drops the running one and adds nothing
    manager.start("opacity", 0.0, 1.0, &slow);
    assert_eq!(manager.get("opacity"), None);
    manager.start_for_node("btn", "opacity", 0.0, 1.0, &slow);
    assert_eq!(manager.get_for_node("btn", "opacity"), None);
    assert!(!manager.has_active());
}

/// #1973: starting a node's transition again under reduced motion drops the
/// running one at once, as `start` does, not on the next `update_nodes`
#[test]
#[serial]
fn a_node_transition_started_again_with_reduced_motion_drops_the_running_one() {
    let _motion = Motion::full();
    let slow = CssTransition::new("opacity", Duration::from_secs(1));
    let mut manager = TransitionManager::new();
    manager.start_for_node("btn", "opacity", 0.0, 1.0, &slow);
    manager.start_for_node("btn", "width", 0.0, 10.0, &slow);
    manager.start_for_node("card", "opacity", 0.0, 1.0, &slow);
    assert_eq!(manager.get_for_node("btn", "opacity"), Some(0.0));

    set_reduced_motion(true);
    manager.start_for_node("btn", "opacity", 0.0, 1.0, &slow);
    assert_eq!(manager.get_for_node("btn", "opacity"), None);
    // The node's other properties and other nodes keep running
    assert_eq!(manager.get_for_node("btn", "width"), Some(0.0));
    assert_eq!(manager.get_for_node("card", "opacity"), Some(0.0));
    assert!(manager.node_has_active("btn"));

    // Its last property gone, the node is no longer listed as active
    manager.start_for_node("btn", "width", 0.0, 10.0, &slow);
    assert!(!manager.node_has_active("btn"));
    let ids: Vec<&str> = manager.active_node_ids().collect();
    assert_eq!(ids, ["card"]);
}

#[test]
#[serial]
fn effective_duration_is_zero_with_reduced_motion() {
    let second = Duration::from_secs(1);
    let motion = Motion::full();
    assert!(!revue::style::should_skip_animation());
    assert_eq!(revue::style::effective_duration(second), second);
    drop(motion);
    let _motion = Motion::reduced();
    assert!(revue::style::should_skip_animation());
    assert_eq!(revue::style::effective_duration(second), Duration::ZERO);
}
