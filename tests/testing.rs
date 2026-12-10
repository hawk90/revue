//! Tests for `revue::testing`

#[path = "support/alloc_cap.rs"]
mod alloc_cap;

#[cfg(feature = "async")]
#[path = "testing/async_pilot.rs"]
mod async_pilot;

#[path = "testing/ci_report.rs"]
mod ci_report;

#[path = "testing/headless.rs"]
mod headless;

#[path = "testing/pipeline.rs"]
mod pipeline;

#[path = "testing/trust.rs"]
mod trust;

#[path = "testing/wide_text.rs"]
mod wide_text;
