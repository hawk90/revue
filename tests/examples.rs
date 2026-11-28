//! Every example, run headless at 80x24 with a scripted key sequence and a
//! fixed clock: it must not panic or fail, its first frame must not be blank,
//! and its first and last frames are snapshots (#1165)
//!
//! Each example's `main` runs as it is, through
//! [`HeadlessRun`](revue::testing::HeadlessRun). Not run here:
//! `http_client` (it reads the network).

#[path = "support/alloc_cap.rs"]
mod alloc_cap;

#[path = "examples/run.rs"]
mod run;

#[path = "../examples/alert.rs"]
mod alert;
#[path = "../examples/animations.rs"]
mod animations;
#[path = "../examples/benchmark_rendering.rs"]
mod benchmark_rendering;
#[path = "../examples/callout.rs"]
mod callout;
#[path = "../examples/card.rs"]
mod card;
#[path = "../examples/chat.rs"]
mod chat;
#[path = "../examples/counter.rs"]
mod counter;
#[path = "../examples/css_features.rs"]
mod css_features;
#[path = "../examples/dashboard.rs"]
mod dashboard;
#[path = "../examples/data_explorer.rs"]
mod data_explorer;
#[path = "../examples/datetime_picker.rs"]
mod datetime_picker;
#[path = "../examples/demo.rs"]
mod demo;
#[path = "../examples/drag_drop.rs"]
mod drag_drop;
#[path = "../examples/form_validation.rs"]
mod form_validation;
#[path = "../examples/gallery.rs"]
mod gallery;
#[path = "../examples/hello_world.rs"]
mod hello_world;
#[path = "../examples/ide.rs"]
mod ide;
#[path = "../examples/new_widgets.rs"]
mod new_widgets;
#[path = "../examples/plugins.rs"]
mod plugins;
#[path = "../examples/qrcode_generator.rs"]
mod qrcode_generator;
#[path = "../examples/qrcode_showcase.rs"]
mod qrcode_showcase;
#[path = "../examples/reactive_form.rs"]
mod reactive_form;
#[path = "../examples/showcase/main.rs"]
mod showcase;
#[path = "../examples/slideshow.rs"]
mod slideshow;
#[path = "../examples/status_indicator.rs"]
mod status_indicator;
#[path = "../examples/store.rs"]
mod store;
#[path = "../examples/tasks_usage.rs"]
mod tasks_usage;
#[path = "../examples/test_helper_functions.rs"]
mod test_helper_functions;
#[path = "../examples/text_editor.rs"]
mod text_editor;
#[path = "../examples/theme_switcher.rs"]
mod theme_switcher;
#[path = "../examples/todo.rs"]
mod todo;
#[path = "../examples/version.rs"]
mod version;
#[path = "../examples/worker_basic.rs"]
mod worker_basic;
#[path = "../examples/worker_progress.rs"]
mod worker_progress;
