//! Form validation utilities
//!
//! Deprecated since 3.19.0: use [`revue::validation`](crate::validation), the one validator set
//! for forms, widgets and app code (#1268). Everything here keeps working until 4.0.
//!
//! # Example
//!
//! ```
//! # #![allow(deprecated)]
//! use revue::utils::validation::{all_of, email, min_length, required};
//!
//! // Simple validation
//! let result = required()("hello");
//! assert!(result.is_ok());
//!
//! // Chained validators
//! let email_validator = all_of(vec![required(), min_length(5), email()]);
//!
//! assert!(email_validator("user@example.com").is_ok());
//! assert!(email_validator("").is_err());
//! ```

// The deprecated items use each other until 4.0 (#1268)
#![allow(deprecated)]

use std::fmt;

/// Validation error with message
#[derive(Clone, Debug, PartialEq, Eq)]
#[deprecated(
    since = "3.19.0",
    note = "use revue::validation::ValidationError (#1268)"
)]
pub struct ValidationError {
    /// Error message
    pub message: String,
    /// Optional field name
    pub field: Option<String>,
}

impl ValidationError {
    /// Create new validation error
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
            field: None,
        }
    }

    /// Create validation error with field name
    pub fn with_field(message: impl Into<String>, field: impl Into<String>) -> Self {
        Self {
            message: message.into(),
            field: Some(field.into()),
        }
    }
}

impl fmt::Display for ValidationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.field {
            Some(field) => write!(f, "{}: {}", field, self.message),
            None => write!(f, "{}", self.message),
        }
    }
}

impl std::error::Error for ValidationError {}

/// Result type for validation
#[deprecated(
    since = "3.19.0",
    note = "use Result<(), revue::validation::ValidationError> (#1268)"
)]
pub type ValidationResult = Result<(), ValidationError>;

/// Validator function type
#[deprecated(since = "3.19.0", note = "use revue::validation::Validator (#1268)")]
pub type Validator = Box<dyn Fn(&str) -> ValidationResult + Send + Sync>;

/// Create a required field validator
#[deprecated(
    since = "3.19.0",
    note = "use revue::validation::Validator::required (#1268)"
)]
pub fn required() -> Validator {
    Box::new(|value: &str| {
        if value.trim().is_empty() {
            Err(ValidationError::new("This field is required"))
        } else {
            Ok(())
        }
    })
}

/// Create a minimum length validator, counting characters (not bytes)
#[deprecated(
    since = "3.19.0",
    note = "use revue::validation::Validator::min_length (#1268)"
)]
pub fn min_length(min: usize) -> Validator {
    Box::new(move |value: &str| {
        if value.chars().count() < min {
            Err(ValidationError::new(format!(
                "Must be at least {} characters",
                min
            )))
        } else {
            Ok(())
        }
    })
}

/// Create a maximum length validator, counting characters (not bytes)
#[deprecated(
    since = "3.19.0",
    note = "use revue::validation::Validator::max_length (#1268)"
)]
pub fn max_length(max: usize) -> Validator {
    Box::new(move |value: &str| {
        if value.chars().count() > max {
            Err(ValidationError::new(format!(
                "Must be at most {} characters",
                max
            )))
        } else {
            Ok(())
        }
    })
}

/// Create a length range validator, counting characters (not bytes)
#[deprecated(
    since = "3.19.0",
    note = "use revue::validation::Validator::length_range (#1268)"
)]
pub fn length_range(min: usize, max: usize) -> Validator {
    Box::new(move |value: &str| {
        let len = value.chars().count();
        if len < min || len > max {
            Err(ValidationError::new(format!(
                "Must be between {} and {} characters",
                min, max
            )))
        } else {
            Ok(())
        }
    })
}

/// Create an email validator
#[deprecated(
    since = "3.19.0",
    note = "use revue::validation::Validator::email (a stricter check) (#1268)"
)]
pub fn email() -> Validator {
    Box::new(|value: &str| {
        if value.is_empty() {
            return Ok(()); // Use required() for mandatory
        }

        // Simple email validation
        let parts: Vec<&str> = value.split('@').collect();
        if parts.len() != 2 {
            return Err(ValidationError::new("Invalid email format"));
        }

        let (local, domain) = (parts[0], parts[1]);

        if local.is_empty() || domain.is_empty() {
            return Err(ValidationError::new("Invalid email format"));
        }

        if !domain.contains('.') {
            return Err(ValidationError::new("Invalid email domain"));
        }

        Ok(())
    })
}

/// Create a URL validator
#[deprecated(
    since = "3.19.0",
    note = "use revue::validation::Validator::url (#1268)"
)]
pub fn url() -> Validator {
    Box::new(|value: &str| {
        if value.is_empty() {
            return Ok(());
        }

        match crate::validation::check_http_url(value) {
            Ok(()) => Ok(()),
            Err(crate::validation::UrlProblem::Scheme) => Err(ValidationError::new(
                "URL must start with http:// or https://",
            )),
            Err(crate::validation::UrlProblem::Format) => {
                Err(ValidationError::new("Invalid URL format"))
            }
        }
    })
}

/// Create a validator for one of a few known patterns
///
/// Known: `^\d+$`, `^[a-zA-Z]+$`, `^[a-zA-Z0-9]+$`, `^[a-zA-Z0-9_]+$`,
/// `^[a-zA-Z0-9_-]+$`, `^[a-z]+$` and `^[A-Z]+$`. Any other pattern accepts
/// every value.
#[deprecated(
    since = "3.19.0",
    note = "use revue::validation::Validator::pattern (a real regex, feature `regex`) (#1268)"
)]
pub fn pattern(pattern: &'static str, message: &'static str) -> Validator {
    Box::new(move |value: &str| {
        if value.is_empty() {
            return Ok(());
        }

        // Simple pattern matching (no full regex to avoid dependency)
        let matches = match pattern {
            r"^\d+$" => value.chars().all(|c| c.is_ascii_digit()),
            r"^[a-zA-Z]+$" => value.chars().all(|c| c.is_ascii_alphabetic()),
            r"^[a-zA-Z0-9]+$" => value.chars().all(|c| c.is_ascii_alphanumeric()),
            r"^[a-zA-Z0-9_]+$" => value.chars().all(|c| c.is_ascii_alphanumeric() || c == '_'),
            r"^[a-zA-Z0-9_-]+$" => value
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-'),
            r"^[a-z]+$" => value.chars().all(|c| c.is_ascii_lowercase()),
            r"^[A-Z]+$" => value.chars().all(|c| c.is_ascii_uppercase()),
            _ => true, // Unknown pattern, pass through
        };

        if matches {
            Ok(())
        } else {
            Err(ValidationError::new(message))
        }
    })
}

/// Create a numeric validator
#[deprecated(
    since = "3.19.0",
    note = "use revue::validation::Validator::numeric (any finite number) or Validator::pattern(r\"^\\d+$\") (#1268)"
)]
pub fn numeric() -> Validator {
    pattern(r"^\d+$", "Must be a number")
}

/// Create an alphabetic validator
#[deprecated(
    since = "3.19.0",
    note = "use revue::validation::Validator::alphabetic (Unicode letters) (#1268)"
)]
pub fn alphabetic() -> Validator {
    pattern(r"^[a-zA-Z]+$", "Must contain only letters")
}

/// Create an alphanumeric validator
#[deprecated(
    since = "3.19.0",
    note = "use revue::validation::Validator::alphanumeric (Unicode letters and digits) (#1268)"
)]
pub fn alphanumeric() -> Validator {
    pattern(r"^[a-zA-Z0-9]+$", "Must contain only letters and numbers")
}

/// Create a lowercase validator
#[deprecated(
    since = "3.19.0",
    note = "use revue::validation::Validator::lowercase (#1268)"
)]
pub fn lowercase() -> Validator {
    pattern(r"^[a-z]+$", "Must be lowercase")
}

/// Create an uppercase validator
#[deprecated(
    since = "3.19.0",
    note = "use revue::validation::Validator::uppercase (#1268)"
)]
pub fn uppercase() -> Validator {
    pattern(r"^[A-Z]+$", "Must be uppercase")
}

/// Create a minimum value validator for numeric strings
#[deprecated(
    since = "3.19.0",
    note = "use revue::validation::Validator::min (#1268)"
)]
pub fn min_value(min: i64) -> Validator {
    Box::new(move |value: &str| {
        if value.is_empty() {
            return Ok(());
        }

        match value.parse::<i64>() {
            Ok(n) if n >= min => Ok(()),
            Ok(_) => Err(ValidationError::new(format!("Must be at least {}", min))),
            Err(_) => Err(ValidationError::new("Must be a number")),
        }
    })
}

/// Create a maximum value validator for numeric strings
#[deprecated(
    since = "3.19.0",
    note = "use revue::validation::Validator::max (#1268)"
)]
pub fn max_value(max: i64) -> Validator {
    Box::new(move |value: &str| {
        if value.is_empty() {
            return Ok(());
        }

        match value.parse::<i64>() {
            Ok(n) if n <= max => Ok(()),
            Ok(_) => Err(ValidationError::new(format!("Must be at most {}", max))),
            Err(_) => Err(ValidationError::new("Must be a number")),
        }
    })
}

/// Create a value range validator for numeric strings
#[deprecated(
    since = "3.19.0",
    note = "use revue::validation::Validator::value_range (#1268)"
)]
pub fn value_range(min: i64, max: i64) -> Validator {
    Box::new(move |value: &str| {
        if value.is_empty() {
            return Ok(());
        }

        match value.parse::<i64>() {
            Ok(n) if n >= min && n <= max => Ok(()),
            Ok(_) => Err(ValidationError::new(format!(
                "Must be between {} and {}",
                min, max
            ))),
            Err(_) => Err(ValidationError::new("Must be a number")),
        }
    })
}

/// Create a custom validator with a predicate function
#[deprecated(
    since = "3.19.0",
    note = "use revue::validation::Validator::custom (#1268)"
)]
pub fn custom<F>(predicate: F, message: &'static str) -> Validator
where
    F: Fn(&str) -> bool + Send + Sync + 'static,
{
    Box::new(move |value: &str| {
        if predicate(value) {
            Ok(())
        } else {
            Err(ValidationError::new(message))
        }
    })
}

/// Create a validator that passes if any of the validators pass
#[deprecated(
    since = "3.19.0",
    note = "use revue::validation::Validator::any_of (#1268)"
)]
pub fn any_of(validators: Vec<Validator>) -> Validator {
    Box::new(move |value: &str| {
        for validator in &validators {
            if validator(value).is_ok() {
                return Ok(());
            }
        }
        Err(ValidationError::new("None of the conditions were met"))
    })
}

/// Create a validator that passes if all validators pass
#[deprecated(
    since = "3.19.0",
    note = "use revue::validation::Validator::all_of (#1268)"
)]
pub fn all_of(validators: Vec<Validator>) -> Validator {
    Box::new(move |value: &str| {
        for validator in &validators {
            validator(value)?;
        }
        Ok(())
    })
}

/// Create a validator that matches one of the allowed values
#[deprecated(
    since = "3.19.0",
    note = "use revue::validation::Validator::one_of (#1268)"
)]
pub fn one_of(values: &'static [&'static str]) -> Validator {
    Box::new(move |value: &str| {
        if value.is_empty() || values.contains(&value) {
            Ok(())
        } else {
            Err(ValidationError::new(format!(
                "Must be one of: {}",
                values.join(", ")
            )))
        }
    })
}

/// Create a validator that ensures value is not in the list
#[deprecated(
    since = "3.19.0",
    note = "use revue::validation::Validator::not_one_of (#1268)"
)]
pub fn not_one_of(values: &'static [&'static str]) -> Validator {
    Box::new(move |value: &str| {
        if values.contains(&value) {
            Err(ValidationError::new("This value is not allowed"))
        } else {
            Ok(())
        }
    })
}

/// Create a validator that ensures value matches another field
#[deprecated(
    since = "3.19.0",
    note = "use revue::validation::Validator::equal_to (#1268)"
)]
pub fn matches(other_value: String, field_name: &'static str) -> Validator {
    Box::new(move |value: &str| {
        if value == other_value {
            Ok(())
        } else {
            Err(ValidationError::new(format!("Must match {}", field_name)))
        }
    })
}

/// Form validation helper
#[deprecated(
    since = "3.19.0",
    note = "use a revue::validation::Validator per field; FormState takes them with FormFieldBuilder::rule (#1268)"
)]
pub struct FormValidator {
    fields: Vec<(String, Vec<Validator>)>,
}

impl FormValidator {
    /// Create new form validator
    pub fn new() -> Self {
        Self { fields: Vec::new() }
    }

    /// Add field with validators
    pub fn field(mut self, name: impl Into<String>, validators: Vec<Validator>) -> Self {
        self.fields.push((name.into(), validators));
        self
    }

    /// Validate all fields
    ///
    /// # Errors
    ///
    /// Returns `Err(Vec<ValidationError>)` with a list of validation errors
    /// if any field fails validation. Each error includes the field name
    /// and a description of what went wrong.
    pub fn validate(&self, values: &[(&str, &str)]) -> Result<(), Vec<ValidationError>> {
        let mut errors = Vec::new();

        for (field_name, validators) in &self.fields {
            let value = values
                .iter()
                .find(|(name, _)| name == field_name)
                .map(|(_, v)| *v)
                .unwrap_or("");

            for validator in validators {
                if let Err(mut err) = validator(value) {
                    err.field = Some(field_name.clone());
                    errors.push(err);
                    break; // One error per field
                }
            }
        }

        if errors.is_empty() {
            Ok(())
        } else {
            Err(errors)
        }
    }
}

impl Default for FormValidator {
    fn default() -> Self {
        Self::new()
    }
}
