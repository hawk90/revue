//! Display widgets - Visual presentation components
//!
//! This module provides widgets for displaying information with visual emphasis,
//! loading states, status indicators, and formatted text presentation.
//!
//! # Widget Categories
//!
//! ## Text Display
//!
//! | Widget | Description | Constructor |
//! |--------|-------------|-------------|
//! | [`Text`] | Styled text | `text()` |
//! | [`RichText`] | Markup-styled text | [`rich_text()`], [`markup()`] |
//! | [`BigText`] | Large heading text | [`h1()`], [`h2()`], [`h3()`], [`bigtext()`] |
//!
//! ## Loading & Status
//!
//! | Widget | Description | Constructor |
//! |--------|-------------|-------------|
//! | [`Spinner`] | Loading indicator | [`spinner()`] |
//! | [`Progress`] | Progress bar | [`progress()`] |
//! | [`Skeleton`] | Loading placeholder | [`skeleton()`] |
//! | [`StatusIndicator`] | Online/offline status | [`online()`], [`offline()`] |
//! | [`Gauge`] | Gauge/meter display | [`gauge()`], [`percentage()`] |
//!
//! ## Labels & Tags
//!
//! | Widget | Description | Constructor |
//! |--------|-------------|-------------|
//! | [`Badge`] | Status badge | [`badge()`], [`dot_badge()`] |
//! | [`Tag`] | Label tag/chip | [`tag()`], [`chip()`] |
//! | [`Avatar`] | User avatar | [`avatar()`], [`avatar_icon()`] |
//!
//! ## Special Display
//!
//! | Widget | Description | Constructor |
//! |--------|-------------|-------------|
//! | [`EmptyState`] | No-data placeholder | [`empty_state()`], [`no_results()`] |
//! | [`Divider`] | Horizontal/vertical divider | [`divider()`], [`vdivider()`] |
//! | [`GradientBox`] | Animated gradient background | [`gradient_box()`] |
//! | [`RichLog`] | Rich log viewer | [`richlog()`] |
//! | [`Digits`] | Digital clock/timer display | [`digits()`], [`clock()`], [`timer()`] |
//!
//! # Quick Start
//!
//! ## Text Display
//!
//! ```rust
//! use revue::prelude::*;
//!
//! let title = text("Hello, World!")
//!     .bold()
//!     .fg(Color::CYAN);
//!
//! // Inline styles use bracket markup
//! let body = RichText::markup("This is [bold]bold[/] and this is [italic]italic[/]");
//! assert_eq!(body.width(), "This is bold and this is italic".len());
//! # let _ = title;
//! ```
//!
//! ## Progress Bar
//!
//! ```rust
//! use revue::prelude::*;
//!
//! let bar = progress(0.5) // 0.0 to 1.0
//!     .style(ProgressStyle::Block);
//! assert_eq!(bar.value(), 0.5);
//!
//! // It fills the width it is given
//! let mut buffer = Buffer::new(20, 1);
//! bar.render(&mut RenderContext::new(&mut buffer, Rect::new(0, 0, 20, 1)));
//! let line: String = (0..20).map(|x| buffer.get(x, 0).unwrap().symbol).collect();
//! assert_eq!(line, "██████████░░░░░░░░░░");
//! ```
//!
//! ## Spinner
//!
//! ```rust
//! use revue::prelude::*;
//!
//! let loading = spinner()
//!     .style(SpinnerStyle::Dots)
//!     .label("Loading...");
//!
//! let mut buffer = Buffer::new(12, 1);
//! loading.render(&mut RenderContext::new(&mut buffer, Rect::new(0, 0, 12, 1)));
//! let line: String = (0..12).map(|x| buffer.get(x, 0).unwrap().symbol).collect();
//! assert_eq!(line, "⠋ Loading...");
//! ```
//!
//! ## Badge & Tag
//!
//! ```rust
//! use revue::prelude::*;
//!
//! let new = badge("New")
//!     .variant(BadgeVariant::Primary);
//!
//! let rust = tag("Rust")
//!     .style(TagStyle::Outlined);
//!
//! let mut buffer = Buffer::new(6, 1);
//! rust.render(&mut RenderContext::new(&mut buffer, Rect::new(0, 0, 6, 1)));
//! let line: String = (0..6).map(|x| buffer.get(x, 0).unwrap().symbol).collect();
//! assert_eq!(line, "⟨Rust⟩");
//! # let _ = new;
//! ```
//!
//! ## Empty State
//!
//! ```rust
//! use revue::prelude::*;
//!
//! let files = empty_state("No files found")
//!     .custom_icon('📂')
//!     .description("Try adjusting your search");
//! // Icon, blank row, title, description
//! assert_eq!(files.height(), 4);
//! ```

pub mod avatar;
pub mod badge;
pub mod bigtext;
pub mod digits;
pub mod divider;
pub mod empty_state;
pub mod gauge;
pub mod gradient_box;
pub mod progress;
pub mod richlog;
pub mod richtext;
pub mod skeleton;
pub mod spinner;
pub mod status_indicator;
pub mod tag;
pub mod text;

// Re-exports for convenience
// Some functions are exported for public API but may not be used internally
#[allow(unused_imports)]
pub use digits::{clock, digits, timer, DigitStyle, Digits};

pub use avatar::{avatar, avatar_icon, Avatar, AvatarShape, AvatarSize};
pub use badge::{badge, dot_badge, Badge, BadgeShape, BadgeVariant};
pub use bigtext::{bigtext, h1, h2, h3, BigText};
pub use divider::{divider, vdivider, Divider, DividerStyle, Orientation};
pub use empty_state::{
    empty_error, empty_state, first_use, no_results, EmptyState, EmptyStateType, EmptyStateVariant,
};
pub use gauge::{battery, gauge, percentage, Gauge, GaugeStyle, LabelPosition};
pub use gradient_box::{gradient_box, GradientBox};
pub use progress::{progress, Progress, ProgressStyle};
pub use richlog::{log_entry, richlog, LogEntry, LogFormat, LogLevel, RichLog};
pub use richtext::{markup, rich_text, span, style, RichText, Span, Style};
pub use skeleton::{
    skeleton, skeleton_avatar, skeleton_paragraph, skeleton_text, Skeleton, SkeletonShape,
};
pub use spinner::{spinner, Spinner, SpinnerStyle};
pub use status_indicator::{
    away_indicator, busy_indicator, offline, online, status_indicator, Status, StatusIndicator,
    StatusSize, StatusStyle,
};
pub use tag::{chip, tag, Tag, TagStyle};
pub use text::{Alignment, Text};
