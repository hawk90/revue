use crate::style::Color;
use crate::widget::data::chart::chart_render::format_axis;
use crate::widget::theme::DISABLED_FG;

/// Axis configuration for charts
#[derive(Clone, Debug)]
pub struct Axis {
    /// Axis title
    pub title: Option<String>,
    /// Minimum value (auto if None)
    pub min: Option<f64>,
    /// Maximum value (auto if None)
    pub max: Option<f64>,
    /// Number of tick marks
    pub ticks: usize,
    /// Show grid lines
    pub grid: bool,
    /// Axis color
    pub color: Color,
    /// Label formatter
    pub format: AxisFormat,
}

/// Axis label format
#[derive(Clone, Debug, Default)]
pub enum AxisFormat {
    /// Auto format based on value range
    #[default]
    Auto,
    /// Integer format (no decimals)
    Integer,
    /// Fixed decimal places
    Fixed(usize),
    /// Percentage format (value * 100%)
    Percent,
    /// Custom format string
    Custom(String),
}

impl Default for Axis {
    fn default() -> Self {
        Self {
            title: None,
            min: None,
            max: None,
            ticks: 5,
            grid: true,
            color: DISABLED_FG,
            format: AxisFormat::Auto,
        }
    }
}

impl Axis {
    /// Create a new axis with defaults
    pub fn new() -> Self {
        Self::default()
    }

    /// Set axis title
    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// Set min and max bounds
    pub fn bounds(mut self, min: f64, max: f64) -> Self {
        self.min = Some(min);
        self.max = Some(max);
        self
    }

    /// Set minimum bound
    pub fn min(mut self, min: f64) -> Self {
        self.min = Some(min);
        self
    }

    /// Set maximum bound
    pub fn max(mut self, max: f64) -> Self {
        self.max = Some(max);
        self
    }

    /// Set number of tick marks
    pub fn ticks(mut self, ticks: usize) -> Self {
        self.ticks = ticks;
        self
    }

    /// Enable/disable grid lines
    pub fn grid(mut self, show: bool) -> Self {
        self.grid = show;
        self
    }

    /// Set axis color
    pub fn color(mut self, color: Color) -> Self {
        self.color = color;
        self
    }

    /// Set label format
    pub fn format(mut self, format: AxisFormat) -> Self {
        self.format = format;
        self
    }

    /// The label a chart draws for `value` on this axis when it is the
    /// axis's only label and has all the room it needs
    ///
    /// Charts format an axis's labels together, by the number-fit rule
    /// (#1659): one notation and one decimal count for the whole axis, fitted
    /// to the label slot. For one value with unlimited room that gives:
    /// `Auto` the value in full without trailing zeros or float noise
    /// (`0.5`, `1234.56`, `0` for 0 and -0); `Integer` and `Fixed(n)`
    /// exactly that many decimals; `Percent` a whole percent; a `Custom`
    /// template the value to 15 significant digits, without trailing zeros,
    /// so a computed tick reads `0.3`, not `0.30000000000000004` (#1664).
    /// A label among others on a drawn axis can read differently, because
    /// it shares their notation and slot (#1694).
    pub fn format_value(&self, value: f64) -> String {
        format_axis(&self.format, &[value], usize::MAX, false)
            .pop()
            .unwrap_or_default()
    }
}
