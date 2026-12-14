//! The IME composition state machine

#[allow(deprecated)]
use super::ImeConfig;
use super::{Candidate, CompositionEvent, CompositionState};
use std::sync::Arc;

/// Maximum allowed composition text length to prevent memory exhaustion
const MAX_COMPOSITION_LENGTH: usize = 10_000;

/// Maximum allowed number of candidates to prevent memory exhaustion
const MAX_CANDIDATES: usize = 1_000;

// =============================================================================
// IME State
// =============================================================================

type CompositionCallback = Arc<dyn Fn(&CompositionEvent) + Send + Sync>;

/// IME state manager: the composition state machine an app with its own
/// input method feeds. A terminal never does - see the
/// [module docs](super#in-a-terminal).
pub struct ImeState {
    /// Current composition state
    state: CompositionState,
    /// Current composing text
    composing_text: String,
    /// Cursor position within composition
    cursor: usize,
    /// Available candidates
    candidates: Vec<Candidate>,
    /// Selected candidate index
    selected_candidate: usize,
    /// Configuration, kept for `config()` only: nothing reads it
    #[allow(deprecated)]
    config: ImeConfig,
    /// Composition event callbacks
    callbacks: Vec<CompositionCallback>,
    /// Whether IME is enabled
    enabled: bool,
}

#[allow(deprecated)]
impl ImeState {
    /// Create new IME state
    pub fn new() -> Self {
        Self {
            state: CompositionState::Idle,
            composing_text: String::new(),
            cursor: 0,
            candidates: Vec::new(),
            selected_candidate: 0,
            config: ImeConfig::default(),
            callbacks: Vec::new(),
            enabled: true,
        }
    }

    /// Create with custom configuration
    #[deprecated(
        since = "3.15.0",
        note = "revue never draws an IME display: in a terminal the terminal or OS input method draws the preedit and the candidate window, at the terminal cursor (#1457); an app drawing its own keeps its own settings"
    )]
    pub fn with_config(config: ImeConfig) -> Self {
        Self {
            config,
            ..Self::new()
        }
    }

    // -------------------------------------------------------------------------
    // Configuration
    // -------------------------------------------------------------------------

    /// Get configuration
    #[deprecated(
        since = "3.15.0",
        note = "revue never draws an IME display: in a terminal the terminal or OS input method draws the preedit and the candidate window, at the terminal cursor (#1457); an app drawing its own keeps its own settings"
    )]
    pub fn config(&self) -> &ImeConfig {
        &self.config
    }

    /// Set configuration
    #[deprecated(
        since = "3.15.0",
        note = "revue never draws an IME display: in a terminal the terminal or OS input method draws the preedit and the candidate window, at the terminal cursor (#1457); an app drawing its own keeps its own settings"
    )]
    pub fn set_config(&mut self, config: ImeConfig) {
        self.config = config;
    }

    /// Enable IME
    pub fn enable(&mut self) {
        self.enabled = true;
    }

    /// Disable IME
    pub fn disable(&mut self) {
        self.enabled = false;
        if self.state != CompositionState::Idle {
            self.cancel();
        }
    }

    /// Check if IME is enabled
    pub fn is_enabled(&self) -> bool {
        self.enabled
    }

    // -------------------------------------------------------------------------
    // State Queries
    // -------------------------------------------------------------------------

    /// Get current composition state
    pub fn state(&self) -> CompositionState {
        self.state
    }

    /// Check if currently composing
    pub fn is_composing(&self) -> bool {
        self.state != CompositionState::Idle
    }

    /// Get composing text
    pub fn composing_text(&self) -> &str {
        &self.composing_text
    }

    /// Get cursor position in composition
    pub fn cursor(&self) -> usize {
        self.cursor
    }

    /// Get candidates
    pub fn candidates(&self) -> &[Candidate] {
        &self.candidates
    }

    /// Get selected candidate index
    pub fn selected_candidate(&self) -> usize {
        self.selected_candidate
    }

    /// Get the currently selected candidate text
    pub fn selected_text(&self) -> Option<&str> {
        self.candidates
            .get(self.selected_candidate)
            .map(|c| c.text.as_str())
    }

    // -------------------------------------------------------------------------
    // Composition Control
    // -------------------------------------------------------------------------

    /// Emit CandidatesChanged event with current candidates
    ///
    /// Helper method to avoid repeated string cloning code.
    /// Called whenever the candidate selection changes.
    fn emit_candidates_changed(&mut self) {
        let candidates: Vec<String> = self.candidates.iter().map(|c| c.text.clone()).collect();
        self.emit(CompositionEvent::CandidatesChanged {
            candidates,
            selected: self.selected_candidate,
        });
    }

    /// Start composition
    pub fn start_composition(&mut self) {
        if !self.enabled {
            return;
        }

        self.state = CompositionState::Composing;
        self.composing_text.clear();
        self.cursor = 0;
        self.candidates.clear();
        self.selected_candidate = 0;

        self.emit(CompositionEvent::Start);
    }

    /// Update composition text
    ///
    /// Starts a composition first if none is running. Does nothing while the
    /// IME is disabled, or when `text` is longer than the composition limit.
    pub fn update_composition(&mut self, text: &str, cursor: usize) {
        if !self.enabled {
            return;
        }

        // Reject overly long compositions to prevent memory exhaustion
        // Check both byte length and char count for proper Unicode handling
        // Validation must happen BEFORE any string allocation - and before
        // starting a composition, so a rejected update changes nothing
        let byte_len = text.len();
        let char_count = text.chars().count();

        if byte_len > MAX_COMPOSITION_LENGTH || char_count > MAX_COMPOSITION_LENGTH {
            return;
        }

        if self.state == CompositionState::Idle {
            self.start_composition();
        }

        // Only allocate after validation passes
        self.composing_text = text.to_string();
        self.cursor = cursor.min(char_count);

        self.emit(CompositionEvent::Update {
            text: self.composing_text.clone(),
            cursor: self.cursor,
        });
    }

    /// Set candidates
    ///
    /// A non-empty list enters [`CompositionState::Selecting`]; an empty one
    /// while selecting goes back to [`CompositionState::Composing`].
    pub fn set_candidates(&mut self, candidates: Vec<Candidate>) {
        // Reject excessive candidates to prevent memory exhaustion
        if candidates.len() > MAX_CANDIDATES {
            return;
        }

        self.candidates = candidates;
        self.selected_candidate = 0;

        if !self.candidates.is_empty() {
            self.state = CompositionState::Selecting;
        } else if self.state == CompositionState::Selecting {
            // Nothing left to select from; keep composing the text
            self.state = CompositionState::Composing;
        }

        self.emit_candidates_changed();
    }

    /// Select next candidate
    pub fn next_candidate(&mut self) {
        if self.candidates.is_empty() {
            return;
        }

        self.selected_candidate = (self.selected_candidate + 1) % self.candidates.len();

        self.emit_candidates_changed();
    }

    /// Select previous candidate
    pub fn prev_candidate(&mut self) {
        if self.candidates.is_empty() {
            return;
        }

        self.selected_candidate = if self.selected_candidate == 0 {
            self.candidates.len() - 1
        } else {
            self.selected_candidate - 1
        };

        self.emit_candidates_changed();
    }

    /// Select candidate by index
    pub fn select_candidate(&mut self, index: usize) {
        if index < self.candidates.len() {
            self.selected_candidate = index;

            self.emit_candidates_changed();
        }
    }

    /// Commit composition with current text or selected candidate
    pub fn commit(&mut self, text: &str) -> Option<String> {
        if self.state == CompositionState::Idle {
            return None;
        }

        let committed = text.to_string();
        self.reset_state();

        self.emit(CompositionEvent::End {
            text: Some(committed.clone()),
        });

        Some(committed)
    }

    /// Commit the currently selected candidate
    pub fn commit_selected(&mut self) -> Option<String> {
        if let Some(candidate) = self.candidates.get(self.selected_candidate) {
            let text = candidate.text.clone();
            self.commit(&text)
        } else if !self.composing_text.is_empty() {
            let text = self.composing_text.clone();
            self.commit(&text)
        } else {
            None
        }
    }

    /// Cancel composition
    pub fn cancel(&mut self) {
        if self.state == CompositionState::Idle {
            return;
        }

        self.reset_state();

        self.emit(CompositionEvent::End { text: None });
    }

    /// Handle backspace during composition
    pub fn backspace(&mut self) -> bool {
        if self.state == CompositionState::Idle || self.composing_text.is_empty() {
            return false;
        }

        // Remove the character before the cursor
        let mut chars: Vec<char> = self.composing_text.chars().collect();
        if self.cursor > 0 && self.cursor <= chars.len() {
            chars.remove(self.cursor - 1);
            self.composing_text = chars.into_iter().collect();
            self.cursor = self.cursor.saturating_sub(1);

            if self.composing_text.is_empty() {
                self.cancel();
            } else {
                self.emit(CompositionEvent::Update {
                    text: self.composing_text.clone(),
                    cursor: self.cursor,
                });
            }

            true
        } else {
            false
        }
    }

    /// Move cursor left within composition
    pub fn move_cursor_left(&mut self) {
        if self.cursor > 0 {
            self.cursor -= 1;
            self.emit(CompositionEvent::Update {
                text: self.composing_text.clone(),
                cursor: self.cursor,
            });
        }
    }

    /// Move cursor right within composition
    pub fn move_cursor_right(&mut self) {
        let len = self.composing_text.chars().count();
        if self.cursor < len {
            self.cursor += 1;
            self.emit(CompositionEvent::Update {
                text: self.composing_text.clone(),
                cursor: self.cursor,
            });
        }
    }

    // -------------------------------------------------------------------------
    // Callbacks
    // -------------------------------------------------------------------------

    /// Register composition event callback
    pub fn on_composition<F>(&mut self, callback: F)
    where
        F: Fn(&CompositionEvent) + Send + Sync + 'static,
    {
        self.callbacks.push(Arc::new(callback));
    }

    /// Clear all callbacks
    pub fn clear_callbacks(&mut self) {
        self.callbacks.clear();
    }

    // -------------------------------------------------------------------------
    // Internal
    // -------------------------------------------------------------------------

    fn reset_state(&mut self) {
        self.state = CompositionState::Idle;
        self.composing_text.clear();
        self.cursor = 0;
        self.candidates.clear();
        self.selected_candidate = 0;
    }

    fn emit(&self, event: CompositionEvent) {
        for callback in &self.callbacks {
            callback(&event);
        }
    }
}

impl Default for ImeState {
    fn default() -> Self {
        Self::new()
    }
}

// =============================================================================
// Security: IME Validation Tests
// =============================================================================

#[cfg(test)]
mod validation_tests {
    use super::*;

    // The limit is in bytes. A string has no more characters than bytes, so
    // the byte check is the one that refuses; these tests pick inputs whose
    // byte and character counts sit on different sides of the limit.

    #[test]
    fn an_update_one_byte_over_the_limit_is_refused() {
        let mut ime = ImeState::new();
        ime.start_composition();

        ime.update_composition(&"a".repeat(MAX_COMPOSITION_LENGTH + 1), 0);

        assert_eq!(ime.composing_text(), "");
    }

    #[test]
    fn test_update_composition_accepts_at_max_length() {
        let mut ime = ImeState::new();
        ime.start_composition();

        let text = "a".repeat(MAX_COMPOSITION_LENGTH);
        ime.update_composition(&text, MAX_COMPOSITION_LENGTH);

        assert_eq!(ime.composing_text(), text);
        assert_eq!(ime.cursor(), MAX_COMPOSITION_LENGTH);
    }

    #[test]
    fn the_limit_counts_bytes_not_characters() {
        let mut ime = ImeState::new();
        ime.start_composition();

        // 2,500 four-byte emoji are exactly 10,000 bytes
        let at_limit = "😀".repeat(MAX_COMPOSITION_LENGTH / 4);
        ime.update_composition(&at_limit, 0);
        assert_eq!(ime.composing_text(), at_limit);

        // One more is 10,004 bytes but only 2,501 characters
        ime.update_composition(&"😀".repeat(MAX_COMPOSITION_LENGTH / 4 + 1), 0);
        assert_eq!(ime.composing_text(), at_limit);

        // 2,501 of "aあ" are 10,004 bytes but only 5,002 characters
        ime.update_composition(&"aあ".repeat(2_501), 0);
        assert_eq!(ime.composing_text(), at_limit);
    }

    #[test]
    fn a_refused_update_keeps_the_text_and_cursor_before_it() {
        let mut ime = ImeState::new();
        ime.update_composition("test", 2);

        ime.update_composition(&"x".repeat(MAX_COMPOSITION_LENGTH * 2), 0);

        assert_eq!(ime.composing_text(), "test");
        assert_eq!(ime.cursor(), 2);
        assert_eq!(ime.state(), CompositionState::Composing);
    }

    #[test]
    fn an_empty_update_clears_the_text() {
        let mut ime = ImeState::new();
        ime.update_composition("ka", 2);

        ime.update_composition("", 0);

        assert_eq!(ime.composing_text(), "");
        assert_eq!(ime.cursor(), 0);
        assert!(ime.is_composing());
    }

    #[test]
    fn the_cursor_is_clamped_to_the_character_count() {
        let mut ime = ImeState::new();
        ime.start_composition();

        // Five characters in fifteen bytes
        ime.update_composition("こんにちは", 100);

        assert_eq!(ime.composing_text(), "こんにちは");
        assert_eq!(ime.cursor(), 5);
    }
}
