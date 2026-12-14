//! Custom event tests

use revue::event::{
    AppEvent, CustomEvent, CustomEventBus, DispatchPhase, EventDispatcher, EventMeta,
    EventPriority, EventResponse, HandlerOptions, NavigateEvent,
};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, RwLock};

struct TestEvent {
    value: i32,
}

impl CustomEvent for TestEvent {
    fn event_type() -> &'static str {
        "test"
    }
}

#[test]
fn test_event_id_unique() {
    use revue::event::EventId;
    let id1 = EventId::new();
    let id2 = EventId::new();
    assert_ne!(id1, id2);
}

#[test]
fn test_event_meta() {
    let meta = EventMeta::new("test")
        .with_source("component")
        .with_priority(EventPriority::High);

    assert_eq!(meta.event_type, "test");
    assert_eq!(meta.source, Some("component".to_string()));
    assert_eq!(meta.priority, EventPriority::High);
    assert!(!meta.is_cancelled());
}

#[test]
fn test_event_meta_cancel() {
    let mut meta = EventMeta::new("test");
    assert!(!meta.is_cancelled());

    meta.cancel();
    assert!(meta.is_cancelled());
}

#[test]
fn test_event_meta_stop_propagation() {
    let mut meta = EventMeta::new("test");
    assert!(!meta.is_propagation_stopped());

    meta.stop_propagation();
    assert!(meta.is_propagation_stopped());
}

#[test]
fn test_dispatcher_on() {
    let mut dispatcher = EventDispatcher::new();
    let call_count = Arc::new(AtomicUsize::new(0));
    let count_clone = Arc::clone(&call_count);

    dispatcher.on::<TestEvent>(move |event, _meta| {
        count_clone.fetch_add(1, Ordering::SeqCst);
        assert_eq!(event.value, 42);
        EventResponse::Handled
    });

    dispatcher.dispatch(TestEvent { value: 42 });
    assert_eq!(call_count.load(Ordering::SeqCst), 1);
}

#[test]
fn test_dispatcher_multiple_handlers() {
    let mut dispatcher = EventDispatcher::new();
    let call_count = Arc::new(AtomicUsize::new(0));

    let count1 = Arc::clone(&call_count);
    dispatcher.on::<TestEvent>(move |_, _| {
        count1.fetch_add(1, Ordering::SeqCst);
        EventResponse::Handled
    });

    let count2 = Arc::clone(&call_count);
    dispatcher.on::<TestEvent>(move |_, _| {
        count2.fetch_add(1, Ordering::SeqCst);
        EventResponse::Handled
    });

    dispatcher.dispatch(TestEvent { value: 1 });
    assert_eq!(call_count.load(Ordering::SeqCst), 2);
}

#[test]
fn test_dispatcher_off() {
    let mut dispatcher = EventDispatcher::new();
    let call_count = Arc::new(AtomicUsize::new(0));
    let count_clone = Arc::clone(&call_count);

    let id = dispatcher.on::<TestEvent>(move |_, _| {
        count_clone.fetch_add(1, Ordering::SeqCst);
        EventResponse::Handled
    });

    dispatcher.dispatch(TestEvent { value: 1 });
    assert_eq!(call_count.load(Ordering::SeqCst), 1);

    dispatcher.off(id);
    dispatcher.dispatch(TestEvent { value: 1 });
    assert_eq!(call_count.load(Ordering::SeqCst), 1); // Still 1
}

#[test]
fn test_dispatcher_once() {
    let mut dispatcher = EventDispatcher::new();
    let call_count = Arc::new(AtomicUsize::new(0));
    let count_clone = Arc::clone(&call_count);

    dispatcher.once::<TestEvent>(move |_, _| {
        count_clone.fetch_add(1, Ordering::SeqCst);
        EventResponse::Handled
    });

    dispatcher.dispatch(TestEvent { value: 1 });
    dispatcher.dispatch(TestEvent { value: 2 });

    assert_eq!(call_count.load(Ordering::SeqCst), 1); // Only called once
}

#[test]
fn test_dispatcher_stop_propagation() {
    let mut dispatcher = EventDispatcher::new();
    let call_count = Arc::new(AtomicUsize::new(0));

    let count1 = Arc::clone(&call_count);
    dispatcher.on_with_options::<TestEvent>(
        move |_, _| {
            count1.fetch_add(1, Ordering::SeqCst);
            EventResponse::StopPropagation
        },
        HandlerOptions::new().priority(EventPriority::High),
    );

    let count2 = Arc::clone(&call_count);
    dispatcher.on::<TestEvent>(move |_, _| {
        count2.fetch_add(1, Ordering::SeqCst);
        EventResponse::Handled
    });

    let result = dispatcher.dispatch(TestEvent { value: 1 });
    assert_eq!(call_count.load(Ordering::SeqCst), 1); // Second handler not called
    assert!(result.propagation_stopped);
}

#[test]
fn test_dispatcher_cancel() {
    let mut dispatcher = EventDispatcher::new();

    dispatcher.on::<TestEvent>(move |_, _| EventResponse::Cancel);

    let result = dispatcher.dispatch(TestEvent { value: 1 });
    assert!(result.cancelled);
}

#[test]
fn test_dispatcher_has_handlers() {
    let mut dispatcher = EventDispatcher::new();
    assert!(!dispatcher.has_handlers::<TestEvent>());

    dispatcher.on::<TestEvent>(|_, _| EventResponse::Handled);
    assert!(dispatcher.has_handlers::<TestEvent>());
}

#[test]
fn test_dispatcher_handler_count() {
    let mut dispatcher = EventDispatcher::new();
    assert_eq!(dispatcher.handler_count::<TestEvent>(), 0);

    dispatcher.on::<TestEvent>(|_, _| EventResponse::Handled);
    dispatcher.on::<TestEvent>(|_, _| EventResponse::Handled);
    assert_eq!(dispatcher.handler_count::<TestEvent>(), 2);
}

#[test]
fn test_event_bus() {
    let mut bus = CustomEventBus::new();
    let received = Arc::new(AtomicUsize::new(0));
    let received_clone = Arc::clone(&received);

    bus.on::<TestEvent>(move |event, _| {
        received_clone.store(event.value as usize, Ordering::SeqCst);
        EventResponse::Handled
    });

    bus.emit(TestEvent { value: 99 });
    assert_eq!(received.load(Ordering::SeqCst), 99);
}

#[test]
fn test_event_bus_history() {
    let mut bus = CustomEventBus::new();
    bus.on::<TestEvent>(|_, _| EventResponse::Handled);

    bus.emit(TestEvent { value: 1 });
    bus.emit(TestEvent { value: 2 });

    let history = bus.history();
    assert_eq!(history.len(), 2);
}

// The stamps read `utils::clock`, so a `MockTime` fixes them (#1576)

#[test]
fn event_meta_stamps_follow_the_mock_clock() {
    use revue::testing::MockTime;
    use std::time::{Duration, UNIX_EPOCH};

    let time = MockTime::new();
    let _clock = time.install();
    let noon = UNIX_EPOCH + Duration::from_secs(1_700_000_000);
    time.set_wall_clock(noon, 0);

    let meta = EventMeta::new("test");
    assert_eq!(meta.timestamp, noon);
    assert_eq!(meta.instant, revue::utils::clock::now());
    assert_eq!(meta.elapsed(), Duration::ZERO);

    time.advance_ms(1_500);
    assert_eq!(meta.elapsed(), Duration::from_millis(1_500));
    assert_eq!(meta.timestamp, noon, "a stamp does not move after creation");

    let later = EventMeta::new("test");
    assert_eq!(later.timestamp, noon + Duration::from_millis(1_500));
    assert_eq!(later.elapsed(), Duration::ZERO);
}

#[test]
fn event_bus_history_stamps_follow_the_mock_clock() {
    use revue::testing::MockTime;
    use std::time::{Duration, UNIX_EPOCH};

    let time = MockTime::new();
    let _clock = time.install();
    let start = UNIX_EPOCH + Duration::from_secs(1_700_000_000);
    time.set_wall_clock(start, 9 * 3600);

    let bus = CustomEventBus::new();
    bus.emit(TestEvent { value: 1 });
    time.advance_secs(60);
    bus.emit(TestEvent { value: 2 });

    let stamps: Vec<_> = bus.history().iter().map(|r| r.timestamp).collect();
    assert_eq!(stamps, [start, start + Duration::from_secs(60)]);
}

#[test]
fn test_app_event() {
    let event = AppEvent::new("startup")
        .with_data("version", "1.0")
        .with_data("mode", "debug");

    assert_eq!(event.name, "startup");
    assert_eq!(event.data.get("version"), Some(&"1.0".to_string()));
}

#[test]
fn test_navigate_event() {
    let event = NavigateEvent::new("/users")
        .with_param("id", "123")
        .replace(true);

    assert_eq!(event.path, "/users");
    assert_eq!(event.params.get("id"), Some(&"123".to_string()));
    assert!(event.replace);
}

#[test]
fn test_event_response() {
    assert!(EventResponse::Handled.is_handled());
    assert!(!EventResponse::Ignored.is_handled());

    assert!(EventResponse::StopPropagation.should_stop());
    assert!(!EventResponse::Handled.should_stop());

    assert!(EventResponse::Cancel.should_cancel());
    assert!(!EventResponse::Cancel.should_stop());
    assert!(EventResponse::StopAndCancel.should_stop());
    assert!(EventResponse::StopAndCancel.should_cancel());
    for r in [
        EventResponse::Handled,
        EventResponse::Ignored,
        EventResponse::StopPropagation,
    ] {
        assert!(!r.should_cancel(), "{r:?}");
    }
}

#[test]
fn test_dispatch_result() {
    use revue::event::{DispatchResult, EventId};

    let result = DispatchResult {
        event_id: EventId::new(),
        cancelled: false,
        propagation_stopped: false,
        handler_count: 2,
        error: None,
    };

    assert!(result.is_ok());
    assert!(result.was_handled());
}

#[test]
fn test_priority_ordering() {
    let mut dispatcher = EventDispatcher::new();
    let order = Arc::new(RwLock::new(Vec::new()));

    let order1 = Arc::clone(&order);
    dispatcher.on_with_options::<TestEvent>(
        move |_, _| {
            order1.write().unwrap().push(1);
            EventResponse::Handled
        },
        HandlerOptions::new().priority(EventPriority::Low),
    );

    let order2 = Arc::clone(&order);
    dispatcher.on_with_options::<TestEvent>(
        move |_, _| {
            order2.write().unwrap().push(2);
            EventResponse::Handled
        },
        HandlerOptions::new().priority(EventPriority::High),
    );

    let order3 = Arc::clone(&order);
    dispatcher.on_with_options::<TestEvent>(
        move |_, _| {
            order3.write().unwrap().push(3);
            EventResponse::Handled
        },
        HandlerOptions::new().priority(EventPriority::Normal),
    );

    dispatcher.dispatch(TestEvent { value: 1 });

    let result = order.read().unwrap().clone();
    // High (2), Normal (3), Low (1)
    assert_eq!(result, vec![2, 3, 1]);
}

// =============================================================================

#[test]
fn a_handler_can_register_and_remove_handlers_while_dispatched() {
    // It used to take the handler table's write lock while the dispatch
    // held its read lock on the same thread: a deadlock. Run it on a thread
    // so a regression fails instead of hanging the suite.
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let dispatcher = EventDispatcher::new();
        let inner = Arc::new(std::sync::Mutex::new(dispatcher.clone()));
        let mut outer = dispatcher.clone();
        let i = inner.clone();
        let first = outer.on::<TestEvent>(move |_, _| {
            let mut d = i.lock().unwrap();
            d.on::<TestEvent>(|_, _| EventResponse::Handled);
            EventResponse::Handled
        });
        dispatcher.dispatch(TestEvent { value: 1 });
        let after_on = dispatcher.handler_count::<TestEvent>();

        let i = inner.clone();
        outer.on::<TestEvent>(move |_, _| {
            i.lock().unwrap().off(first);
            EventResponse::Handled
        });
        dispatcher.dispatch(TestEvent { value: 2 });
        let _ = tx.send((after_on, dispatcher.handler_count::<TestEvent>()));
    });
    let (after_on, after_off) = rx
        .recv_timeout(std::time::Duration::from_secs(5))
        .expect("dispatch deadlocked");
    assert_eq!(after_on, 2);
    // The second dispatch ran `first` once more (adding a handler) and then
    // the remover took `first` out: 2 + 1 (remover) + 1 (added) - 1 (first).
    assert_eq!(after_off, 3);
}

struct OtherEvent;

impl CustomEvent for OtherEvent {
    fn event_type() -> &'static str {
        "other"
    }
}

/// A handler that records `name` and the phase it ran in, then answers `response`
fn recorder(
    log: &Arc<RwLock<Vec<(&'static str, DispatchPhase)>>>,
    name: &'static str,
    response: EventResponse,
) -> impl Fn(&TestEvent, &mut EventMeta) -> EventResponse + Send + Sync + 'static {
    let log = Arc::clone(log);
    move |_, meta| {
        log.write().unwrap().push((name, meta.phase));
        response
    }
}

#[test]
fn capture_handlers_run_first_in_the_capture_phase() {
    let log = Arc::new(RwLock::new(Vec::new()));
    let mut d = EventDispatcher::new();
    d.on::<TestEvent>(recorder(&log, "target", EventResponse::Handled));
    d.on_with_options::<TestEvent>(
        recorder(&log, "capture", EventResponse::Handled),
        HandlerOptions::new().capture(true),
    );

    let result = d.dispatch(TestEvent { value: 0 });
    assert_eq!(
        *log.read().unwrap(),
        [
            ("capture", DispatchPhase::Capture),
            ("target", DispatchPhase::Target)
        ]
    );
    assert_eq!(result.handler_count, 2);
    assert!(!result.cancelled);
    assert!(!result.propagation_stopped);
}

#[test]
fn a_capture_handler_that_stops_keeps_every_later_handler_out() {
    let log = Arc::new(RwLock::new(Vec::new()));
    let mut d = EventDispatcher::new();
    let capture = HandlerOptions::new().capture(true);
    d.on_with_options::<TestEvent>(
        recorder(&log, "stops", EventResponse::StopPropagation),
        capture.clone(),
    );
    d.on_with_options::<TestEvent>(recorder(&log, "capture", EventResponse::Handled), capture);
    d.on::<TestEvent>(recorder(&log, "target", EventResponse::Handled));

    let result = d.dispatch(TestEvent { value: 0 });
    assert_eq!(*log.read().unwrap(), [("stops", DispatchPhase::Capture)]);
    assert_eq!(result.handler_count, 1);
    assert!(result.propagation_stopped);
}

#[test]
fn a_capture_handler_can_cancel_and_let_the_rest_run() {
    let log = Arc::new(RwLock::new(Vec::new()));
    let mut d = EventDispatcher::new();
    d.on_with_options::<TestEvent>(
        recorder(&log, "cancels", EventResponse::Cancel),
        HandlerOptions::new().capture(true),
    );
    d.on::<TestEvent>(recorder(&log, "target", EventResponse::Handled));

    let result = d.dispatch(TestEvent { value: 0 });
    assert_eq!(log.read().unwrap().len(), 2);
    assert!(result.cancelled);
    assert!(!result.propagation_stopped);
}

#[test]
fn an_immediate_stop_in_a_capture_handler_ends_the_capture_phase() {
    let log = Arc::new(RwLock::new(Vec::new()));
    let mut d = EventDispatcher::new();
    let capture = HandlerOptions::new().capture(true);
    let first = recorder(&log, "first", EventResponse::Handled);
    d.on_with_options::<TestEvent>(
        move |e, meta| {
            meta.stop_immediate_propagation();
            first(e, meta)
        },
        capture.clone(),
    );
    d.on_with_options::<TestEvent>(recorder(&log, "second", EventResponse::Handled), capture);

    d.dispatch(TestEvent { value: 0 });
    assert_eq!(*log.read().unwrap(), [("first", DispatchPhase::Capture)]);
}

#[test]
fn a_once_capture_handler_runs_once_and_leaves_the_others() {
    let log = Arc::new(RwLock::new(Vec::new()));
    let mut d = EventDispatcher::new();
    d.on_with_options::<TestEvent>(
        recorder(&log, "once", EventResponse::Handled),
        HandlerOptions::new().capture(true).once(true),
    );
    d.on::<TestEvent>(recorder(&log, "always", EventResponse::Handled));

    d.dispatch(TestEvent { value: 0 });
    d.dispatch(TestEvent { value: 0 });
    let names: Vec<_> = log.read().unwrap().iter().map(|(n, _)| *n).collect();
    assert_eq!(names, ["once", "always", "always"]);
    assert_eq!(d.handler_count::<TestEvent>(), 1);
}

#[test]
fn off_all_removes_one_event_types_handlers_only() {
    let mut d = EventDispatcher::new();
    d.on::<TestEvent>(|_, _| EventResponse::Handled);
    d.on::<TestEvent>(|_, _| EventResponse::Handled);
    d.on::<OtherEvent>(|_, _| EventResponse::Handled);

    d.off_all::<TestEvent>();
    assert!(!d.has_handlers::<TestEvent>());
    assert_eq!(d.dispatch(TestEvent { value: 0 }).handler_count, 0);
    assert_eq!(d.handler_count::<OtherEvent>(), 1);
}

#[test]
fn a_bus_handler_registered_with_options_can_be_removed() {
    let calls = Arc::new(AtomicUsize::new(0));
    let seen = Arc::clone(&calls);
    let mut bus = CustomEventBus::new();
    let id = bus.on_with_options::<TestEvent>(
        move |_, _| {
            seen.fetch_add(1, Ordering::SeqCst);
            EventResponse::Handled
        },
        HandlerOptions::new(),
    );

    bus.emit(TestEvent { value: 0 });
    assert_eq!(calls.load(Ordering::SeqCst), 1);
    bus.off(id);
    bus.emit(TestEvent { value: 0 });
    assert_eq!(calls.load(Ordering::SeqCst), 1, "removed");
}

mod order {
    use super::*;
    use proptest::prelude::*;

    const PRIORITIES: [EventPriority; 4] = [
        EventPriority::Low,
        EventPriority::Normal,
        EventPriority::High,
        EventPriority::Critical,
    ];

    proptest! {
        /// Whatever mix of priorities and phases is registered, in whatever
        /// order: capture handlers run before the others, each group from the
        /// highest priority down, and equal priorities in registration order.
        #[test]
        fn handlers_run_by_phase_then_priority_then_registration(
            handlers in prop::collection::vec((0usize..4, any::<bool>()), 0..12)
        ) {
            let log = Arc::new(RwLock::new(Vec::new()));
            let mut d = EventDispatcher::new();
            for (i, &(p, capture)) in handlers.iter().enumerate() {
                let log = Arc::clone(&log);
                d.on_with_options::<TestEvent>(
                    move |_, _| {
                        log.write().unwrap().push(i);
                        EventResponse::Handled
                    },
                    HandlerOptions::new().priority(PRIORITIES[p]).capture(capture),
                );
            }

            let result = d.dispatch(TestEvent { value: 0 });

            let mut expected: Vec<usize> = (0..handlers.len()).collect();
            // A stable sort keeps registration order among equals
            expected.sort_by_key(|&i| (!handlers[i].1, std::cmp::Reverse(handlers[i].0)));
            prop_assert_eq!(&*log.read().unwrap(), &expected);
            prop_assert_eq!(result.handler_count, handlers.len());
        }
    }
}

// A `once` handler is out of the table before it runs (#1964)

#[test]
fn a_once_handler_that_redispatches_its_event_runs_once() {
    // It used to see itself in the nested dispatch and recurse until the
    // stack overflowed. Run it on a thread so a regression fails, not aborts.
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::Builder::new()
        .stack_size(8 << 20)
        .spawn(move || {
            let calls = Arc::new(AtomicUsize::new(0));
            let mut d = EventDispatcher::new();
            let inner = d.clone();
            let c = Arc::clone(&calls);
            d.once::<TestEvent>(move |e, _| {
                // Stop a regression after a few levels instead of overflowing
                if c.fetch_add(1, Ordering::SeqCst) < 3 {
                    inner.dispatch(TestEvent { value: e.value + 1 });
                }
                EventResponse::Handled
            });
            let result = d.dispatch(TestEvent { value: 0 });
            let _ = tx.send((
                calls.load(Ordering::SeqCst),
                result.handler_count,
                d.handler_count::<TestEvent>(),
            ));
        })
        .unwrap();
    let (calls, ran, left) = rx
        .recv_timeout(std::time::Duration::from_secs(5))
        .expect("dispatch hung");
    assert_eq!(calls, 1);
    assert_eq!(ran, 1);
    assert_eq!(left, 0);
}

#[test]
fn a_handler_removed_by_an_earlier_one_does_not_run() {
    let log = Arc::new(RwLock::new(Vec::new()));
    let mut d = EventDispatcher::new();
    let remover = std::sync::Mutex::new(d.clone());
    let later = Arc::new(std::sync::Mutex::new(None));
    let l = Arc::clone(&later);
    let log1 = Arc::clone(&log);
    d.on_with_options::<TestEvent>(
        move |_, _| {
            log1.write().unwrap().push("first");
            if let Some(id) = l.lock().unwrap().take() {
                remover.lock().unwrap().off(id);
            }
            EventResponse::Handled
        },
        HandlerOptions::new().priority(EventPriority::High),
    );
    let log2 = Arc::clone(&log);
    let id = d.on::<TestEvent>(move |_, _| {
        log2.write().unwrap().push("removed");
        EventResponse::Handled
    });
    *later.lock().unwrap() = Some(id);

    let result = d.dispatch(TestEvent { value: 0 });
    assert_eq!(*log.read().unwrap(), ["first"]);
    assert_eq!(result.handler_count, 1);
    assert_eq!(d.handler_count::<TestEvent>(), 1);
}

#[test]
fn threads_dispatching_together_run_a_once_handler_once() {
    for _ in 0..50 {
        let calls = Arc::new(AtomicUsize::new(0));
        let mut d = EventDispatcher::new();
        let c = Arc::clone(&calls);
        d.once::<TestEvent>(move |_, _| {
            c.fetch_add(1, Ordering::SeqCst);
            // Hold the handler open so the threads overlap inside it
            std::thread::sleep(std::time::Duration::from_millis(2));
            EventResponse::Handled
        });
        let start = Arc::new(std::sync::Barrier::new(4));
        let threads: Vec<_> = (0..4)
            .map(|_| {
                let d = d.clone();
                let start = Arc::clone(&start);
                std::thread::spawn(move || {
                    start.wait();
                    d.dispatch(TestEvent { value: 0 }).handler_count
                })
            })
            .collect();
        let ran: usize = threads.into_iter().map(|t| t.join().unwrap()).sum();
        assert_eq!(calls.load(Ordering::SeqCst), 1);
        assert_eq!(ran, 1);
    }
}
