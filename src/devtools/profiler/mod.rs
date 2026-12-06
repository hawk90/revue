//! Performance Profiler for DevTools
//!
//! Provides flamegraph visualization, timeline view, and render performance tracking.
//!
//! # Features
//!
//! | Feature | Description |
//! |---------|-------------|
//! | Flamegraph | Hierarchical render time visualization |
//! | Timeline | Frame-by-frame rendering timeline |
//! | Ranked View | Components sorted by render time |
//! | Render Counts | Track component render frequency |
//!
//! # Example
//!
//! ```rust
//! use revue::devtools::{Profiler, RenderEvent};
//! use std::time::Duration;
//!
//! let mut profiler = Profiler::new();
//! profiler.start_recording(); // opens the first frame
//!
//! // ... run your app; in each frame:
//! profiler.record_render(RenderEvent::new("Button", Duration::from_micros(150)));
//! profiler.end_frame();
//! profiler.start_frame(); // the next one
//! profiler.record_render(RenderEvent::new("Button", Duration::from_micros(90)));
//!
//! profiler.stop_recording();
//! assert_eq!(profiler.frame_count(), 2);
//! let slowest = profiler.stats_by_time();
//! assert_eq!(slowest[0].name, "Button");
//! ```

mod core;
mod types;

pub use core::Profiler;
pub use types::*;
