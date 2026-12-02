//! Form widgets - Form and input validation components
//!
//! This module provides widgets and utilities for building forms with validation.
//!
//! # Widgets
//!
//! ## Form Widget
//!
//! A container for organizing input fields with a label and displaying validation errors.
//!
//! ```rust,ignore
//! use revue::prelude::*;
//!
//! let form = form()
//!     .label("User Information")
//!     .child(input().placeholder("Name"))
//!     .child(input().placeholder("Email"))
//!     .child(button("Submit"));
//! ```
//!
//! ## Form Fields
//!
//! Individual input components with validation support:
//!
//! - [`form_field()`] - Labeled form field with error display
//! - [`password_input()`] - Password field with masking
//! - [`pin_input()`] - PIN/OTP code input
//! - [`masked_input()`] - Custom masked input (e.g., phone, SSN)
//! - [`credit_card_input()`] - Credit card number input with formatting
//!
//! ## Rich Text Editor
//!
//! Multi-line text editor with formatting support:
//!
//! ```rust,ignore
//! use revue::prelude::*;
//!
//! let editor = rich_text_editor()
//!     .placeholder("Enter content...")
//!     .toolbar(true)
//!     .min_height(10);
//! ```
//!
//! # Validation
//!
//! Validators live on the [`FormState`](crate::patterns::FormState) the form renders: the field
//! builder has built-ins (`required`, `email`, `min_length`, …) and takes any
//! [`Validator`](crate::validation::Validator) with `rule`:
//!
//! ```
//! use revue::patterns::FormState;
//! use revue::validation::Validator;
//! use revue::widget::{ErrorDisplayStyle, Form};
//!
//! let state = FormState::new()
//!     .field("email", |f| f.label("Email").required().email())
//!     .field("password", |f| f.password().required().min_length(8))
//!     .field("age", |f| f.rule(Validator::integer().and(Validator::min(18.0))))
//!     .build();
//!
//! // Show errors below each field
//! let signup = Form::new(state.clone()).error_style(ErrorDisplayStyle::Inline);
//!
//! state.set_value("age", "17");
//! assert!(!signup.is_valid());
//! ```
//!
//! # Masked Input
//!
//! Create inputs with automatic character masking for sensitive data:
//!
//! ```rust,ignore
//! use revue::prelude::*;
//!
//! // Password field (default masking)
//! password_input()
//!     .label("Password")
//!     .mask('*')
//!
//! // PIN input
//! pin_input()
//!     .length(6)
//!     .mask('●')
//!
//! // Custom masked input (e.g., phone number)
//! masked_input("(___) ___-____")
//!     .mask_char('_')
//!     .label("Phone Number")
//!
//! // Credit card with automatic formatting
//! credit_card_input()
//!     .label("Card Number")
//! ```
//!
//! # Input Types
//!
//! Form fields support various input types:
//!
//! ```rust,ignore
//! use revue::widget::form_field;
//! use revue::widget::form::InputType;
//!
//! form_field("Email")
//!     .input_type(InputType::Email)
//!
//! form_field("Password")
//!     .input_type(InputType::Password)
//!
//! form_field("Number")
//!     .input_type(InputType::Number)
//!
//! form_field("Phone")
//!     .input_type(InputType::Tel)
//! ```
//!
//! # Form State Management
//!
//! Combine form fields with the [`FormState`](crate::patterns::FormState) pattern
//! for complete form management:
//!
//! ```
//! use revue::patterns::FormState;
//! use revue::validation::Validator;
//!
//! let form = FormState::new()
//!     .field("name", |f| f.required().rule(Validator::min_length(2)))
//!     .field("email", |f| f.rule(Validator::email()))
//!     .build();
//!
//! form.set_value("name", "Kim");
//! form.set_value("email", "kim@example.com");
//!
//! // Validate all fields
//! if form.submit() {
//!     let data = form.values();
//!     assert_eq!(data["name"], "Kim");
//!     // Submit form...
//! }
//! ```

#[allow(clippy::module_inception)]
pub mod form;
pub mod masked_input;
pub mod rich_text_editor;

// Re-exports for convenience
pub use form::{form, form_field, ErrorDisplayStyle, Form, FormField, FormFieldWidget, InputType};
pub use masked_input::{
    credit_card_input, masked_input, password_input, pin_input, MaskStyle, MaskedInput,
    ValidationState,
};
pub use rich_text_editor::{
    rich_text_editor, Block, BlockType, EditorViewMode, FormattedSpan, ImageRef,
    Link as MarkdownLink, RichTextEditor, TextFormat, ToolbarAction,
};
