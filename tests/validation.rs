//! Tests for `revue::validation`: every built-in at its edges, the combinators and the codes

#[path = "support/alloc_cap.rs"]
mod alloc_cap;
#[path = "support/url_cases.rs"]
mod url_cases;

use revue::validation::{ValidationError, Validator};
use url_cases::{INVALID_URLS, VALID_URLS};

/// The code of the error, or `None` when the value passes
fn code(validator: &Validator, value: &str) -> Option<String> {
    validator.validate(value).err().map(|e| e.code.into_owned())
}

fn passes(validator: &Validator, values: &[&str]) {
    for value in values {
        assert_eq!(code(validator, value), None, "{value:?} should pass");
    }
}

fn fails(validator: &Validator, expected: &str, values: &[&str]) {
    for value in values {
        assert_eq!(
            code(validator, value).as_deref(),
            Some(expected),
            "{value:?} should fail with {expected:?}"
        );
    }
}

// ==================== ValidationError ====================

#[test]
fn error_new_keeps_code_and_message_and_displays_the_message() {
    let err = ValidationError::new("reserved", "This name is taken");
    assert_eq!(err.code, "reserved");
    assert_eq!(err.message, "This name is taken");
    assert_eq!(err.to_string(), "This name is taken");

    let owned_code = ValidationError::new(String::from("dynamic"), String::from("m"));
    assert_eq!(owned_code.code, "dynamic");
}

#[test]
fn error_custom_has_the_custom_code_and_with_message_keeps_the_code() {
    let err = ValidationError::custom("Nope");
    assert_eq!(err.code, "custom");
    assert_eq!(err.message, "Nope");

    let err = err.with_message("Other");
    assert_eq!(err.code, "custom");
    assert_eq!(err.message, "Other");
}

#[test]
fn error_is_a_std_error() {
    let err: Box<dyn std::error::Error> = Box::new(ValidationError::custom("boxed"));
    assert_eq!(err.to_string(), "boxed");
}

// ==================== Validator value ====================

#[test]
fn validator_is_clone_send_sync_and_clones_share_the_check() {
    fn assert_send_sync<T: Send + Sync + Clone + 'static>() {}
    assert_send_sync::<Validator>();

    let v = Validator::min_length(2);
    let clone = v.clone();
    let handle = std::thread::spawn(move || clone.validate("a").is_err());
    assert!(handle.join().unwrap());
    assert!(v.validate("ab").is_ok());
}

#[test]
fn validator_new_reports_the_closures_error() {
    let v = Validator::new(|s| {
        if s == "x" {
            Err(ValidationError::new("no_x", "No x"))
        } else {
            Ok(())
        }
    });
    assert_eq!(v.validate("x"), Err(ValidationError::new("no_x", "No x")));
    assert_eq!(v.validate("y"), Ok(()));
}

#[test]
fn validator_debug_does_not_panic() {
    assert_eq!(format!("{:?}", Validator::required()), "Validator { .. }");
}

// ==================== required ====================

#[test]
fn required_fails_empty_and_whitespace_only() {
    let v = Validator::required();
    fails(&v, "required", &["", " ", "\t\n", "\u{3000}"]); // ideographic space is whitespace
    passes(&v, &["a", " a ", "가", "0"]);
    assert_eq!(
        v.validate("").unwrap_err().message,
        "This field is required"
    );
}

// ==================== lengths ====================

#[test]
fn min_length_counts_characters_at_the_boundary() {
    let v = Validator::min_length(3);
    fails(&v, "min_length", &["", "ab", "가나"]);
    passes(&v, &["abc", "가나다", "abcd"]);
    // "가나" is 6 bytes but 2 characters
    assert_eq!(
        v.validate("ab").unwrap_err().message,
        "Must be at least 3 characters"
    );
    passes(&Validator::min_length(0), &[""]);
}

#[test]
fn max_length_counts_characters_at_the_boundary() {
    let v = Validator::max_length(3);
    passes(&v, &["", "abc", "가나다"]); // "가나다" is 9 bytes
    fails(&v, "max_length", &["abcd", "가나다라"]);
    assert_eq!(
        v.validate("abcd").unwrap_err().message,
        "Must be at most 3 characters"
    );
    fails(&Validator::max_length(0), "max_length", &["a"]);
    passes(&Validator::max_length(0), &[""]);
}

#[test]
fn length_range_is_inclusive_at_both_ends() {
    let v = Validator::length_range(2, 4);
    fails(&v, "length_range", &["", "a", "가", "abcde", "가나다라마"]);
    passes(&v, &["ab", "가나", "abcd", "가나다라"]);
    assert_eq!(
        v.validate("a").unwrap_err().message,
        "Must be between 2 and 4 characters"
    );
}

#[test]
fn length_range_with_min_above_max_passes_nothing() {
    let v = Validator::length_range(3, 2);
    fails(&v, "length_range", &["", "ab", "abc"]);
}

// ==================== email ====================

#[test]
fn email_accepts_addresses_and_the_empty_value() {
    passes(
        &Validator::email(),
        &[
            "",
            "a@b.c",
            "test@example.com",
            "user.name@example.com",
            "user+tag@example.co.uk",
            "홍길동@예시.한국",
        ],
    );
}

#[test]
fn email_rejects_each_broken_part() {
    fails(
        &Validator::email(),
        "email",
        &[
            "invalid",
            "@example.com",
            "user@",
            "user@domain",
            "user@domain.",
            "a@b@c.com",
            "user @example.com",
            "user@exa mple.com",
            " ",
        ],
    );
}

#[test]
fn email_length_limits_are_in_bytes() {
    let v = Validator::email();
    let local64 = "a".repeat(64);
    let local65 = "a".repeat(65);
    passes(&v, &[&format!("{local64}@x.io")]);
    fails(&v, "email", &[&format!("{local65}@x.io")]);

    // 254 bytes in all passes, 255 fails
    let domain = format!("{}.io", "d".repeat(248));
    let ok = format!("ab@{domain}");
    assert_eq!(ok.len(), 254);
    passes(&v, &[&ok]);
    let too_long = format!("abc@{domain}");
    assert_eq!(too_long.len(), 255);
    assert_eq!(
        v.validate(&too_long).unwrap_err().message,
        "Invalid email: too long (max 254 characters)"
    );
}

// ==================== url ====================

#[test]
fn url_needs_an_http_scheme_and_a_dot() {
    let v = Validator::url();
    passes(
        &v,
        &[
            "",
            "http://example.com",
            "https://a.b/path?q=1",
            "https://예시.한국",
        ],
    );
    fails(
        &v,
        "url",
        &[
            "example.com",
            "ftp://example.com",
            "http://",
            "https://",
            "http://localhost",
        ],
    );
    assert_eq!(
        v.validate("ftp://x.y").unwrap_err().message,
        "URL must start with http:// or https://"
    );
    assert_eq!(
        v.validate("http://localhost").unwrap_err().message,
        "Invalid URL format"
    );
}

#[test]
fn url_table() {
    let v = Validator::url();
    passes(&v, VALID_URLS);
    for url in INVALID_URLS {
        let err = v.validate(url).unwrap_err();
        assert_eq!(err.code, "url", "{url:?}");
        assert_eq!(err.message, "Invalid URL format", "{url:?}");
    }
    for url in [" http://a.com", "http:/a.com", "http:a.com"] {
        let err = v.validate(url).unwrap_err();
        assert_eq!(err.code, "url", "{url:?}");
        assert_eq!(
            err.message, "URL must start with http:// or https://",
            "{url:?}"
        );
    }
}

// ==================== numbers ====================

#[test]
fn numeric_accepts_finite_numbers_only() {
    let v = Validator::numeric();
    passes(&v, &["", "0", "-5", "+5", "12.34", ".5", "1e3", "-0"]);
    fails(
        &v,
        "numeric",
        &[
            "NaN", "nan", "inf", "-inf", "infinity", "Infinity", "abc", " 5", "5 ", "1,000", "١٢",
            "1e999",
        ],
    );
}

#[test]
fn integer_accepts_i64_only() {
    let v = Validator::integer();
    passes(&v, &["", "0", "-456", "+7", "9223372036854775807"]);
    fails(
        &v,
        "integer",
        &["12.5", "1e3", "abc", " 1", "9223372036854775808", "NaN"],
    );
    assert_eq!(v.validate("x").unwrap_err().message, "Must be an integer");
}

#[test]
fn min_is_inclusive_and_reports_numeric_for_non_numbers() {
    let v = Validator::min(10.0);
    passes(&v, &["", "10", "10.0", "15"]);
    fails(&v, "min", &["9.999", "-10"]);
    fails(&v, "numeric", &["abc", "NaN", "inf", "-inf"]);
    assert_eq!(v.validate("5").unwrap_err().message, "Must be at least 10");
}

#[test]
fn max_is_inclusive_and_reports_numeric_for_non_numbers() {
    let v = Validator::max(100.0);
    passes(&v, &["", "100", "-5", "99.99"]);
    fails(&v, "max", &["100.01", "1e3"]);
    fails(&v, "numeric", &["abc", "NaN", "inf"]);
    assert_eq!(
        v.validate("150").unwrap_err().message,
        "Must be at most 100"
    );
}

#[test]
fn value_range_is_inclusive_at_both_ends() {
    let v = Validator::value_range(-1.5, 2.0);
    passes(&v, &["", "-1.5", "0", "2", "2.0"]);
    fails(&v, "value_range", &["-1.51", "2.0001"]);
    fails(&v, "numeric", &["x", "NaN", "-inf"]);
    assert_eq!(
        v.validate("3").unwrap_err().message,
        "Must be between -1.5 and 2"
    );
}

// ==================== character classes ====================

#[test]
fn alphanumeric_is_unicode_aware() {
    let v = Validator::alphanumeric();
    passes(&v, &["", "abc123", "가나다", "Ünïcödé", "홍길동42"]);
    fails(
        &v,
        "alphanumeric",
        &["abc-123", "abc 123", "a_b", "가 나", "😀"],
    );
}

#[test]
fn alphabetic_is_unicode_aware_and_rejects_digits() {
    let v = Validator::alphabetic();
    passes(&v, &["", "abc", "가나다", "Ünï"]);
    fails(&v, "alphabetic", &["abc1", "a b", "-"]);
}

#[test]
fn lowercase_and_uppercase_need_cased_letters() {
    let lower = Validator::lowercase();
    passes(&lower, &["", "abc", "ünï"]);
    fails(&lower, "lowercase", &["Abc", "abc1", "a b", "가"]);

    let upper = Validator::uppercase();
    passes(&upper, &["", "ABC", "ÜNÏ"]);
    fails(&upper, "uppercase", &["ABc", "ABC1", "A B", "가"]);
}

#[test]
fn no_whitespace_rejects_any_whitespace() {
    let v = Validator::no_whitespace();
    passes(&v, &["", "abc", "가나"]);
    fails(
        &v,
        "no_whitespace",
        &[" ", "a b", "a\tb", "a\n", "가\u{3000}나"],
    );
}

// ==================== text sets ====================

#[test]
fn contains_passes_empty_and_names_the_substring() {
    let v = Validator::contains("@");
    passes(&v, &["", "a@b", "@"]);
    fails(&v, "contains", &["ab", " "]);
    assert_eq!(v.validate("ab").unwrap_err().message, "Must contain '@'");

    passes(&Validator::contains("나"), &["가나다"]);
}

#[test]
fn one_of_matches_exactly() {
    let v = Validator::one_of(["red", "green", "파랑"]);
    passes(&v, &["", "red", "파랑"]);
    fails(&v, "one_of", &["Red", "red ", "blue"]);
    assert_eq!(
        v.validate("blue").unwrap_err().message,
        "Must be one of: red, green, 파랑"
    );

    let empty = Validator::one_of(Vec::<String>::new());
    passes(&empty, &[""]);
    fails(&empty, "one_of", &["x"]);
}

#[test]
fn not_one_of_rejects_exact_matches_including_empty() {
    let v = Validator::not_one_of(vec!["admin".to_string(), String::new()]);
    fails(&v, "not_one_of", &["admin", ""]);
    passes(&v, &["Admin", "admin2"]);
    passes(&Validator::not_one_of(["root"]), &[""]);
}

#[test]
fn equal_to_compares_exactly() {
    let v = Validator::equal_to("secret");
    passes(&v, &["secret"]);
    fails(&v, "equal_to", &["", "Secret", "secret "]);
    passes(&Validator::equal_to(""), &[""]);
}

#[test]
fn custom_reports_its_message_with_the_custom_code() {
    let v = Validator::custom(|s| s.starts_with("ok"), "Must start with ok");
    passes(&v, &["ok", "okay"]);
    let err = v.validate("no").unwrap_err();
    assert_eq!(err, ValidationError::new("custom", "Must start with ok"));
    // custom sees the empty value too
    fails(&v, "custom", &[""]);
}

// ==================== combinators ====================

#[test]
fn and_reports_the_first_failure_in_order() {
    let v = Validator::required().and(Validator::min_length(3));
    assert_eq!(code(&v, ""), Some("required".into()));
    assert_eq!(code(&v, "ab"), Some("min_length".into()));
    assert_eq!(code(&v, "abc"), None);

    let swapped = Validator::min_length(3).and(Validator::required());
    assert_eq!(code(&swapped, ""), Some("min_length".into()));
}

#[test]
fn or_passes_when_either_passes() {
    let v = Validator::email().or(Validator::url());
    passes(&v, &["a@b.c", "https://x.y"]);
    let err = v.validate("neither").unwrap_err();
    assert_eq!(err.code, "any_of");
    assert_eq!(err.message, "None of the conditions were met");
}

#[test]
fn not_inverts_and_reports_its_own_code() {
    let v = Validator::contains("admin").not("reserved", "No admin");
    passes(&v, &["user"]);
    // contains() passes the empty value, so its negation fails it
    fails(&v, "reserved", &[""]);
    assert_eq!(
        v.validate("superadmin").unwrap_err(),
        ValidationError::new("reserved", "No admin")
    );
}

#[test]
fn not_of_a_validator_that_passes_empty_fails_empty() {
    // equal_to("") passes only the empty value, so its negation fails only that
    let v = Validator::equal_to("").not("filled", "Fill it in");
    fails(&v, "filled", &[""]);
    passes(&v, &["a"]);
}

#[test]
fn all_of_reports_the_first_failure_and_passes_when_empty() {
    let v = Validator::all_of([
        Validator::required(),
        Validator::min_length(5),
        Validator::email(),
    ]);
    assert_eq!(code(&v, ""), Some("required".into()));
    assert_eq!(code(&v, "a@b"), Some("min_length".into()));
    assert_eq!(code(&v, "abcde"), Some("email".into()));
    assert_eq!(code(&v, "a@b.co"), None);

    passes(&Validator::all_of([]), &["", "anything"]);
}

#[test]
fn any_of_passes_on_any_and_an_empty_list_passes_nothing() {
    let v = Validator::any_of([Validator::integer(), Validator::one_of(["none"])]);
    passes(&v, &["5", "none", ""]);
    fails(&v, "any_of", &["five"]);

    fails(&Validator::any_of([]), "any_of", &["", "x"]);
}

#[test]
fn with_message_keeps_the_code() {
    let v = Validator::email()
        .or(Validator::url())
        .with_message("Enter an email or a link");
    let err = v.validate("x").unwrap_err();
    assert_eq!(err.code, "any_of");
    assert_eq!(err.message, "Enter an email or a link");
    passes(&v, &["a@b.c"]);
}

// ==================== pattern ====================

#[cfg(feature = "regex")]
mod pattern {
    use super::*;

    #[test]
    fn pattern_matches_a_real_regex() {
        let v = Validator::pattern(r"^\d{3}-\d{4}$");
        passes(&v, &["", "555-1234"]);
        fails(
            &v,
            "pattern",
            &["5551234", "555-12345", "abc-defg", " 555-1234"],
        );
        assert_eq!(
            v.validate("x").unwrap_err().message,
            r"Must match the pattern ^\d{3}-\d{4}$"
        );
    }

    #[test]
    fn pattern_is_not_anchored_unless_the_regex_is() {
        let v = Validator::pattern(r"\d");
        passes(&v, &["a1b"]);
        fails(&v, "pattern", &["abc"]);
    }

    #[test]
    fn pattern_is_unicode_aware() {
        let v = Validator::pattern(r"^\p{Hangul}+$");
        passes(&v, &["가나다"]);
        fails(&v, "pattern", &["abc", "가a"]);
    }

    #[test]
    fn an_invalid_pattern_fails_every_value_with_the_pattern_code() {
        let v = Validator::pattern("(");
        fails(&v, "pattern", &["", "anything", "("]);
        let message = v.validate("x").unwrap_err().message;
        assert!(
            message.starts_with("Invalid pattern \"(\": "),
            "message: {message}"
        );
    }
}

// ==================== parity with the deprecated form set ====================

/// The new email check is the form set's strict one
#[test]
#[allow(deprecated)]
fn email_matches_the_form_sets_strict_check() {
    use revue::patterns::form::Validators;
    let old = Validators::email();
    let new = Validator::email();
    let samples = [
        "",
        " ",
        "a@b.c",
        "test@example.com",
        "user+tag@example.co.uk",
        "invalid",
        "@example.com",
        "user@",
        "user@domain",
        "user@domain.",
        "a@b@c.com",
        "user @example.com",
        "홍길동@예시.한국",
        &format!("{}@x.io", "a".repeat(64)),
        &format!("{}@x.io", "a".repeat(65)),
        &format!("a@{}.io", "d".repeat(250)),
        &format!("a@{}.io", "d".repeat(260)),
    ];
    for s in samples {
        let old = old(s).map_err(|e| e.message);
        let new = new.validate(s).map_err(|e| e.message);
        assert_eq!(new, old, "{s:?}");
    }
}

/// The new alphanumeric check is the form set's Unicode-aware one
#[test]
#[allow(deprecated)]
fn alphanumeric_matches_the_form_sets_unicode_check() {
    use revue::patterns::form::Validators;
    let old = Validators::alphanumeric();
    let new = Validator::alphanumeric();
    for s in ["", "abc123", "가나다", "Ünï", "a-b", "a b", "_", "😀", "٣"] {
        assert_eq!(new.validate(s).is_ok(), old(s).is_ok(), "{s:?}");
    }
}
