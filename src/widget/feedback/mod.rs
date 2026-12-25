//! Feedback widgets - User feedback and notification components
//!
//! This module provides widgets for providing feedback to users through
//! modals, notifications, alerts, tooltips, and other feedback mechanisms.
//!
//! # Widget Categories
//!
//! ## Modal & Dialog
//!
//! | Widget | Description | Constructor |
//! |--------|-------------|-------------|
//! | [`Modal`] | Modal dialog overlay | [`modal()`] |
//!
//! ## Notifications
//!
//! | Widget | Description | Constructor |
//! |--------|-------------|-------------|
//! | [`Toast`] | Temporary notification popup | [`toast()`] |
//! | [`ToastQueue`] | Multiple toasts with queue | [`toast_queue()`] |
//! | [`NotificationCenter`] | Notification center | [`notification_center()`] |
//!
//! ## Alerts & Messages
//!
//! | Widget | Description | Constructor |
//! |--------|-------------|-------------|
//! | [`Alert`] | Alert box with levels | [`alert()`], [`error_alert()`] |
//!
//! ## Contextual Help
//!
//! | Widget | Description | Constructor |
//! |--------|-------------|-------------|
//! | [`Tooltip`] | Help text at an anchor point | [`tooltip()`] |
//! | [`Popover`] | Anchor-positioned overlay | [`popover()`] |
//! | [`ContextMenu`] | Right-click menu | [`context_menu()`] |
//!
//! ## Status
//!
//! | Widget | Description | Constructor |
//! |--------|-------------|-------------|
//! | [`StatusBar`] | Application status bar | [`statusbar()`], [`header()`], [`footer()`] |
//! | [`KeyHint`] | Keyboard shortcut hint | [`key_hint()`] |
//!
//! # Quick Start
//!
//! ## Toast Notification
//!
//! ```rust
//! use revue::prelude::*;
//! use revue::widget::{ToastPosition, ToastQueue};
//!
//! // One toast
//! let note = toast("Operation completed successfully!")
//!     .level(ToastLevel::Success)
//!     .position(ToastPosition::TopRight);
//!
//! // Toasts that expire: a queue shows each for its duration
//! let mut queue = ToastQueue::new().default_duration(std::time::Duration::from_secs(3));
//! queue.success("Operation completed successfully!");
//! queue.tick();
//! assert_eq!(queue.visible_count(), 1);
//! ```
//!
//! ## Modal Dialog
//!
//! ```rust
//! use revue::prelude::*;
//!
//! let mut dialog = modal()
//!     .title("Confirm Action")
//!     .content("Are you sure you want to proceed?")
//!     .yes_no();
//! dialog.show();
//!
//! // The app reads which button was chosen from the keys it passes on
//! dialog.handle_key(&Key::Right);
//! match dialog.handle_key(&Key::Enter) {
//!     Some(0) => println!("Confirmed"),
//!     Some(_) => println!("Cancelled"),
//!     None => {}
//! }
//! # assert_eq!(dialog.selected_button(), 1);
//! ```
//!
//! ## Alert
//!
//! ```rust
//! use revue::widget::{alert, AlertLevel};
//!
//! let warning = alert("This action cannot be undone")
//!     .level(AlertLevel::Warning)
//!     .title("Warning");
//! ```
//!
//! ## Tooltip
//!
//! ```rust
//! use revue::widget::{tooltip, TooltipPosition};
//!
//! let tip = tooltip("Hover for more information")
//!     .position(TooltipPosition::Top);
//! assert_eq!(tip.get_position(), TooltipPosition::Top);
//! ```
//!
//! ## Status Bar
//!
//! ```rust
//! use revue::widget::{status_section, statusbar};
//!
//! let bar = statusbar()
//!     .left(status_section("Normal").bold())
//!     .center(status_section("main.rs"))
//!     .key("^Q", "Quit");
//! assert_eq!(bar.get_left().len(), 1);
//! assert_eq!(bar.get_key_hints().len(), 1);
//! ```

pub mod alert;
pub mod error_boundary;
pub mod menu;
pub mod modal;
pub mod notification;
pub mod popover;
pub mod statusbar;
pub mod toast;
pub mod toast_queue;
pub mod tooltip;

// Re-exports for convenience
pub use alert::{
    alert, error_alert, info_alert, success_alert, warning_alert, Alert, AlertLevel, AlertVariant,
};
pub use error_boundary::{error_boundary, ErrorBoundary};
pub use menu::{context_menu, menu, menu_bar, menu_item, ContextMenu, Menu, MenuBar, MenuItem};
pub use modal::{modal, Modal, ModalButton, ModalButtonStyle};
pub use notification::{
    notification_center, Notification, NotificationCenter, NotificationLevel, NotificationPosition,
};
pub use popover::{popover, Popover, PopoverArrow, PopoverPosition, PopoverStyle, PopoverTrigger};
#[allow(deprecated)]
pub use statusbar::SectionAlign;
pub use statusbar::{
    footer, header, key_hint, section as status_section, statusbar, KeyHint, StatusBar,
    StatusBarPosition, StatusSection,
};
pub use toast::{toast, Toast, ToastLevel, ToastPosition};
pub use toast_queue::{toast_queue, StackDirection, ToastEntry, ToastPriority, ToastQueue};
pub use tooltip::{tooltip, Tooltip, TooltipArrow, TooltipPosition, TooltipStyle};
