//! Input widgets - User input components
//!
//! This module provides widgets for collecting user input through various mechanisms.
//! Input widgets handle text entry, selection, toggles, and specialized input patterns.
//!
//! # Widget Categories
//!
//! ## Text Input
//!
//! | Widget | Description | Constructor |
//! |--------|-------------|-------------|
//! | [`Input`] | Single-line text input | [`input()`] |
//! | [`TextArea`] | Multi-line text input | [`textarea()`] |
//! | [`SearchBar`] | Search input that parses a query | [`search_bar()`] |
//!
//! ## Buttons & Toggles
//!
//! | Widget | Description | Constructor |
//! |--------|-------------|-------------|
//! | [`Button`] | Clickable button | [`button()`] |
//! | [`Switch`] | On/off toggle switch | [`switch()`], [`toggle()`] |
//! | [`Checkbox`] | Checkbox for binary choice | [`checkbox()`] |
//! | [`RadioGroup`] | Exclusive radio buttons | [`radio_group()`] |
//!
//! ## Selection
//!
//! | Widget | Description | Constructor |
//! |--------|-------------|-------------|
//! | [`Select`] | Dropdown selection | [`select()`] |
//! | [`Combobox`] | Editable dropdown | [`combobox()`] |
//! | [`SelectionList`] | Select from list | [`selection_list()`] |
//! | [`Autocomplete`] | Text with suggestions | [`autocomplete()`] |
//!
//! ## Numeric Input
//!
//! | Widget | Description | Constructor |
//! |--------|-------------|-------------|
//! | [`NumberInput`] | Numeric text input | [`number_input()`] |
//! | [`Slider`] | Range slider | [`slider()`] |
//! | [`Stepper`] | Progress through the steps of a process | [`stepper()`] |
//! | [`Rating`] | Star rating widget | [`rating()`] |
//!
//! ## Specialized Input
//!
//! | Widget | Description | Constructor |
//! |--------|-------------|-------------|
//! | [`ColorPicker`] | Color selection | [`color_picker()`] |
//! | `slider_range()` | One-handle slider with a min and max | See function |
//!
//! # Quick Start
//!
//! ## Text Input
//!
//! ```rust
//! use revue::prelude::*;
//!
//! let name = input()
//!     .placeholder("Enter your name...")
//!     .value("Default text");
//! assert_eq!(name.get_value(), "Default text");
//! ```
//!
//! ## Button
//!
//! A button does not take a callback: [`Button::handle_key`] (or
//! `handle_mouse`) returns `true` when it was clicked, and the app acts on it.
//!
//! ```rust
//! use revue::prelude::*;
//!
//! let mut ok = button("Click Me")
//!     .variant(ButtonVariant::Primary);
//!
//! if ok.handle_key(&Key::Enter) {
//!     println!("Clicked!");
//! }
//! # assert!(ok.handle_key(&Key::Char(' ')));
//! ```
//!
//! ## Checkbox
//!
//! ```rust
//! use revue::prelude::*;
//!
//! let mut remember = checkbox("Remember me")
//!     .checked(true);
//!
//! // Enter or Space toggles it; `handle_key` says whether it changed
//! if remember.handle_key(&Key::Char(' ')) {
//!     println!("Checked: {}", remember.is_checked());
//! }
//! assert!(!remember.is_checked());
//! ```
//!
//! ## Slider
//!
//! ```rust
//! use revue::prelude::*;
//! use revue::widget::slider;
//!
//! let mut volume = slider()
//!     .range(0.0, 100.0)
//!     .step(5.0)
//!     .value(50.0)
//!     .focused(true);
//!
//! // Right (or `l`) moves one step
//! volume.handle_key(&Key::Right);
//! assert_eq!(volume.get_value(), 55.0);
//! ```
//!
//! ## Select
//!
//! ```rust
//! use revue::prelude::*;
//!
//! let choice = select()
//!     .options(vec!["Option 1", "Option 2", "Option 3"])
//!     .selected(0);
//! assert_eq!(choice.value(), Some("Option 1"));
//! ```

pub mod autocomplete;
pub mod button;
pub mod checkbox;
pub mod color_picker;
pub mod combobox;
pub mod dropdown;
pub mod input;
pub mod number_input;
pub mod radio;
pub mod rating;
pub mod search_bar;
pub mod select;
pub mod selection_list;
pub mod slider;
pub mod stepper;
pub mod switch;
pub mod textarea;

// Re-exports for convenience
pub use autocomplete::{autocomplete, Autocomplete, Suggestion};
pub use button::{button, Button, ButtonVariant};
pub use checkbox::{checkbox, Checkbox, CheckboxStyle};
pub use color_picker::{color_picker, ColorPalette, ColorPicker, ColorPickerMode};
pub use combobox::{combobox, ComboOption, Combobox};
pub use input::{input, Input};
pub use number_input::{
    currency_input, integer_input, number_input, percentage_input, NumberInput,
};
pub use radio::{radio_group, RadioGroup, RadioLayout, RadioStyle};
pub use rating::{rating, Rating, RatingSize, RatingStyle};
pub use search_bar::{search_bar, SearchBar};
pub use select::{select, Select};
pub use selection_list::{
    selection_item, selection_list, SelectionItem, SelectionList, SelectionStyle,
};
pub use slider::{
    percentage_slider, slider, slider_range, volume_slider, Slider, SliderOrientation, SliderStyle,
};
pub use stepper::{step, stepper, Step, StepStatus, Stepper, StepperOrientation, StepperStyle};
pub use switch::{switch, toggle, Switch, SwitchStyle};
pub use textarea::{textarea, TextArea};
