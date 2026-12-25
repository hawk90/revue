//! Process Monitor widget (htop-style)
//!
//! Displays system processes with CPU/memory usage, sorting and filtering.
//! It does not kill or change processes.

#[cfg(feature = "sysinfo")]
use sysinfo::System;

mod navigation;
mod refresh;
mod render;
#[cfg(test)]
mod tests;
mod types;

pub use types::{ProcColors, ProcessInfo, ProcessSort, ProcessView};

use crate::utils::{KeyedSelection, ScrollState};
use crate::widget::traits::WidgetProps;
use crate::{impl_props_builders, impl_styled_view};

/// Process Monitor widget
///
/// # Example
///
/// ```rust
/// use revue::widget::{ProcessMonitor, ProcessSort};
///
/// // Sort by memory
/// let mut monitor = ProcessMonitor::new().sort_by(ProcessSort::Memory);
/// monitor.refresh();  // Update process list
///
/// // Filter by name (or command line)
/// monitor.filter("rust");
/// if let Some(process) = monitor.selected_process() {
///     let found = format!("{} {}", process.name, process.cmd).to_lowercase();
///     assert!(found.contains("rust"));
/// }
/// ```
pub struct ProcessMonitor {
    /// System info handle
    /// `None` when the platform gave no system to read: nothing is listed
    system: Option<System>,
    /// The last list read, before the view and the filter, so that changing
    /// a list setting applies at once (#1084)
    all: Vec<ProcessInfo>,
    /// The listed processes: `all` through the view and the filter, sorted
    processes: Vec<ProcessInfo>,
    /// Sort column
    sort: ProcessSort,
    /// Sort ascending
    sort_asc: bool,
    /// Filter string
    filter: String,
    /// The selected process, by PID: it stays on its process when a refresh
    /// re-sorts the list (#975)
    selected: KeyedSelection<u32>,
    /// Where the rows are scrolled to
    scroll: ScrollState,
    /// View mode
    view: ProcessView,
    /// User ID of this process's owner, for the `User` view
    current_user: Option<String>,
    /// Colors
    colors: ProcColors,
    /// Show command line
    show_cmd: bool,
    /// Update interval (ms)
    update_interval: u64,
    /// Last update time
    last_update: std::time::Instant,
    /// CSS styling properties (id, classes)
    props: WidgetProps,
}

impl ProcessMonitor {
    /// Create a new process monitor
    pub fn new() -> Self {
        let system = System::new_all().ok().map(|mut system| {
            system.refresh_all();
            system
        });
        Self::with_system(system)
    }

    /// A monitor reading `system`, if there is one, with nothing listed yet
    fn with_system(system: Option<System>) -> Self {
        Self {
            system,
            all: Vec::new(),
            processes: Vec::new(),
            sort: ProcessSort::default(),
            sort_asc: false,
            filter: String::new(),
            selected: KeyedSelection::new(),
            scroll: ScrollState::new(),
            view: ProcessView::default(),
            current_user: None,
            colors: ProcColors::default(),
            show_cmd: false,
            update_interval: 1000,
            last_update: crate::utils::clock::now(),
            props: WidgetProps::new(),
        }
    }

    /// Set sort column
    pub fn sort_by(mut self, sort: ProcessSort) -> Self {
        self.sort = sort;
        self.apply_list_settings();
        self
    }

    /// Set sort direction
    pub fn ascending(mut self, asc: bool) -> Self {
        self.sort_asc = asc;
        self.apply_list_settings();
        self
    }

    /// Set view mode
    ///
    /// `User` lists only the processes owned by the user running this
    /// program (all of them when that user is unknown).
    pub fn view(mut self, view: ProcessView) -> Self {
        self.view = view;
        self.apply_list_settings();
        self
    }

    /// Set colors
    pub fn colors(mut self, colors: ProcColors) -> Self {
        self.colors = colors;
        self
    }

    /// Show/hide the command line column (after the status column; needs a
    /// wide enough area)
    pub fn show_cmd(mut self, show: bool) -> Self {
        self.show_cmd = show;
        self
    }

    /// Set update interval (ms)
    pub fn update_interval(mut self, ms: u64) -> Self {
        self.update_interval = ms;
        self
    }
}

impl Default for ProcessMonitor {
    fn default() -> Self {
        Self::new()
    }
}

impl_styled_view!(ProcessMonitor);
impl_props_builders!(ProcessMonitor);

/// Create a new process monitor
pub fn process_monitor() -> ProcessMonitor {
    ProcessMonitor::new()
}

/// Alias for htop-style monitor
pub fn htop() -> ProcessMonitor {
    ProcessMonitor::new()
}
