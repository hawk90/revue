//! IME (Input Method Editor) tests

use revue::event::{
    Candidate, CompositionEvent, CompositionState, ImeState, PreeditSegment, PreeditString,
};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

#[test]
fn test_composition_state_default() {
    let ime = ImeState::new();
    assert_eq!(ime.state(), CompositionState::Idle);
    assert!(!ime.is_composing());
}

#[test]
fn test_start_composition() {
    let mut ime = ImeState::new();
    ime.start_composition();

    assert_eq!(ime.state(), CompositionState::Composing);
    assert!(ime.is_composing());
}

#[test]
fn test_update_composition() {
    let mut ime = ImeState::new();
    ime.start_composition();
    ime.update_composition("かん", 2);

    assert_eq!(ime.composing_text(), "かん");
    assert_eq!(ime.cursor(), 2);
}

#[test]
fn test_commit() {
    let mut ime = ImeState::new();
    ime.start_composition();
    ime.update_composition("かん", 2);

    let result = ime.commit("漢");

    assert_eq!(result, Some("漢".to_string()));
    assert!(!ime.is_composing());
}

#[test]
fn test_cancel() {
    let mut ime = ImeState::new();
    ime.start_composition();
    ime.update_composition("test", 4);
    ime.cancel();

    assert!(!ime.is_composing());
    assert!(ime.composing_text().is_empty());
}

#[test]
fn test_candidates() {
    let mut ime = ImeState::new();
    ime.start_composition();
    ime.update_composition("kan", 3);

    ime.set_candidates(vec![
        Candidate::new("漢"),
        Candidate::new("感"),
        Candidate::new("間"),
    ]);

    assert_eq!(ime.candidates().len(), 3);
    assert_eq!(ime.selected_candidate(), 0);
    assert_eq!(ime.selected_text(), Some("漢"));
}

#[test]
fn test_clearing_candidates_returns_to_composing() {
    let mut ime = ImeState::new();
    ime.start_composition();
    ime.update_composition("kan", 3);
    ime.set_candidates(vec![Candidate::new("漢"), Candidate::new("感")]);
    assert_eq!(ime.state(), CompositionState::Selecting);

    ime.set_candidates(vec![]);
    assert!(ime.candidates().is_empty());
    assert_eq!(ime.state(), CompositionState::Composing);
    assert!(ime.is_composing());
    assert_eq!(ime.composing_text(), "kan");
}

#[test]
fn test_empty_candidates_while_idle_stay_idle() {
    let mut ime = ImeState::new();
    ime.set_candidates(vec![]);
    assert_eq!(ime.state(), CompositionState::Idle);
}

#[test]
fn test_candidate_navigation() {
    let mut ime = ImeState::new();
    ime.start_composition();
    ime.set_candidates(vec![
        Candidate::new("a"),
        Candidate::new("b"),
        Candidate::new("c"),
    ]);

    assert_eq!(ime.selected_candidate(), 0);

    ime.next_candidate();
    assert_eq!(ime.selected_candidate(), 1);

    ime.next_candidate();
    assert_eq!(ime.selected_candidate(), 2);

    ime.next_candidate(); // Wraps around
    assert_eq!(ime.selected_candidate(), 0);

    ime.prev_candidate(); // Wraps around
    assert_eq!(ime.selected_candidate(), 2);
}

#[test]
fn test_commit_selected() {
    let mut ime = ImeState::new();
    ime.start_composition();
    ime.set_candidates(vec![Candidate::new("first"), Candidate::new("second")]);
    ime.next_candidate();

    let result = ime.commit_selected();
    assert_eq!(result, Some("second".to_string()));
}

#[test]
fn test_backspace() {
    let mut ime = ImeState::new();
    ime.start_composition();
    ime.update_composition("test", 4);

    assert!(ime.backspace());
    assert_eq!(ime.composing_text(), "tes");
    assert_eq!(ime.cursor(), 3);
}

#[test]
fn test_backspace_cancels_empty() {
    let mut ime = ImeState::new();
    ime.start_composition();
    ime.update_composition("a", 1);

    ime.backspace();
    assert!(!ime.is_composing());
}

#[test]
fn test_cursor_movement() {
    let mut ime = ImeState::new();
    ime.start_composition();
    ime.update_composition("test", 4);

    ime.move_cursor_left();
    assert_eq!(ime.cursor(), 3);

    ime.move_cursor_left();
    ime.move_cursor_left();
    ime.move_cursor_left();
    assert_eq!(ime.cursor(), 0);

    ime.move_cursor_left(); // Should not go below 0
    assert_eq!(ime.cursor(), 0);

    ime.move_cursor_right();
    assert_eq!(ime.cursor(), 1);
}

#[test]
fn test_ime_callback() {
    let (mut ime, events) = recording();

    ime.start_composition();
    ime.update_composition("a", 1);
    ime.commit("A");

    assert_eq!(
        *events.lock().unwrap(),
        [
            CompositionEvent::Start,
            CompositionEvent::Update {
                text: "a".into(),
                cursor: 1
            },
            CompositionEvent::End {
                text: Some("A".into())
            },
        ]
    );
}

#[test]
fn test_disabled_ime() {
    let mut ime = ImeState::new();
    ime.disable();

    ime.start_composition();
    assert!(!ime.is_composing());
}

#[test]
fn test_candidate_builder() {
    let candidate = Candidate::new("漢")
        .with_label("1")
        .with_annotation("Chinese character");

    assert_eq!(candidate.text, "漢");
    assert_eq!(candidate.label, Some("1".to_string()));
    assert_eq!(candidate.annotation, Some("Chinese character".to_string()));
}

#[test]
fn test_preedit_string() {
    let mut ime = ImeState::new();
    ime.start_composition();
    ime.update_composition("hello", 2);

    let preedit = PreeditString::from_ime(&ime);
    assert!(!preedit.is_empty());
    assert_eq!(preedit.text(), "hello");
}

/// The deprecated config still round-trips until 4.0 removes it (#846)
#[test]
#[allow(deprecated)]
fn test_ime_config() {
    use revue::event::{CompositionStyle, ImeConfig};

    let config = ImeConfig {
        composition_style: CompositionStyle::Highlight,
        show_candidates: false,
        max_candidates: 5,
        candidate_offset: (1, 2),
        inline_composition: true,
    };

    let mut ime = ImeState::with_config(config.clone());
    assert_eq!(ime.config().max_candidates, 5);

    ime.set_config(ImeConfig {
        max_candidates: 7,
        ..config
    });
    assert_eq!(ime.config().max_candidates, 7);
}

// =============================================================================

/// A disabled IME takes no composition input at all: no text, no events, and
/// it stays `Idle` - `update_composition` used to store the text and emit an
/// `Update` while the state stayed `Idle`.
#[test]
fn a_disabled_ime_ignores_composition_updates() {
    let mut ime = ImeState::new();
    let events = Arc::new(AtomicUsize::new(0));
    let seen = events.clone();
    ime.on_composition(move |_| {
        seen.fetch_add(1, Ordering::SeqCst);
    });
    ime.disable();

    ime.update_composition("か", 1);

    assert_eq!(ime.state(), CompositionState::Idle);
    assert_eq!(ime.composing_text(), "");
    assert_eq!(ime.cursor(), 0);
    assert_eq!(
        events.load(Ordering::SeqCst),
        0,
        "a disabled IME emitted events"
    );
}

/// An update over the length limit is ignored outright - it does not start a
/// composition first.
#[test]
fn an_over_long_update_does_not_start_a_composition() {
    let mut ime = ImeState::new();
    let events = Arc::new(AtomicUsize::new(0));
    let seen = events.clone();
    ime.on_composition(move |_| {
        seen.fetch_add(1, Ordering::SeqCst);
    });

    ime.update_composition(&"a".repeat(100_000), 0);

    assert_eq!(ime.state(), CompositionState::Idle);
    assert_eq!(events.load(Ordering::SeqCst), 0);
}

// =============================================================================
// Events, limits and edges
// =============================================================================

/// An IME that records every event it emits.
fn recording() -> (ImeState, Arc<Mutex<Vec<CompositionEvent>>>) {
    let mut ime = ImeState::new();
    let events = Arc::new(Mutex::new(Vec::new()));
    let sink = Arc::clone(&events);
    ime.on_composition(move |event| sink.lock().unwrap().push(event.clone()));
    (ime, events)
}

fn candidates(texts: &[&str]) -> Vec<Candidate> {
    texts.iter().map(|&t| Candidate::new(t)).collect()
}

#[test]
fn an_ime_can_be_turned_off_and_on() {
    let mut ime = ImeState::new();
    assert!(ime.is_enabled());
    ime.disable();
    assert!(!ime.is_enabled());
    ime.enable();
    assert!(ime.is_enabled());
}

#[test]
fn disabling_cancels_a_composition_and_an_idle_ime_says_nothing() {
    let (mut ime, events) = recording();
    ime.disable();
    assert!(events.lock().unwrap().is_empty());

    ime.enable();
    ime.update_composition("ka", 2);
    events.lock().unwrap().clear();
    ime.disable();
    assert_eq!(ime.state(), CompositionState::Idle);
    assert_eq!(
        *events.lock().unwrap(),
        [CompositionEvent::End { text: None }]
    );
}

#[test]
fn moving_through_candidates_reports_each_selection() {
    let (mut ime, events) = recording();
    ime.update_composition("kan", 3);
    events.lock().unwrap().clear();

    ime.set_candidates(candidates(&["漢", "感", "缶"]));
    ime.select_candidate(2);
    ime.prev_candidate();

    let selected: Vec<usize> = events
        .lock()
        .unwrap()
        .iter()
        .map(|event| match event {
            CompositionEvent::CandidatesChanged {
                candidates,
                selected,
            } => {
                assert_eq!(candidates, &["漢", "感", "缶"]);
                *selected
            }
            other => panic!("unexpected {other:?}"),
        })
        .collect();
    assert_eq!(selected, [0, 2, 1]);
    assert_eq!(ime.selected_text(), Some("感"));
}

#[test]
fn selecting_past_the_last_candidate_does_nothing() {
    let (mut ime, events) = recording();
    ime.update_composition("kan", 3);
    ime.set_candidates(candidates(&["漢", "感"]));
    events.lock().unwrap().clear();

    ime.select_candidate(2);
    assert_eq!(ime.selected_candidate(), 0);
    assert!(events.lock().unwrap().is_empty());

    ime.select_candidate(1);
    assert_eq!(ime.selected_candidate(), 1);
}

#[test]
fn a_candidate_list_at_the_limit_is_taken_and_one_more_is_not() {
    let mut ime = ImeState::new();
    ime.update_composition("a", 1);

    let names: Vec<String> = (0..1_001).map(|i| i.to_string()).collect();
    let refs: Vec<&str> = names.iter().map(String::as_str).collect();

    ime.set_candidates(candidates(&refs[..1_000]));
    assert_eq!(ime.candidates().len(), 1_000);

    ime.set_candidates(candidates(&["x"]));
    ime.set_candidates(candidates(&refs));
    assert_eq!(ime.candidates().len(), 1, "1001 candidates are refused");
}

#[test]
fn an_update_over_the_byte_limit_is_refused_even_with_few_characters() {
    // 4,000 three-byte characters: 12,000 bytes, past the 10,000 limit
    let mut ime = ImeState::new();
    ime.update_composition("a", 1);
    ime.update_composition(&"漢".repeat(4_000), 0);
    assert_eq!(ime.composing_text(), "a");
}

#[test]
fn committing_without_candidates_commits_the_composing_text() {
    let mut ime = ImeState::new();
    ime.update_composition("kana", 4);
    assert_eq!(ime.commit_selected(), Some("kana".to_string()));
    assert_eq!(ime.state(), CompositionState::Idle);

    ime.start_composition();
    assert_eq!(ime.commit_selected(), None, "nothing typed yet");
}

#[test]
fn backspace_at_the_start_of_the_text_does_nothing() {
    let mut ime = ImeState::new();
    ime.update_composition("ka", 0);
    assert!(!ime.backspace());
    assert_eq!(ime.composing_text(), "ka");
}

#[test]
fn the_cursor_stops_at_the_end_of_the_text() {
    let (mut ime, events) = recording();
    ime.update_composition("ka", 2);
    events.lock().unwrap().clear();

    ime.move_cursor_right();
    assert_eq!(ime.cursor(), 2);
    assert!(events.lock().unwrap().is_empty());
}

#[test]
fn cleared_callbacks_hear_nothing() {
    let (mut ime, events) = recording();
    ime.clear_callbacks();
    ime.update_composition("ka", 2);
    ime.cancel();
    assert!(events.lock().unwrap().is_empty());
}

#[test]
fn a_preedit_lists_its_segments_and_is_empty_without_text() {
    let mut ime = ImeState::new();
    ime.update_composition("hello", 2);
    let preedit = PreeditString::from_ime(&ime);
    let texts: Vec<&str> = preedit.segments().iter().map(|s| s.text.as_str()).collect();
    assert_eq!(texts, ["he", "", "llo"]);
    assert!(preedit.segments()[1].has_cursor);

    let mut blank = PreeditString::new();
    assert!(blank.is_empty());
    blank.add_segment(PreeditSegment {
        text: String::new(),
        highlighted: false,
        has_cursor: true,
        cursor_pos: 0,
    });
    assert_eq!(blank.segments().len(), 1);
    assert!(blank.is_empty(), "a segment with no text is still empty");

    blank.add_segment(PreeditSegment {
        text: "a".into(),
        highlighted: true,
        has_cursor: false,
        cursor_pos: 0,
    });
    assert!(!blank.is_empty());
}

#[test]
fn a_preedit_with_the_cursor_at_an_end_has_one_text_segment() {
    let texts = |text: &str, cursor: usize| {
        let mut ime = ImeState::new();
        ime.update_composition(text, cursor);
        let preedit = PreeditString::from_ime(&ime);
        preedit
            .segments()
            .iter()
            .map(|s| s.text.clone())
            .collect::<Vec<_>>()
    };
    assert_eq!(texts("ka", 0), ["", "ka"]);
    assert_eq!(texts("ka", 2), ["ka", ""]);
    assert!(PreeditString::from_ime(&ImeState::new())
        .segments()
        .is_empty());
}
