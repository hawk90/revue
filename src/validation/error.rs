//! The error a [`Validator`](super::Validator) reports

use std::borrow::Cow;
use std::fmt;

/// Why a value failed a [`Validator`](super::Validator)
///
/// `code` is machine-readable and stable (`"required"`, `"email"`, `"min_length"`, …; the
/// [module docs](super) list every built-in code), so tests and translations can match on it.
/// `message` is the English text to show. The error carries no field name: the form or widget
/// that owns the field attaches it when it reports the error.
///
/// ```
/// use revue::validation::{ValidationError, Validator};
///
/// let err = Validator::required().validate("  ").unwrap_err();
/// assert_eq!(err.code, "required");
/// assert_eq!(err.to_string(), "This field is required");
///
/// let err = ValidationError::new("reserved", "This name is taken");
/// assert_eq!(err.code, "reserved");
/// ```
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub struct ValidationError {
    /// Machine-readable code, e.g. `"required"`
    pub code: Cow<'static, str>,
    /// Human-readable message
    pub message: String,
}

impl ValidationError {
    /// An error with a code and a message
    pub fn new(code: impl Into<Cow<'static, str>>, message: impl Into<String>) -> Self {
        Self {
            code: code.into(),
            message: message.into(),
        }
    }

    /// An error with the code `"custom"`
    pub fn custom(message: impl Into<String>) -> Self {
        Self::new("custom", message)
    }

    /// The same error with another message (the code stays)
    pub fn with_message(mut self, message: impl Into<String>) -> Self {
        self.message = message.into();
        self
    }
}

impl fmt::Display for ValidationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for ValidationError {}
