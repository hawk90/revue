//! Form widgets - Form and input validation components
//!
//! This module provides widgets and utilities for building forms with validation.
//!
//! # Widgets
//!
//! ## Form Widget
//!
//! [`Form`] renders the fields of a [`FormState`](crate::patterns::FormState) with their labels
//! and validation errors. It draws no submit button; the app calls [`Form::submit`]:
//!
//! ```
//! use revue::patterns::FormState;
//! use revue::widget::form_widget;
//!
//! let state = FormState::new()
//!     .field("name", |f| f.label("Name").placeholder("Kim"))
//!     .field("email", |f| f.label("Email").email())
//!     .build();
//!
//! let user = form_widget(state)
//!     .title("User Information")
//!     .submit_text("Save");
//! assert_eq!(user.get_title(), Some("User Information"));
//! ```
//!
//! ## Form Fields
//!
//! Individual input components:
//!
//! - [`form_field()`] - A field on its own: its name, placeholder and helper text, not its value
//! - [`password_input()`] - Password field with masking
//! - [`pin_input()`] - PIN/OTP code input
//! - [`masked_input()`] - Input whose characters are masked ([`MaskStyle`])
//! - [`credit_card_input()`] - Credit card number input that shows the last 4 digits
//!
//! ## Rich Text Editor
//!
//! Multi-line text editor with formatting support:
//!
//! ```
//! use revue::widget::{rich_text_editor, EditorViewMode};
//!
//! let editor = rich_text_editor()
//!     .content("# Notes\n\nWrite here.")
//!     .toolbar(true)
//!     .view_mode(EditorViewMode::Split);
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
//! Inputs that mask what is typed, for passwords and other sensitive data:
//!
//! ```
//! use revue::widget::{credit_card_input, masked_input, password_input, pin_input, MaskStyle};
//!
//! // Password field (every character shown as `●`)
//! let password = password_input("Password").label("Password");
//!
//! // 6-digit PIN shown as `*`
//! let pin = pin_input(6);
//! assert_eq!(pin.get_max_length(), 6);
//!
//! // Show the first 3 characters, mask the rest with `#`
//! let account = masked_input()
//!     .mask_style(MaskStyle::ShowFirst(3))
//!     .mask_char('#')
//!     .label("Account");
//!
//! // Credit card: the last 4 digits stay visible
//! let card = credit_card_input().label("Card Number");
//! assert_eq!(card.get_mask_style(), MaskStyle::ShowLast(4));
//! ```
//!
//! # Input Types
//!
//! [`form_field()`] takes an [`InputType`]:
//!
//! ```
//! use revue::widget::{form_field, InputType};
//!
//! let email = form_field("email").input_type(InputType::Email);
//! let password = form_field("password").input_type(InputType::Password);
//! let age = form_field("age").input_type(InputType::Number);
//! assert_eq!(email.get_input_type(), InputType::Email);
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
