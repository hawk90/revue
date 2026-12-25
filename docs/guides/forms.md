# Forms Guide

Patterns for larger forms built on `FormState`. For the basics - fields,
validators, focus, submitting and rendering - start with the
[Forms Tutorial](../tutorials/06-forms.md).

## Multi-Step Forms

For complex forms, break them into steps:

```rust
use revue::prelude::*;
use revue::patterns::form::FormState;
use std::collections::HashMap;

struct MultiStepForm {
    step: usize,
    personal: FormState,
    address: FormState,
    confirmation: FormState,
}

impl MultiStepForm {
    fn new() -> Self {
        let personal = FormState::new()
            .field("name", |f| f.label("Name").required().min_length(2))
            .field("email", |f| f.email().label("Email").required())
            .build();

        let address = FormState::new()
            .field("street", |f| f.label("Street").required())
            .field("city", |f| f.label("City").required())
            .field("zip", |f| f.label("ZIP Code").required().integer())
            .build();

        let confirmation = FormState::new()
            .field("confirmed", |f| f.label("I confirm the information is correct"))
            .build();

        Self {
            step: 0,
            personal,
            address,
            confirmation,
        }
    }

    fn next_step(&mut self) -> bool {
        match self.step {
            0 if self.personal.is_valid() => {
                self.step = 1;
                true
            }
            1 if self.address.is_valid() => {
                self.step = 2;
                true
            }
            2 if self.confirmation.value("confirmed").as_deref() == Some("true") => {
                // Submit form
                true
            }
            _ => false,
        }
    }

    fn prev_step(&mut self) {
        if self.step > 0 {
            self.step -= 1;
        }
    }

    fn current_form(&mut self) -> &mut FormState {
        match self.step {
            0 => &mut self.personal,
            1 => &mut self.address,
            _ => &mut self.confirmation,
        }
    }

    fn all_values(&self) -> HashMap<String, String> {
        let mut values = HashMap::new();
        values.extend(self.personal.values());
        values.extend(self.address.values());
        values.extend(self.confirmation.values());
        values
    }
}
```

## Dynamic Fields

A `FormState` has a fixed set of fields. To add or remove one, build the form
again from your own data. A field does not give its validators back, so declare
them again too:

```rust
use revue::prelude::*;
use revue::patterns::form::FormState;
use std::collections::HashMap;

struct DynamicForm {
    form: FormState,
    items: usize,
}

impl DynamicForm {
    fn new() -> Self {
        Self { form: Self::build(0, &HashMap::new()), items: 0 }
    }

    /// Build the form with `items` item fields, keeping the values typed so far
    fn build(items: usize, values: &HashMap<String, String>) -> FormState {
        let value = |name: &str| values.get(name).cloned().unwrap_or_default();

        let mut builder = FormState::new().field("title", |f| f
            .label("Title")
            .required()
            .initial_value(value("title")));
        for i in 1..=items {
            let name = format!("item_{i}");
            builder = builder.field(&name, |f| f
                .label(format!("Item {i}"))
                .initial_value(value(&name)));
        }
        builder.build()
    }

    fn add_field(&mut self) {
        self.items += 1;
        self.form = Self::build(self.items, &self.form.values());
    }

    fn remove_field(&mut self) {
        self.items = self.items.saturating_sub(1);
        self.form = Self::build(self.items, &self.form.values());
    }
}
```

The new form starts untouched and without focus, and `reset()` now goes back to
the kept values.

## Conditional Validation

Validate a field based on other state. Errors are a computed value, so a
validator that reads a `Signal` runs again when that signal changes:

```rust
use revue::prelude::*;
use revue::patterns::form::FormState;
use revue::validation::{ValidationError, Validator};

let needs_shipping = signal(false);

let form = FormState::new()
    .field("address", |f| {
        let needs_shipping = needs_shipping.clone();
        f.label("Shipping Address")
            .rule(Validator::new(move |value| {
                if needs_shipping.get() && value.is_empty() {
                    Err(ValidationError::new(
                        "required",
                        "Address required when shipping is enabled",
                    ))
                } else {
                    Ok(())
                }
            }))
    })
    .build();

assert!(form.is_valid());
needs_shipping.set(true);
assert!(!form.is_valid());
```

## Styling a Form

Give the widgets of the form classes, such as
`Border::single().class("form-field")` and
`Text::new(error.message).class("form-error")`, and style them in the app's
stylesheet:

```css
.form-field {
    border: rounded gray;
    margin: 1 0;
}

.form-error {
    color: red;
    margin-left: 2;
}
```

`:focus` does not follow `form.focus(..)`, which is the form's own focus. Add a
class to the focused field instead. For editing the stylesheet while the app
runs, see [App Builder › hot_reload](app-builder.md#hot_reloadenabled).

## Form Sections

Group related fields together:

```rust
use revue::prelude::*;
use revue::patterns::form::FormState;
use revue::validation::Validator;
use std::collections::HashMap;

struct SectionedForm {
    personal: FormState,
    contact: FormState,
    preferences: FormState,
}

impl SectionedForm {
    fn new() -> Self {
        Self {
            personal: FormState::new()
                .field("first_name", |f| f.label("First Name").required())
                .field("last_name", |f| f.label("Last Name").required())
                .field("dob", |f| f.label("Date of Birth"))
                .build(),
            contact: FormState::new()
                .field("email", |f| f.email().label("Email").required())
                .field("phone", |f| f.label("Phone").rule(Validator::integer()))
                .build(),
            preferences: FormState::new()
                .field("newsletter", |f| f.label("Subscribe to newsletter"))
                .field("notifications", |f| f.label("Enable notifications"))
                .build(),
        }
    }

    fn is_valid(&self) -> bool {
        self.personal.is_valid() && self.contact.is_valid()
    }

    fn all_values(&self) -> HashMap<String, String> {
        let mut values = HashMap::new();
        values.extend(self.personal.values());
        values.extend(self.contact.values());
        values.extend(self.preferences.values());
        values
    }
}
```

## Performance Tips for Large Forms

For forms with many fields:

```rust
// 1. Lazy validation - only validate visible fields
impl LargeForm {
    fn validate_current_step(&self) -> bool {
        match self.current_step {
            0 => self.step1.is_valid(),
            1 => self.step2.is_valid(),
            _ => true,
        }
    }
}

// 2. Set several fields, then redraw once: `set_value` does not redraw, and
// errors are computed only when they are read
impl LargeForm {
    fn update_multiple_fields(&mut self) {
        let updates = vec![
            ("field1", "value1"),
            ("field2", "value2"),
            ("field3", "value3"),
        ];

        for (field, value) in updates {
            self.form.set_value(field, value);
        }
        // Return `true` from the event handler for the one redraw
    }
}

// 3. Use iterators for rendering many fields
impl View for LargeForm {
    fn render(&self, ctx: &mut RenderContext) {
        let mut form_view = vstack().gap(1);
        for name in self.form.field_names() {
            // Render each field
            form_view = form_view.child(self.render_field(name));
        }
        form_view.render(ctx);
    }
}
```

## Form with DevTools Integration

revue binds no key to the devtools panel: the form keeps a
`revue::devtools::DevTools`, picks the key that toggles it, and renders it over
the view after drawing (`devtools.render(buffer, area)`; see the
`revue::devtools` module docs):

```rust
use revue::devtools::DevTools;
use revue::prelude::*;

impl MyForm {
    fn handle_key(&mut self, key: &Key) -> bool {
        match key {
            // The app chooses the key; F12 is only an example
            Key::F(12) => {
                self.devtools.toggle();
                true
            }
            _ => self.form_handle_key(key),
        }
    }
}
```
