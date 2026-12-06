//! Validators for text values: one set for forms, widgets and app code
//!
//! A [`Validator`] checks a `&str` and reports a [`ValidationError`] with a machine-readable
//! `code` and a message. Validators are cheap to clone, `Send + Sync`, and combine with
//! [`and`](Validator::and), [`or`](Validator::or), [`not`](Validator::not),
//! [`all_of`](Validator::all_of) and [`any_of`](Validator::any_of).
//!
//! ```
//! use revue::validation::Validator;
//!
//! let email = Validator::required().and(Validator::email());
//! assert!(email.validate("user@example.com").is_ok());
//! assert_eq!(email.validate("").unwrap_err().code, "required");
//! assert_eq!(email.validate("user@localhost").unwrap_err().code, "email");
//! ```
//!
//! [`FormState`](crate::patterns::form::FormState) takes a validator with
//! [`FormFieldBuilder::rule`](crate::patterns::form::FormFieldBuilder::rule).
//!
//! # Built-in validators
//!
//! Lengths count characters (`char`s), not bytes. Every built-in except `required`, the length
//! checks (an empty value has 0 characters), `equal_to` and `not_one_of` passes an empty value; put
//! [`Validator::required`] first when the field must be filled in.
//!
//! | Constructor | Passes when | Code |
//! |-------------|-------------|------|
//! | [`required()`](Validator::required) | not empty or only whitespace | `required` |
//! | [`min_length(n)`](Validator::min_length) | at least `n` characters | `min_length` |
//! | [`max_length(n)`](Validator::max_length) | at most `n` characters | `max_length` |
//! | [`length_range(a, b)`](Validator::length_range) | `a..=b` characters | `length_range` |
//! | [`email()`](Validator::email) | an email address | `email` |
//! | [`url()`](Validator::url) | an `http://` or `https://` URL with a host, no whitespace | `url` |
//! | [`numeric()`](Validator::numeric) | a finite number | `numeric` |
//! | [`integer()`](Validator::integer) | an `i64` | `integer` |
//! | [`min(x)`](Validator::min) / [`max(x)`](Validator::max) | a number `>= x` / `<= x` | `min` / `max` (`numeric` if not a number) |
//! | [`value_range(a, b)`](Validator::value_range) | a number in `a..=b` | `value_range` (`numeric` if not a number) |
//! | [`alphanumeric()`](Validator::alphanumeric) | Unicode letters and digits only | `alphanumeric` |
//! | [`alphabetic()`](Validator::alphabetic) | Unicode letters only | `alphabetic` |
//! | [`lowercase()`](Validator::lowercase) / [`uppercase()`](Validator::uppercase) | lowercase / uppercase letters only | `lowercase` / `uppercase` |
//! | [`no_whitespace()`](Validator::no_whitespace) | no whitespace | `no_whitespace` |
//! | [`contains(s)`](Validator::contains) | contains `s` | `contains` |
//! | [`one_of(list)`](Validator::one_of) / [`not_one_of(list)`](Validator::not_one_of) | in / not in `list` | `one_of` / `not_one_of` |
//! | [`equal_to(s)`](Validator::equal_to) | equals `s` | `equal_to` |
//! | `pattern(re)` (feature `regex`) | matches the regular expression | `pattern` |
//! | [`custom(f, msg)`](Validator::custom) | `f(value)` is true | `custom` |
//! | [`any_of(list)`](Validator::any_of) / [`or`](Validator::or) | at least one passes | `any_of` |
//! | [`not(code, msg)`](Validator::not) | the inner validator fails | the given code |
//!
//! [`all_of`](Validator::all_of) and [`and`](Validator::and) report the first failing
//! validator's error.

mod builtins;
mod error;
mod url;
mod validator;

pub use error::ValidationError;
pub(crate) use url::{check_http_url, UrlProblem};
pub use validator::Validator;
