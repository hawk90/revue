//! The built-in validators
//!
//! Every built-in except [`Validator::required`], the length checks, [`Validator::equal_to`] and
//! [`Validator::not_one_of`] passes an empty value: put [`Validator::required`] first when the
//! field must be filled in.

use super::{ValidationError, Validator};

fn fail(code: &'static str, message: impl Into<String>) -> Result<(), ValidationError> {
    Err(ValidationError::new(code, message))
}

/// A finite number, or `None` (`"NaN"`, `"inf"` and text that is not a number)
fn finite_number(value: &str) -> Option<f64> {
    value.parse::<f64>().ok().filter(|n| n.is_finite())
}

/// A validator that checks every character of a non-empty value
fn every_char(code: &'static str, message: &'static str, ok: fn(char) -> bool) -> Validator {
    Validator::new(move |v| {
        if v.chars().all(ok) {
            Ok(())
        } else {
            fail(code, message)
        }
    })
}

/// A validator over the number in a non-empty value
fn number_check(
    code: &'static str,
    message: String,
    ok: impl Fn(f64) -> bool + Send + Sync + 'static,
) -> Validator {
    Validator::new(move |v| {
        if v.is_empty() {
            return Ok(());
        }
        match finite_number(v) {
            Some(n) if ok(n) => Ok(()),
            Some(_) => fail(code, message.clone()),
            None => fail("numeric", "Must be a number"),
        }
    })
}

impl Validator {
    /// The value must not be empty or only whitespace (code `"required"`)
    pub fn required() -> Self {
        Self::new(|v| {
            if v.trim().is_empty() {
                fail("required", "This field is required")
            } else {
                Ok(())
            }
        })
    }

    /// At least `min` characters, counting `char`s, not bytes (code `"min_length"`)
    pub fn min_length(min: usize) -> Self {
        Self::new(move |v| {
            if v.chars().count() < min {
                fail("min_length", format!("Must be at least {} characters", min))
            } else {
                Ok(())
            }
        })
    }

    /// At most `max` characters, counting `char`s, not bytes (code `"max_length"`)
    pub fn max_length(max: usize) -> Self {
        Self::new(move |v| {
            if v.chars().count() > max {
                fail("max_length", format!("Must be at most {} characters", max))
            } else {
                Ok(())
            }
        })
    }

    /// Between `min` and `max` characters inclusive, counting `char`s (code `"length_range"`)
    pub fn length_range(min: usize, max: usize) -> Self {
        Self::new(move |v| {
            let len = v.chars().count();
            if len < min || len > max {
                fail(
                    "length_range",
                    format!("Must be between {} and {} characters", min, max),
                )
            } else {
                Ok(())
            }
        })
    }

    /// An email address (code `"email"`)
    ///
    /// Exactly one `@`, a local part of 1..=64 bytes, a domain of 1..=253 bytes with a `.` that
    /// is not its last character, no whitespace, at most 254 bytes in all. An empty value passes.
    pub fn email() -> Self {
        Self::new(|v| {
            if v.is_empty() {
                return Ok(());
            }
            if v.contains(char::is_whitespace) {
                return fail("email", "Invalid email: cannot contain whitespace");
            }
            if v.len() > 254 {
                return fail("email", "Invalid email: too long (max 254 characters)");
            }
            let Some((local, domain)) = v.split_once('@') else {
                return fail("email", "Invalid email: must contain exactly one '@'");
            };
            if domain.contains('@') {
                return fail("email", "Invalid email: must contain exactly one '@'");
            }
            if local.is_empty() || local.len() > 64 {
                return fail("email", "Invalid email: local part is invalid");
            }
            if domain.is_empty() || domain.len() > 253 {
                return fail("email", "Invalid email: domain part is invalid");
            }
            if !domain.contains('.') {
                return fail("email", "Invalid email: domain must contain '.'");
            }
            if domain.ends_with('.') {
                return fail(
                    "email",
                    "Invalid email: domain must have characters after '.'",
                );
            }
            Ok(())
        })
    }

    /// An `http://` or `https://` URL with a host (code `"url"`)
    ///
    /// No whitespace or control character anywhere. The scheme is matched case-insensitively
    /// (`HTTP://` passes). After it come an optional `user@`, a host, an optional `:port`
    /// (`0..=65535`), then any path, query or fragment. The host is a domain name of one or more
    /// dot-separated labels (letters, non-ASCII ones too, digits and inner hyphens; the last
    /// label not all digits), so `http://localhost` passes, an IPv4 address or a bracketed IPv6
    /// address. An empty value passes.
    pub fn url() -> Self {
        Self::new(|v| {
            if v.is_empty() {
                return Ok(());
            }
            match super::check_http_url(v) {
                Ok(()) => Ok(()),
                Err(super::UrlProblem::Scheme) => {
                    fail("url", "URL must start with http:// or https://")
                }
                Err(super::UrlProblem::Format) => fail("url", "Invalid URL format"),
            }
        })
    }

    /// A finite number as `f64` parses it: `-5`, `1.5`, `1e3` (code `"numeric"`)
    ///
    /// `NaN`, `inf` and `infinity` fail. An empty value passes.
    pub fn numeric() -> Self {
        Self::new(|v| {
            if v.is_empty() || finite_number(v).is_some() {
                Ok(())
            } else {
                fail("numeric", "Must be a number")
            }
        })
    }

    /// An integer that fits `i64` (code `"integer"`)
    ///
    /// An empty value passes.
    pub fn integer() -> Self {
        Self::new(|v| {
            if v.is_empty() || v.parse::<i64>().is_ok() {
                Ok(())
            } else {
                fail("integer", "Must be an integer")
            }
        })
    }

    /// A number `>= min` (code `"min"`; `"numeric"` when the value is not a finite number)
    ///
    /// An empty value passes.
    pub fn min(min: f64) -> Self {
        number_check("min", format!("Must be at least {}", min), move |n| {
            n >= min
        })
    }

    /// A number `<= max` (code `"max"`; `"numeric"` when the value is not a finite number)
    ///
    /// An empty value passes.
    pub fn max(max: f64) -> Self {
        number_check("max", format!("Must be at most {}", max), move |n| n <= max)
    }

    /// A number in `min..=max` (code `"value_range"`; `"numeric"` when the value is not a
    /// finite number)
    ///
    /// An empty value passes.
    pub fn value_range(min: f64, max: f64) -> Self {
        number_check(
            "value_range",
            format!("Must be between {} and {}", min, max),
            move |n| n >= min && n <= max,
        )
    }

    /// Only letters and digits, Unicode-aware (`char::is_alphanumeric`), so Hangul and accented
    /// letters pass (code `"alphanumeric"`)
    ///
    /// An empty value passes.
    pub fn alphanumeric() -> Self {
        every_char(
            "alphanumeric",
            "Must contain only letters and numbers",
            char::is_alphanumeric,
        )
    }

    /// Only letters, Unicode-aware (`char::is_alphabetic`) (code `"alphabetic"`)
    ///
    /// An empty value passes.
    pub fn alphabetic() -> Self {
        every_char(
            "alphabetic",
            "Must contain only letters",
            char::is_alphabetic,
        )
    }

    /// Only lowercase letters (`char::is_lowercase`) (code `"lowercase"`)
    ///
    /// Digits, spaces and letters without case (such as Hangul) fail. An empty value passes.
    pub fn lowercase() -> Self {
        every_char("lowercase", "Must be lowercase", char::is_lowercase)
    }

    /// Only uppercase letters (`char::is_uppercase`) (code `"uppercase"`)
    ///
    /// Digits, spaces and letters without case (such as Hangul) fail. An empty value passes.
    pub fn uppercase() -> Self {
        every_char("uppercase", "Must be uppercase", char::is_uppercase)
    }

    /// No whitespace anywhere (code `"no_whitespace"`)
    pub fn no_whitespace() -> Self {
        Self::new(|v| {
            if v.contains(char::is_whitespace) {
                fail("no_whitespace", "Must not contain whitespace")
            } else {
                Ok(())
            }
        })
    }

    /// The value contains `substring` (code `"contains"`)
    ///
    /// An empty value passes.
    pub fn contains(substring: impl Into<String>) -> Self {
        let substring = substring.into();
        let message = format!("Must contain '{}'", substring);
        Self::new(move |v| {
            if v.is_empty() || v.contains(substring.as_str()) {
                Ok(())
            } else {
                fail("contains", message.clone())
            }
        })
    }

    /// The value is exactly one of `values` (code `"one_of"`)
    ///
    /// An empty value passes.
    pub fn one_of<S: Into<String>>(values: impl IntoIterator<Item = S>) -> Self {
        let values: Vec<String> = values.into_iter().map(Into::into).collect();
        let message = format!("Must be one of: {}", values.join(", "));
        Self::new(move |v| {
            if v.is_empty() || values.iter().any(|allowed| allowed == v) {
                Ok(())
            } else {
                fail("one_of", message.clone())
            }
        })
    }

    /// The value is none of `values` (code `"not_one_of"`)
    pub fn not_one_of<S: Into<String>>(values: impl IntoIterator<Item = S>) -> Self {
        let values: Vec<String> = values.into_iter().map(Into::into).collect();
        Self::new(move |v| {
            if values.iter().any(|denied| denied == v) {
                fail("not_one_of", "This value is not allowed")
            } else {
                Ok(())
            }
        })
    }

    /// The value equals `expected` exactly (code `"equal_to"`)
    pub fn equal_to(expected: impl Into<String>) -> Self {
        let expected = expected.into();
        Self::new(move |v| {
            if v == expected {
                Ok(())
            } else {
                fail("equal_to", "Values do not match")
            }
        })
    }

    /// A predicate with a message (code `"custom"`)
    pub fn custom<F>(predicate: F, message: impl Into<String>) -> Self
    where
        F: Fn(&str) -> bool + Send + Sync + 'static,
    {
        let message = message.into();
        Self::new(move |v| {
            if predicate(v) {
                Ok(())
            } else {
                fail("custom", message.clone())
            }
        })
    }

    /// The value matches the regular expression `pattern` (code `"pattern"`)
    ///
    /// Uses the [`regex`](https://docs.rs/regex) crate (Cargo feature `regex`). The match is not
    /// anchored: write `^…$` to match the whole value. An empty value passes.
    ///
    /// When `pattern` is not a valid regular expression, the returned validator fails every
    /// value, the empty one too, with the code `"pattern"` and a message that starts with
    /// `Invalid pattern` and names the regex error, so a typo in a pattern never lets values
    /// through.
    ///
    /// ```
    /// use revue::validation::Validator;
    ///
    /// let phone = Validator::pattern(r"^\d{3}-\d{4}$");
    /// assert!(phone.validate("555-1234").is_ok());
    /// assert_eq!(phone.validate("5551234").unwrap_err().code, "pattern");
    ///
    /// let broken = Validator::pattern("(");
    /// assert!(broken.validate("anything").unwrap_err().message.starts_with("Invalid pattern"));
    /// ```
    #[cfg(feature = "regex")]
    pub fn pattern(pattern: &str) -> Self {
        match regex::Regex::new(pattern) {
            Ok(re) => {
                let message = format!("Must match the pattern {}", pattern);
                Self::new(move |v| {
                    if v.is_empty() || re.is_match(v) {
                        Ok(())
                    } else {
                        fail("pattern", message.clone())
                    }
                })
            }
            Err(err) => {
                let message = format!("Invalid pattern {:?}: {}", pattern, err);
                Self::new(move |_| fail("pattern", message.clone()))
            }
        }
    }
}
