//! FormFieldBuilder::rule and the Validator -> ValidatorFn conversion

use crate::patterns::form::{FormField, FormState, ValidatorFn};
use crate::validation::{ValidationError, Validator};

#[test]
fn rule_reports_the_validators_message() {
    let form = FormState::new()
        .field("name", |f| f.rule(Validator::length_range(2, 4)))
        .build();

    form.set_value("name", "a");
    assert_eq!(
        form.errors(),
        vec![(
            "name".to_string(),
            "Must be between 2 and 4 characters".to_string()
        )]
    );

    form.set_value("name", "가나");
    assert!(form.is_valid());
    assert_eq!(form.errors(), vec![]);

    form.set_value("name", "가나다라마");
    assert!(!form.is_valid());
}

#[test]
fn rule_runs_after_required_and_next_to_validator() {
    let field = FormField::text()
        .rule(Validator::email())
        .required()
        .validator(Box::new(|v: &str| {
            if v.ends_with(".org") {
                Err(crate::patterns::form::ValidationError::new("No .org"))
            } else {
                Ok(())
            }
        }))
        .build();

    field.set_value("");
    // required() goes first; email() passes the empty value
    assert_eq!(
        field
            .errors()
            .iter()
            .map(|e| e.to_string())
            .collect::<Vec<_>>(),
        vec!["This field is required"]
    );

    field.set_value("bad");
    assert_eq!(
        field.first_error().as_deref(),
        Some("Invalid email: must contain exactly one '@'")
    );

    field.set_value("a@b.org");
    assert_eq!(field.first_error().as_deref(), Some("No .org"));

    field.set_value("a@b.com");
    assert!(field.is_valid());
}

#[test]
fn rule_keeps_combinator_order() {
    let field = FormField::text()
        .rule(Validator::integer().and(Validator::min(18.0)))
        .build();
    field.set_value("x");
    assert_eq!(field.first_error().as_deref(), Some("Must be an integer"));
    field.set_value("17");
    assert_eq!(field.first_error().as_deref(), Some("Must be at least 18"));
    field.set_value("18");
    assert!(field.is_valid());
}

#[test]
fn rule_works_with_matches() {
    let form = FormState::new()
        .field("password", |f| f.rule(Validator::min_length(4)))
        .field("confirm", |f| {
            f.matches("password").rule(Validator::required())
        })
        .build();
    form.set_value("password", "abcd");
    form.set_value("confirm", "abce");
    assert_eq!(
        form.get("confirm").unwrap().first_error().as_deref(),
        Some("Fields do not match")
    );
    form.set_value("confirm", "abcd");
    assert!(form.is_valid());
}

#[test]
fn validator_converts_into_a_validator_fn_with_its_message() {
    let f: ValidatorFn =
        Validator::new(|_| Err(ValidationError::new("code", "the message"))).into();
    assert_eq!(f("x").unwrap_err().message, "the message");

    let f: ValidatorFn = Validator::required().into();
    assert!(f("x").is_ok());
    assert_eq!(f(" ").unwrap_err().message, "This field is required");
}

#[test]
fn form_error_displays_its_message() {
    let err = crate::patterns::form::ValidationError::new("shown");
    assert_eq!(err.to_string(), "shown");
    assert_eq!(format!("{err}"), "shown");
}
