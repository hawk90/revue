//! The validator value and its combinators

use super::ValidationError;
use std::borrow::Cow;
use std::fmt;
use std::sync::Arc;

type CheckFn = dyn Fn(&str) -> Result<(), ValidationError> + Send + Sync;

/// A check on a string value
///
/// A `Validator` is a cheap-to-clone value (the check is shared behind an `Arc`) and is
/// `Send + Sync`. Build one from the built-in constructors ([`Validator::required`],
/// [`Validator::email`], …) or from any closure with [`Validator::new`], and combine them with
/// [`and`](Validator::and), [`or`](Validator::or), [`not`](Validator::not),
/// [`all_of`](Validator::all_of) and [`any_of`](Validator::any_of).
///
/// ```
/// use revue::validation::Validator;
///
/// let username = Validator::required()
///     .and(Validator::length_range(3, 16))
///     .and(Validator::alphanumeric());
///
/// assert!(username.validate("hong123").is_ok());
/// assert_eq!(username.validate("").unwrap_err().code, "required");
/// assert_eq!(username.validate("ab").unwrap_err().code, "length_range");
/// assert_eq!(username.validate("hong-123").unwrap_err().code, "alphanumeric");
/// ```
#[derive(Clone)]
pub struct Validator {
    check: Arc<CheckFn>,
}

impl Validator {
    /// A validator from a closure
    ///
    /// ```
    /// use revue::validation::{ValidationError, Validator};
    ///
    /// let even = Validator::new(|v| match v.parse::<i64>() {
    ///     Ok(n) if n % 2 == 0 => Ok(()),
    ///     _ => Err(ValidationError::new("even", "Must be an even number")),
    /// });
    /// assert!(even.validate("4").is_ok());
    /// assert_eq!(even.validate("3").unwrap_err().code, "even");
    /// ```
    pub fn new<F>(check: F) -> Self
    where
        F: Fn(&str) -> Result<(), ValidationError> + Send + Sync + 'static,
    {
        Self {
            check: Arc::new(check),
        }
    }

    /// Check a value
    ///
    /// # Errors
    ///
    /// Returns the [`ValidationError`] of the first check that fails.
    pub fn validate(&self, value: &str) -> Result<(), ValidationError> {
        (self.check)(value)
    }

    /// Passes when both pass; reports the first failure (`self` is checked first)
    pub fn and(self, other: Validator) -> Self {
        Self::new(move |v| {
            self.validate(v)?;
            other.validate(v)
        })
    }

    /// Passes when either passes; same as [`any_of`](Validator::any_of) of the two
    pub fn or(self, other: Validator) -> Self {
        Self::any_of([self, other])
    }

    /// Passes when `self` fails; reports `code` and `message` when `self` passes
    ///
    /// Most built-ins pass the empty value, so their negation fails it; combine with
    /// [`any_of`](Validator::any_of) or check emptiness first when an empty value is allowed.
    ///
    /// ```
    /// use revue::validation::Validator;
    ///
    /// let not_admin = Validator::contains("admin").not("reserved", "Must not contain 'admin'");
    /// assert!(not_admin.validate("hong").is_ok());
    /// assert_eq!(not_admin.validate("superadmin").unwrap_err().code, "reserved");
    /// ```
    pub fn not(self, code: impl Into<Cow<'static, str>>, message: impl Into<String>) -> Self {
        let error = ValidationError::new(code, message);
        Self::new(move |v| match self.validate(v) {
            Ok(()) => Err(error.clone()),
            Err(_) => Ok(()),
        })
    }

    /// The same check reporting another message (the code stays)
    pub fn with_message(self, message: impl Into<String>) -> Self {
        let message = message.into();
        Self::new(move |v| {
            self.validate(v)
                .map_err(|e| e.with_message(message.clone()))
        })
    }

    /// Passes when every validator passes (an empty list passes); reports the first failure
    pub fn all_of(validators: impl IntoIterator<Item = Validator>) -> Self {
        let validators: Vec<Validator> = validators.into_iter().collect();
        Self::new(move |v| {
            validators
                .iter()
                .try_for_each(|validator| validator.validate(v))
        })
    }

    /// Passes when at least one validator passes
    ///
    /// When none passes (an empty list never passes), it reports the code `"any_of"` with
    /// "None of the conditions were met"; use [`with_message`](Validator::with_message) for a
    /// better message.
    pub fn any_of(validators: impl IntoIterator<Item = Validator>) -> Self {
        let validators: Vec<Validator> = validators.into_iter().collect();
        Self::new(move |v| {
            if validators
                .iter()
                .any(|validator| validator.validate(v).is_ok())
            {
                Ok(())
            } else {
                Err(ValidationError::new(
                    "any_of",
                    "None of the conditions were met",
                ))
            }
        })
    }
}

impl fmt::Debug for Validator {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Validator").finish_non_exhaustive()
    }
}
