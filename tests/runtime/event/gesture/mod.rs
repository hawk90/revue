//! Gesture recognition tests

use revue::event::{
    DragGesture, Gesture, GestureConfig, GestureRecognizer, GestureState, LongPressGesture,
    MouseButton, MouseEvent, MouseEventKind, PinchDirection, PinchGesture, SwipeDirection,
    SwipeGesture, TapGesture,
};
use revue::testing::MockTime;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

/// Poll for a condition with a timeout, returning when the condition becomes true
/// or the timeout elapses. Returns true if condition was met, false on timeout.
fn poll_until<F>(mut condition: F, timeout_ms: u64) -> bool
where
    F: FnMut() -> bool,
{
    let start = Instant::now();
    let timeout = Duration::from_millis(timeout_ms);
    let poll_interval = Duration::from_millis(2);

    while start.elapsed() < timeout {
        if condition() {
            return true;
        }
        thread::sleep(poll_interval);
    }
    false
}

#[test]
fn test_swipe_direction() {
    assert!(SwipeDirection::Up.is_vertical());
    assert!(SwipeDirection::Down.is_vertical());
    assert!(SwipeDirection::Left.is_horizontal());
    assert!(SwipeDirection::Right.is_horizontal());
}

#[test]
fn test_gesture_config_default() {
    let config = GestureConfig::default();
    assert_eq!(config.swipe_threshold, 3);
    assert_eq!(config.long_press_duration, Duration::from_millis(500));
}

#[test]
fn test_recognizer_creation() {
    let recognizer = GestureRecognizer::new();
    assert!(recognizer.is_enabled());
}

#[test]
fn test_recognizer_enable_disable() {
    let mut recognizer = GestureRecognizer::new();
    assert!(recognizer.is_enabled());

    recognizer.set_enabled(false);
    assert!(!recognizer.is_enabled());

    recognizer.set_enabled(true);
    assert!(recognizer.is_enabled());
}

#[test]
fn test_tap_gesture() {
    let mut recognizer = GestureRecognizer::new();
    let tapped = Arc::new(AtomicBool::new(false));
    let tapped_clone = Arc::clone(&tapped);

    recognizer.on_tap(move |tap| {
        assert_eq!(tap.x, 10);
        assert_eq!(tap.y, 5);
        tapped_clone.store(true, Ordering::SeqCst);
    });

    // Press
    let down_event = MouseEvent::new(10, 5, MouseEventKind::Down(MouseButton::Left));
    recognizer.handle_mouse_event(&down_event);

    // Release at same position (tap)
    let up_event = MouseEvent::new(10, 5, MouseEventKind::Up(MouseButton::Left));
    recognizer.handle_mouse_event(&up_event);

    assert!(tapped.load(Ordering::SeqCst));
}

#[test]
fn test_swipe_gesture() {
    let mut recognizer = GestureRecognizer::new();
    recognizer.set_swipe_threshold(2);

    let swiped = Arc::new(AtomicBool::new(false));
    let swiped_clone = Arc::clone(&swiped);

    recognizer.on_swipe(move |swipe| {
        assert_eq!(swipe.direction, SwipeDirection::Right);
        swiped_clone.store(true, Ordering::SeqCst);
    });

    // Press
    let down_event = MouseEvent::new(0, 5, MouseEventKind::Down(MouseButton::Left));
    recognizer.handle_mouse_event(&down_event);

    // Release far to the right (swipe)
    let up_event = MouseEvent::new(20, 5, MouseEventKind::Up(MouseButton::Left));
    recognizer.handle_mouse_event(&up_event);

    assert!(swiped.load(Ordering::SeqCst));
}

#[test]
fn test_drag_gesture() {
    let mut recognizer = GestureRecognizer::new();
    recognizer.set_drag_threshold(1);

    let drag_count = Arc::new(AtomicUsize::new(0));
    let count_clone = Arc::clone(&drag_count);

    recognizer.on_drag(move |_| {
        count_clone.fetch_add(1, Ordering::SeqCst);
    });

    // Press
    let down_event = MouseEvent::new(5, 5, MouseEventKind::Down(MouseButton::Left));
    recognizer.handle_mouse_event(&down_event);

    // Drag
    let drag_event = MouseEvent::new(10, 10, MouseEventKind::Drag(MouseButton::Left));
    recognizer.handle_mouse_event(&drag_event);

    // Release
    let up_event = MouseEvent::new(15, 15, MouseEventKind::Up(MouseButton::Left));
    recognizer.handle_mouse_event(&up_event);

    // Should have at least 2 drag events (start and end)
    assert!(drag_count.load(Ordering::SeqCst) >= 2);
}

#[test]
fn test_pinch_gesture() {
    let mut recognizer = GestureRecognizer::new();

    let pinched = Arc::new(AtomicBool::new(false));
    let pinched_clone = Arc::clone(&pinched);

    recognizer.on_pinch(move |pinch| {
        assert_eq!(pinch.direction, PinchDirection::Out);
        pinched_clone.store(true, Ordering::SeqCst);
    });

    // Ctrl+scroll up = pinch out
    let scroll_event = MouseEvent {
        x: 10,
        y: 10,
        kind: MouseEventKind::ScrollUp,
        ctrl: true,
        alt: false,
        shift: false,
    };
    recognizer.handle_mouse_event(&scroll_event);

    assert!(pinched.load(Ordering::SeqCst));
}

#[test]
fn test_long_press() {
    let mut recognizer = GestureRecognizer::new();
    recognizer.set_long_press_duration(Duration::from_millis(10));

    let long_pressed = Arc::new(AtomicBool::new(false));
    let lp_clone = Arc::clone(&long_pressed);

    recognizer.on_long_press(move |_| {
        lp_clone.store(true, Ordering::SeqCst);
    });

    // Press
    let down_event = MouseEvent::new(5, 5, MouseEventKind::Down(MouseButton::Left));
    recognizer.handle_mouse_event(&down_event);

    // Wait for long press with polling
    let result = poll_until(
        || {
            recognizer.check_long_press();
            long_pressed.load(Ordering::SeqCst)
        },
        100,
    );

    assert!(result, "Long press should have been triggered");
    assert!(long_pressed.load(Ordering::SeqCst));
}

#[test]
fn test_gesture_data_methods() {
    let swipe = SwipeGesture {
        direction: SwipeDirection::Right,
        start_x: 0,
        start_y: 10,
        end_x: 20,
        end_y: 15,
        distance: 21.2,
        velocity: 100.0,
        duration: Duration::from_millis(200),
        button: MouseButton::Left,
    };

    assert_eq!(swipe.delta_x(), 20);
    assert_eq!(swipe.delta_y(), 5);

    let drag = DragGesture {
        start_x: 0,
        start_y: 0,
        current_x: 10,
        current_y: 10,
        prev_x: 8,
        prev_y: 8,
        total_distance: 14.14,
        duration: Duration::from_millis(100),
        button: MouseButton::Left,
        state: GestureState::Active,
    };

    assert_eq!(drag.delta_x(), 2);
    assert_eq!(drag.delta_y(), 2);
    assert_eq!(drag.total_delta_x(), 10);
    assert_eq!(drag.total_delta_y(), 10);
}

#[test]
fn test_recognizer_disabled() {
    let mut recognizer = GestureRecognizer::new();
    recognizer.set_enabled(false);

    let tapped = Arc::new(AtomicBool::new(false));
    let tapped_clone = Arc::clone(&tapped);

    recognizer.on_tap(move |_| {
        tapped_clone.store(true, Ordering::SeqCst);
    });

    let down_event = MouseEvent::new(10, 5, MouseEventKind::Down(MouseButton::Left));
    recognizer.handle_mouse_event(&down_event);

    let up_event = MouseEvent::new(10, 5, MouseEventKind::Up(MouseButton::Left));
    recognizer.handle_mouse_event(&up_event);

    // Should not have been called because recognizer is disabled
    assert!(!tapped.load(Ordering::SeqCst));
}

#[test]
fn test_clear_handlers() {
    let time = MockTime::new();
    let _clock = time.install();
    let mut recognizer = GestureRecognizer::new();
    let calls = Arc::new(AtomicUsize::new(0));
    macro_rules! count {
        ($on:ident) => {{
            let calls = Arc::clone(&calls);
            recognizer.$on(move |_| {
                calls.fetch_add(1, Ordering::SeqCst);
            });
        }};
    }
    count!(on_tap);
    count!(on_double_tap);
    count!(on_swipe);
    count!(on_drag);
    count!(on_long_press);
    count!(on_pinch);
    count!(on_gesture);

    recognizer.clear_handlers();

    // A tap, a double tap, a swipe with its drag, a long press and a pinch
    tap_at(&mut recognizer, 10, 10, MouseButton::Left);
    tap_at(&mut recognizer, 10, 10, MouseButton::Left);
    stroke(&mut recognizer, &time, 5, Duration::from_millis(50));
    recognizer.handle_mouse_event(&press(0));
    time.advance(Duration::from_secs(1));
    assert!(recognizer.check_long_press().is_some());
    recognizer.handle_mouse_event(&ctrl_scroll(MouseEventKind::ScrollUp));

    assert_eq!(calls.load(Ordering::SeqCst), 0);
}

#[test]
fn test_gesture_state_default() {
    let state = GestureState::default();
    assert_eq!(state, GestureState::Idle);
}

#[test]
fn test_gesture_state_clone() {
    let state = GestureState::Active;
    let cloned = state;
    assert_eq!(state, cloned);
}

#[test]
fn test_pinch_direction_clone() {
    let dir = PinchDirection::In;
    let cloned = dir;
    assert_eq!(dir, cloned);
}

#[test]
fn test_swipe_direction_clone() {
    let dir = SwipeDirection::Up;
    let cloned = dir;
    assert_eq!(dir, cloned);
}

#[test]
fn test_gesture_config_fields() {
    let config = GestureConfig {
        swipe_threshold: 5,
        swipe_max_duration: Duration::from_millis(400),
        swipe_min_velocity: 15.0,
        long_press_duration: Duration::from_millis(800),
        drag_threshold: 3,
        pinch_scale_per_scroll: 0.2,
        double_tap_interval: Duration::from_millis(400),
        double_tap_distance: 3,
    };

    assert_eq!(config.swipe_threshold, 5);
    assert_eq!(config.long_press_duration, Duration::from_millis(800));
}

#[test]
fn test_recognizer_with_config() {
    let config = GestureConfig {
        swipe_threshold: 10,
        ..GestureConfig::default()
    };
    let recognizer = GestureRecognizer::with_config(config);
    assert_eq!(recognizer.config().swipe_threshold, 10);
}

#[test]
fn test_recognizer_set_config() {
    let mut recognizer = GestureRecognizer::new();
    let config = GestureConfig {
        swipe_threshold: 10,
        ..GestureConfig::default()
    };
    recognizer.set_config(config);
    assert_eq!(recognizer.config().swipe_threshold, 10);
}

#[test]
fn test_recognizer_set_long_press_duration() {
    let mut recognizer = GestureRecognizer::new();
    recognizer.set_long_press_duration(Duration::from_millis(1000));
    assert_eq!(
        recognizer.config().long_press_duration,
        Duration::from_millis(1000)
    );
}

#[test]
fn test_recognizer_set_swipe_threshold() {
    let mut recognizer = GestureRecognizer::new();
    recognizer.set_swipe_threshold(10);
    assert_eq!(recognizer.config().swipe_threshold, 10);
}

#[test]
fn test_recognizer_set_drag_threshold() {
    let mut recognizer = GestureRecognizer::new();
    recognizer.set_drag_threshold(5);
    assert_eq!(recognizer.config().drag_threshold, 5);
}

#[test]
fn test_recognizer_reset() {
    let mut recognizer = GestureRecognizer::new();

    // Press a button
    let down_event = MouseEvent::new(10, 10, MouseEventKind::Down(MouseButton::Left));
    recognizer.handle_mouse_event(&down_event);

    // Reset should clear state
    recognizer.reset();

    // After reset, the button should be considered released
    let up_event = MouseEvent::new(10, 10, MouseEventKind::Up(MouseButton::Left));
    let result = recognizer.handle_mouse_event(&up_event);
    assert!(result.is_none()); // Should be None because button wasn't tracked
}

#[test]
fn test_recognizer_cancel_gesture() {
    let mut recognizer = GestureRecognizer::new();
    recognizer.set_drag_threshold(1);

    // Start drag
    let down_event = MouseEvent::new(5, 5, MouseEventKind::Down(MouseButton::Left));
    recognizer.handle_mouse_event(&down_event);

    let drag_event = MouseEvent::new(20, 20, MouseEventKind::Drag(MouseButton::Left));
    recognizer.handle_mouse_event(&drag_event);

    // Cancel should emit a cancelled drag
    recognizer.cancel_gesture();

    // After cancel, state should be reset
    let up_event = MouseEvent::new(20, 20, MouseEventKind::Up(MouseButton::Left));
    let result = recognizer.handle_mouse_event(&up_event);
    assert!(result.is_none());
}

#[test]
fn test_recognizer_default() {
    let recognizer = GestureRecognizer::default();
    assert!(recognizer.is_enabled());
}

#[test]
fn test_swipe_gesture_negative_delta() {
    let swipe = SwipeGesture {
        direction: SwipeDirection::Left,
        start_x: 20,
        start_y: 10,
        end_x: 5,
        end_y: 10,
        distance: 15.0,
        velocity: 75.0,
        duration: Duration::from_millis(200),
        button: MouseButton::Left,
    };

    assert_eq!(swipe.delta_x(), -15);
    assert_eq!(swipe.delta_y(), 0);
}

#[test]
fn test_drag_gesture_negative_delta() {
    let drag = DragGesture {
        start_x: 20,
        start_y: 20,
        current_x: 10,
        current_y: 10,
        prev_x: 15,
        prev_y: 15,
        total_distance: 14.14,
        duration: Duration::from_millis(100),
        button: MouseButton::Left,
        state: GestureState::Active,
    };

    assert_eq!(drag.delta_x(), -5);
    assert_eq!(drag.delta_y(), -5);
    assert_eq!(drag.total_delta_x(), -10);
    assert_eq!(drag.total_delta_y(), -10);
}

#[test]
fn test_tap_gesture_fields() {
    let tap = TapGesture {
        x: 10,
        y: 20,
        button: MouseButton::Right,
        count: 2,
    };

    assert_eq!(tap.x, 10);
    assert_eq!(tap.y, 20);
    assert_eq!(tap.button, MouseButton::Right);
    assert_eq!(tap.count, 2);
}

#[test]
fn test_long_press_gesture_fields() {
    let gesture = LongPressGesture {
        x: 15,
        y: 25,
        duration: Duration::from_millis(600),
        button: MouseButton::Left,
    };

    assert_eq!(gesture.x, 15);
    assert_eq!(gesture.y, 25);
    assert_eq!(gesture.duration, Duration::from_millis(600));
    assert_eq!(gesture.button, MouseButton::Left);
}

#[test]
fn test_pinch_gesture_fields() {
    let pinch = PinchGesture {
        direction: PinchDirection::Out,
        x: 50,
        y: 50,
        scale: 1.1,
        cumulative_scale: 1.21,
    };

    assert_eq!(pinch.direction, PinchDirection::Out);
    assert_eq!(pinch.x, 50);
    assert_eq!(pinch.y, 50);
    assert_eq!(pinch.scale, 1.1);
    assert_eq!(pinch.cumulative_scale, 1.21);
}

#[test]
fn test_pinch_in_gesture() {
    let mut recognizer = GestureRecognizer::new();

    let pinched_in = Arc::new(AtomicBool::new(false));
    let pinched_clone = Arc::clone(&pinched_in);

    recognizer.on_pinch(move |pinch| {
        if pinch.direction == PinchDirection::In {
            pinched_clone.store(true, Ordering::SeqCst);
        }
    });

    // Ctrl+scroll down = pinch in
    let scroll_event = MouseEvent {
        x: 10,
        y: 10,
        kind: MouseEventKind::ScrollDown,
        ctrl: true,
        alt: false,
        shift: false,
    };
    recognizer.handle_mouse_event(&scroll_event);

    assert!(pinched_in.load(Ordering::SeqCst));
}

#[test]
fn test_scroll_without_ctrl() {
    let mut recognizer = GestureRecognizer::new();

    // Scroll without Ctrl should not trigger pinch
    let scroll_event = MouseEvent {
        x: 10,
        y: 10,
        kind: MouseEventKind::ScrollUp,
        ctrl: false,
        alt: false,
        shift: false,
    };
    let result = recognizer.handle_mouse_event(&scroll_event);
    assert!(result.is_none());
}

#[test]
fn test_double_tap() {
    let mut recognizer = GestureRecognizer::new();

    let double_tapped = Arc::new(AtomicBool::new(false));
    let dt_clone = Arc::clone(&double_tapped);

    recognizer.on_double_tap(move |tap| {
        assert_eq!(tap.count, 2);
        dt_clone.store(true, Ordering::SeqCst);
    });

    // First tap
    let down1 = MouseEvent::new(10, 10, MouseEventKind::Down(MouseButton::Left));
    recognizer.handle_mouse_event(&down1);
    let up1 = MouseEvent::new(10, 10, MouseEventKind::Up(MouseButton::Left));
    recognizer.handle_mouse_event(&up1);

    // Second tap (quickly)
    let down2 = MouseEvent::new(10, 10, MouseEventKind::Down(MouseButton::Left));
    recognizer.handle_mouse_event(&down2);
    let up2 = MouseEvent::new(10, 10, MouseEventKind::Up(MouseButton::Left));
    recognizer.handle_mouse_event(&up2);

    assert!(double_tapped.load(Ordering::SeqCst));
}

#[test]
fn test_generic_gesture_handler() {
    let mut recognizer = GestureRecognizer::new();

    let gesture_received = Arc::new(AtomicBool::new(false));
    let gr_clone = Arc::clone(&gesture_received);

    recognizer.on_gesture(move |_| {
        gr_clone.store(true, Ordering::SeqCst);
    });

    // Tap should trigger generic handler
    let down_event = MouseEvent::new(10, 5, MouseEventKind::Down(MouseButton::Left));
    recognizer.handle_mouse_event(&down_event);
    let up_event = MouseEvent::new(10, 5, MouseEventKind::Up(MouseButton::Left));
    recognizer.handle_mouse_event(&up_event);

    assert!(gesture_received.load(Ordering::SeqCst));
}

#[test]
fn test_move_event() {
    let mut recognizer = GestureRecognizer::new();

    // Move events just update position, don't trigger gestures
    let move_event = MouseEvent {
        x: 20,
        y: 30,
        kind: MouseEventKind::Move,
        ctrl: false,
        alt: false,
        shift: false,
    };
    let result = recognizer.handle_mouse_event(&move_event);
    assert!(result.is_none());
}

#[test]
fn test_horizontal_scroll_events() {
    let mut recognizer = GestureRecognizer::new();

    // Horizontal scroll events don't trigger gestures currently
    let scroll_left = MouseEvent {
        x: 10,
        y: 10,
        kind: MouseEventKind::ScrollLeft,
        ctrl: false,
        alt: false,
        shift: false,
    };
    assert!(recognizer.handle_mouse_event(&scroll_left).is_none());

    let scroll_right = MouseEvent {
        x: 10,
        y: 10,
        kind: MouseEventKind::ScrollRight,
        ctrl: false,
        alt: false,
        shift: false,
    };
    assert!(recognizer.handle_mouse_event(&scroll_right).is_none());
}

#[test]
fn test_check_long_press_disabled() {
    let mut recognizer = GestureRecognizer::new();
    recognizer.set_enabled(false);

    let result = recognizer.check_long_press();
    assert!(result.is_none());
}

#[test]
fn test_check_long_press_no_button_down() {
    let mut recognizer = GestureRecognizer::new();

    let result = recognizer.check_long_press();
    assert!(result.is_none());
}

#[test]
fn test_button_up_wrong_button() {
    let mut recognizer = GestureRecognizer::new();

    // Press left button
    let down_event = MouseEvent::new(10, 10, MouseEventKind::Down(MouseButton::Left));
    recognizer.handle_mouse_event(&down_event);

    // Release right button (wrong button)
    let up_event = MouseEvent::new(10, 10, MouseEventKind::Up(MouseButton::Right));
    let result = recognizer.handle_mouse_event(&up_event);
    assert!(result.is_none());
}

#[test]
fn test_drag_wrong_button() {
    let mut recognizer = GestureRecognizer::new();

    // Press left button
    let down_event = MouseEvent::new(10, 10, MouseEventKind::Down(MouseButton::Left));
    recognizer.handle_mouse_event(&down_event);

    // Drag with right button (wrong button)
    let drag_event = MouseEvent::new(20, 20, MouseEventKind::Drag(MouseButton::Right));
    let result = recognizer.handle_mouse_event(&drag_event);
    assert!(result.is_none());
}

#[test]
fn test_swipe_too_slow() {
    let mut recognizer = GestureRecognizer::new();
    recognizer.set_swipe_threshold(2);
    // Set very high min velocity to make swipes fail
    let mut config = recognizer.config().clone();
    config.swipe_min_velocity = 100000.0;
    recognizer.set_config(config);

    // Press
    let down_event = MouseEvent::new(0, 5, MouseEventKind::Down(MouseButton::Left));
    recognizer.handle_mouse_event(&down_event);

    // Wait to ensure slow movement (higher duration for reliability)
    std::thread::sleep(Duration::from_millis(50));

    // Release (should be tap instead of swipe)
    let up_event = MouseEvent::new(10, 5, MouseEventKind::Up(MouseButton::Left));
    let result = recognizer.handle_mouse_event(&up_event);

    // Should be a tap, not a swipe
    assert!(matches!(result, Some(Gesture::Tap(_))));
}

// =============================================================================

// =============================================================================
// Swipes on a terminal that reports motion (#870)
// =============================================================================

fn press(x: u16) -> MouseEvent {
    MouseEvent::new(x, 5, MouseEventKind::Down(MouseButton::Left))
}

fn drag_to(x: u16) -> MouseEvent {
    MouseEvent::new(x, 5, MouseEventKind::Drag(MouseButton::Left))
}

fn release(x: u16) -> MouseEvent {
    MouseEvent::new(x, 5, MouseEventKind::Up(MouseButton::Left))
}

/// A recognizer that counts what its handlers get. Default thresholds: a drag
/// starts at 2 cells and a swipe needs 3, within 300ms.
fn counting() -> (GestureRecognizer, Arc<AtomicUsize>, Arc<AtomicUsize>) {
    let mut recognizer = GestureRecognizer::new();
    let swipes = Arc::new(AtomicUsize::new(0));
    let ended = Arc::new(AtomicUsize::new(0));
    let on_swipe = Arc::clone(&swipes);
    recognizer.on_swipe(move |_| {
        on_swipe.fetch_add(1, Ordering::SeqCst);
    });
    let on_drag = Arc::clone(&ended);
    recognizer.on_drag(move |drag| {
        if drag.state == GestureState::Ended {
            on_drag.fetch_add(1, Ordering::SeqCst);
        }
    });
    (recognizer, swipes, ended)
}

/// Press at 0, report motion up to `to`, wait `hold`, release at `to`.
fn stroke(
    recognizer: &mut GestureRecognizer,
    time: &MockTime,
    to: u16,
    hold: Duration,
) -> Option<Gesture> {
    recognizer.handle_mouse_event(&press(0));
    for x in 1..=to {
        recognizer.handle_mouse_event(&drag_to(x));
    }
    time.advance(hold);
    recognizer.handle_mouse_event(&release(to))
}

#[test]
fn a_fast_stroke_with_motion_events_is_a_swipe_and_ends_the_drag() {
    let time = MockTime::new();
    let _clock = time.install();
    let (mut recognizer, swipes, ended) = counting();

    let gesture = stroke(&mut recognizer, &time, 5, Duration::from_millis(50));

    let Some(Gesture::Swipe(swipe)) = gesture else {
        panic!("not a swipe: {gesture:?}");
    };
    assert_eq!(swipe.direction, SwipeDirection::Right);
    assert_eq!((swipe.start_x, swipe.end_x), (0, 5));
    assert_eq!(swipes.load(Ordering::SeqCst), 1);
    assert_eq!(ended.load(Ordering::SeqCst), 1, "the drag was started");
}

#[test]
fn a_stroke_at_the_swipe_threshold_is_a_swipe_and_one_short_is_a_drag() {
    let time = MockTime::new();
    let _clock = time.install();
    let (mut recognizer, swipes, ended) = counting();

    let at = stroke(&mut recognizer, &time, 3, Duration::from_millis(50));
    assert!(matches!(at, Some(Gesture::Swipe(_))), "{at:?}");

    let short = stroke(&mut recognizer, &time, 2, Duration::from_millis(50));
    assert!(matches!(short, Some(Gesture::Drag(_))), "{short:?}");

    assert_eq!(swipes.load(Ordering::SeqCst), 1);
    assert_eq!(ended.load(Ordering::SeqCst), 2);
}

#[test]
fn a_stroke_at_the_time_limit_is_a_swipe_and_past_it_is_a_drag() {
    let time = MockTime::new();
    let _clock = time.install();
    let (mut recognizer, swipes, _) = counting();

    let at = stroke(&mut recognizer, &time, 5, Duration::from_millis(300));
    assert!(matches!(at, Some(Gesture::Swipe(_))), "{at:?}");

    let late = stroke(&mut recognizer, &time, 5, Duration::from_millis(301));
    assert!(matches!(late, Some(Gesture::Drag(_))), "{late:?}");

    assert_eq!(swipes.load(Ordering::SeqCst), 1);
}

#[test]
fn a_stroke_below_the_minimum_velocity_is_a_drag() {
    let time = MockTime::new();
    let _clock = time.install();
    let (mut recognizer, swipes, ended) = counting();
    recognizer.set_config(GestureConfig {
        swipe_min_velocity: 1000.0,
        ..GestureConfig::default()
    });

    let gesture = stroke(&mut recognizer, &time, 5, Duration::from_millis(50));

    assert!(matches!(gesture, Some(Gesture::Drag(_))), "{gesture:?}");
    assert_eq!(swipes.load(Ordering::SeqCst), 0);
    assert_eq!(ended.load(Ordering::SeqCst), 1);
}

#[test]
fn a_stroke_that_comes_back_to_where_it_started_is_a_drag() {
    let time = MockTime::new();
    let _clock = time.install();
    let (mut recognizer, swipes, _) = counting();

    recognizer.handle_mouse_event(&press(0));
    recognizer.handle_mouse_event(&drag_to(5));
    recognizer.handle_mouse_event(&drag_to(0));
    time.advance(Duration::from_millis(50));
    let gesture = recognizer.handle_mouse_event(&release(0));

    assert!(matches!(gesture, Some(Gesture::Drag(_))), "{gesture:?}");
    assert_eq!(swipes.load(Ordering::SeqCst), 0);
}

#[test]
fn a_stroke_in_motion_ends_where_it_was_released_not_where_it_last_moved() {
    let time = MockTime::new();
    let _clock = time.install();
    let (mut recognizer, swipes, _) = counting();

    recognizer.handle_mouse_event(&press(0));
    recognizer.handle_mouse_event(&drag_to(2));
    time.advance(Duration::from_millis(50));
    let gesture = recognizer.handle_mouse_event(&release(9));

    let Some(Gesture::Swipe(swipe)) = gesture else {
        panic!("not a swipe: {gesture:?}");
    };
    assert_eq!(swipe.end_x, 9);
    assert_eq!(swipes.load(Ordering::SeqCst), 1);
}

// =============================================================================
// Exact values: distances, thresholds, directions, scales
// =============================================================================

fn at(x: u16, y: u16, kind: MouseEventKind) -> MouseEvent {
    MouseEvent::new(x, y, kind)
}

/// Press and release `button` at one spot.
fn tap_at(
    recognizer: &mut GestureRecognizer,
    x: u16,
    y: u16,
    button: MouseButton,
) -> Option<Gesture> {
    recognizer.handle_mouse_event(&at(x, y, MouseEventKind::Down(button)));
    recognizer.handle_mouse_event(&at(x, y, MouseEventKind::Up(button)))
}

fn ctrl_scroll(kind: MouseEventKind) -> MouseEvent {
    MouseEvent {
        x: 10,
        y: 10,
        kind,
        ctrl: true,
        alt: false,
        shift: false,
    }
}

/// Press at `from`, release at `to` after `hold`, with no motion between.
fn flick(from: (u16, u16), to: (u16, u16), hold: Duration) -> Option<Gesture> {
    flick_with(&mut GestureRecognizer::new(), from, to, hold)
}

fn flick_with(
    recognizer: &mut GestureRecognizer,
    from: (u16, u16),
    to: (u16, u16),
    hold: Duration,
) -> Option<Gesture> {
    let time = MockTime::new();
    let _clock = time.install();
    let left = MouseButton::Left;
    recognizer.handle_mouse_event(&at(from.0, from.1, MouseEventKind::Down(left)));
    time.advance(hold);
    recognizer.handle_mouse_event(&at(to.0, to.1, MouseEventKind::Up(left)))
}

fn swipe(from: (u16, u16), to: (u16, u16)) -> SwipeGesture {
    match flick(from, to, Duration::from_millis(50)) {
        Some(Gesture::Swipe(swipe)) => swipe,
        other => panic!("not a swipe: {other:?}"),
    }
}

#[test]
fn a_swipe_measures_the_straight_line_and_its_speed() {
    // 3 across and 4 down is 5 cells; in 250ms that is 20 cells a second.
    let Some(Gesture::Swipe(swipe)) = flick((1, 1), (4, 5), Duration::from_millis(250)) else {
        panic!("not a swipe");
    };
    assert_eq!(swipe.distance, 5.0);
    assert_eq!(swipe.velocity, 20.0);
}

#[test]
fn a_swipe_at_exactly_the_minimum_speed_counts() {
    let mut recognizer = GestureRecognizer::with_config(GestureConfig {
        swipe_min_velocity: 20.0,
        ..GestureConfig::default()
    });
    let gesture = flick_with(&mut recognizer, (1, 1), (4, 5), Duration::from_millis(250));
    assert!(matches!(gesture, Some(Gesture::Swipe(_))), "{gesture:?}");
}

#[test]
fn a_swipe_goes_the_way_it_moved_most() {
    assert_eq!(swipe((10, 5), (4, 5)).direction, SwipeDirection::Left);
    assert_eq!(swipe((4, 5), (10, 5)).direction, SwipeDirection::Right);
    assert_eq!(swipe((5, 10), (5, 4)).direction, SwipeDirection::Up);
    assert_eq!(swipe((5, 4), (5, 10)).direction, SwipeDirection::Down);
    // 5 across and 7 down is down
    assert_eq!(swipe((3, 2), (8, 9)).direction, SwipeDirection::Down);
}

#[test]
fn a_diagonal_swipe_is_vertical() {
    assert_eq!(swipe((1, 1), (5, 5)).direction, SwipeDirection::Down);
    assert_eq!(swipe((5, 5), (1, 1)).direction, SwipeDirection::Up);
}

/// The first gesture a press at `from` then one motion event to `to` gives,
/// with a drag threshold of `threshold` cells.
fn first_drag(threshold: u16, from: (u16, u16), to: (u16, u16)) -> Option<Gesture> {
    let mut recognizer = GestureRecognizer::new();
    recognizer.set_drag_threshold(threshold);
    let left = MouseButton::Left;
    recognizer.handle_mouse_event(&at(from.0, from.1, MouseEventKind::Down(left)));
    recognizer.handle_mouse_event(&at(to.0, to.1, MouseEventKind::Drag(left)))
}

#[test]
fn a_drag_starts_at_its_threshold_measured_from_the_press() {
    assert!(first_drag(3, (10, 10), (13, 10)).is_some(), "3 across");
    assert!(first_drag(3, (10, 10), (10, 13)).is_some(), "3 down");
    assert!(first_drag(5, (10, 10), (11, 10)).is_none(), "1 across");
    assert!(first_drag(5, (1, 1), (1, 5)).is_none(), "4 down");
}

#[test]
fn a_drag_adds_up_the_distance_of_each_step() {
    let mut recognizer = GestureRecognizer::new();
    recognizer.set_drag_threshold(5);
    let left = MouseButton::Left;
    recognizer.handle_mouse_event(&at(1, 1, MouseEventKind::Down(left)));

    let Some(Gesture::Drag(first)) =
        recognizer.handle_mouse_event(&at(4, 5, MouseEventKind::Drag(left)))
    else {
        panic!("5 cells start the drag");
    };
    assert_eq!(first.total_distance, 5.0);

    let Some(Gesture::Drag(second)) =
        recognizer.handle_mouse_event(&at(4, 8, MouseEventKind::Drag(left)))
    else {
        panic!("the drag goes on");
    };
    assert_eq!(second.total_distance, 8.0);
    assert_eq!((second.prev_x, second.prev_y), (4, 5));
}

#[test]
fn a_drag_step_starts_from_the_last_reported_position() {
    let mut recognizer = GestureRecognizer::new();
    recognizer.set_drag_threshold(1);
    let left = MouseButton::Left;
    recognizer.handle_mouse_event(&at(0, 5, MouseEventKind::Down(left)));
    recognizer.handle_mouse_event(&at(2, 5, MouseEventKind::Move));

    let Some(Gesture::Drag(drag)) =
        recognizer.handle_mouse_event(&at(5, 5, MouseEventKind::Drag(left)))
    else {
        panic!("not a drag");
    };
    assert_eq!(drag.prev_x, 2);
    assert_eq!(drag.total_distance, 3.0);
}

#[test]
fn ctrl_scroll_scales_by_the_configured_step_and_keeps_the_product() {
    let mut recognizer = GestureRecognizer::new();

    let Some(Gesture::Pinch(out)) =
        recognizer.handle_mouse_event(&ctrl_scroll(MouseEventKind::ScrollUp))
    else {
        panic!("not a pinch");
    };
    assert!((out.scale - 1.1).abs() < 1e-9, "{}", out.scale);
    assert!((out.cumulative_scale - 1.1).abs() < 1e-9);

    let Some(Gesture::Pinch(back)) =
        recognizer.handle_mouse_event(&ctrl_scroll(MouseEventKind::ScrollDown))
    else {
        panic!("not a pinch");
    };
    assert!((back.scale - 0.9).abs() < 1e-9, "{}", back.scale);
    assert!((back.cumulative_scale - 0.99).abs() < 1e-9);
}

#[test]
fn a_long_press_fires_at_its_duration_and_not_before() {
    let time = MockTime::new();
    let _clock = time.install();
    let mut recognizer = GestureRecognizer::new();
    recognizer.set_long_press_duration(Duration::from_millis(500));

    recognizer.handle_mouse_event(&press(0));
    time.advance(Duration::from_millis(499));
    assert!(recognizer.check_long_press().is_none());
    time.advance(Duration::from_millis(1));
    assert!(matches!(
        recognizer.check_long_press(),
        Some(Gesture::LongPress(_))
    ));
    assert!(recognizer.check_long_press().is_none(), "it fires once");
}

#[test]
fn a_press_that_is_dragging_is_no_long_press() {
    let time = MockTime::new();
    let _clock = time.install();
    let mut recognizer = GestureRecognizer::new();

    recognizer.handle_mouse_event(&press(0));
    assert!(recognizer.handle_mouse_event(&drag_to(5)).is_some());
    time.advance(Duration::from_secs(1));
    assert!(recognizer.check_long_press().is_none());
}

#[test]
fn a_second_tap_with_another_button_is_a_new_tap() {
    let time = MockTime::new();
    let _clock = time.install();
    let mut recognizer = GestureRecognizer::new();

    tap_at(&mut recognizer, 10, 10, MouseButton::Left);
    let second = tap_at(&mut recognizer, 10, 10, MouseButton::Right);
    assert!(
        matches!(second, Some(Gesture::Tap(TapGesture { count: 1, .. }))),
        "{second:?}"
    );
}

#[test]
fn a_second_tap_too_far_on_either_axis_is_a_new_tap() {
    let time = MockTime::new();
    let _clock = time.install();
    for (x, y) in [(20, 10), (10, 20)] {
        let mut recognizer = GestureRecognizer::new();
        tap_at(&mut recognizer, 10, 10, MouseButton::Left);
        let second = tap_at(&mut recognizer, x, y, MouseButton::Left);
        assert!(
            matches!(second, Some(Gesture::Tap(TapGesture { count: 1, .. }))),
            "({x}, {y}): {second:?}"
        );
    }
}

#[test]
fn disabling_the_recognizer_cancels_a_drag_and_enabling_it_does_not() {
    let (mut recognizer, cancelled) = {
        let mut recognizer = GestureRecognizer::new();
        let cancelled = Arc::new(AtomicUsize::new(0));
        let on_drag = Arc::clone(&cancelled);
        recognizer.on_drag(move |drag| {
            if drag.state == GestureState::Cancelled {
                on_drag.fetch_add(1, Ordering::SeqCst);
            }
        });
        (recognizer, cancelled)
    };

    recognizer.handle_mouse_event(&press(0));
    recognizer.handle_mouse_event(&drag_to(5));
    recognizer.set_enabled(true);
    assert_eq!(cancelled.load(Ordering::SeqCst), 0);

    recognizer.set_enabled(false);
    assert_eq!(cancelled.load(Ordering::SeqCst), 1);
}

#[test]
fn releasing_after_a_long_press_gives_nothing_more() {
    let time = MockTime::new();
    let _clock = time.install();
    let mut recognizer = GestureRecognizer::new();

    recognizer.handle_mouse_event(&press(0));
    time.advance(Duration::from_secs(1));
    assert!(recognizer.check_long_press().is_some());
    assert!(recognizer.handle_mouse_event(&release(0)).is_none());
}

#[test]
fn a_second_tap_after_the_interval_is_a_new_tap() {
    let time = MockTime::new();
    let _clock = time.install();
    let mut recognizer = GestureRecognizer::new();

    tap_at(&mut recognizer, 10, 10, MouseButton::Left);
    time.advance(Duration::from_millis(301));
    let second = tap_at(&mut recognizer, 10, 10, MouseButton::Left);
    assert!(
        matches!(second, Some(Gesture::Tap(TapGesture { count: 1, .. }))),
        "{second:?}"
    );
}

#[test]
fn cancelling_a_press_that_is_not_dragging_reports_no_drag() {
    let (mut recognizer, _, ended) = counting();
    let drags = Arc::new(AtomicUsize::new(0));
    let on_drag = Arc::clone(&drags);
    recognizer.on_drag(move |_| {
        on_drag.fetch_add(1, Ordering::SeqCst);
    });

    recognizer.handle_mouse_event(&press(0));
    recognizer.cancel_gesture();
    assert_eq!(drags.load(Ordering::SeqCst), 0);
    assert_eq!(ended.load(Ordering::SeqCst), 0);
    assert!(
        recognizer.handle_mouse_event(&release(0)).is_none(),
        "the press is gone"
    );
}
