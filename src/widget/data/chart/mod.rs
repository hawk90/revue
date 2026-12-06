//! Chart widgets - Data visualization components
//!
//! This module provides comprehensive chart and graph widgets for visualizing data.
//! Includes statistical charts, time series, sparklines, and more.
//!
//! # Chart Categories
//!
//! ## Statistical Charts
//!
//! | Widget | Description | Constructor |
//! |--------|-------------|-------------|
//! | [`BarChart`] | Bar chart with categories | [`barchart()`] |
//! | [`Histogram`] | Frequency distribution | [`histogram()`] |
//! | [`BoxPlot`] | Box-and-whisker plot | [`boxplot()`] |
//! | [`ScatterChart`] | Scatter/bubble plot | [`scatter_chart()`] |
//! | [`HeatMap`] | Heat map visualization | [`heatmap()`] |
//!
//! ## Time Series
//!
//! | Widget | Description | Constructor |
//! |--------|-------------|-------------|
//! | [`TimeSeries`] | Time series chart | [`time_series()`] |
//! | [`Sparkline`] | Inline mini chart | [`sparkline()`] |
//! | [`Waveline`] | Wave/audio waveform | [`waveline()`] |
//!
//! ## Advanced Charts
//!
//! | Widget | Description | Constructor |
//! |--------|-------------|-------------|
//! | [`Chart`] | Generic line/area chart | [`chart()`], [`line_chart()`] |
//! | [`PieChart`] | Pie/donut chart | [`pie_chart()`], [`donut_chart()`] |
//! | [`CandleChart`] | Candlestick/OHLC chart | [`candle_chart()`] |
//!
//! # Quick Start
//!
//! ## Bar Chart
//!
//! ```rust
//! use revue::prelude::*;
//!
//! let data = vec![
//!     ("Jan", 100.0),
//!     ("Feb", 150.0),
//!     ("Mar", 200.0),
//! ];
//!
//! let chart = barchart().data(data);
//! # let mut buffer = revue::render::Buffer::new(40, 10);
//! # chart.render(&mut RenderContext::new(&mut buffer, Rect::new(0, 0, 40, 10)));
//! # let text: String = buffer.cells().iter().map(|c| c.symbol).collect();
//! # assert!(text.contains("Feb"));
//! ```
//!
//! ## Line Chart
//!
//! ```rust
//! use revue::widget::{chart, line_chart, Series};
//!
//! // One series, y values at x = 0, 1, 2, ...
//! let quick = line_chart(&[10.0, 25.0, 15.0, 30.0]);
//!
//! // Named series with x and y
//! let chart = chart()
//!     .title("Requests")
//!     .series(Series::new("api").data(vec![(1.0, 10.0), (2.0, 25.0), (3.0, 15.0), (4.0, 30.0)]).line());
//! ```
//!
//! ## Sparkline
//!
//! ```rust
//! use revue::prelude::*;
//!
//! let data = vec![10.0, 25.0, 15.0, 30.0, 20.0, 35.0, 25.0];
//!
//! let spark = sparkline(data);
//! # let mut buffer = revue::render::Buffer::new(7, 1);
//! # spark.render(&mut RenderContext::new(&mut buffer, Rect::new(0, 0, 7, 1)));
//! # let row: String = (0..7).map(|x| buffer.get(x, 0).unwrap().symbol).collect();
//! # assert_eq!(row.chars().nth(5), Some('█'), "35 is the highest");
//! ```
//!
//! ## Heat Map
//!
//! ```rust
//! use revue::widget::heatmap;
//!
//! // Rows of values
//! let data = vec![
//!     vec![10.0, 20.0],
//!     vec![30.0, 40.0],
//! ];
//!
//! let map = heatmap(data)
//!     .cell_width(4)
//!     .cell_height(2);
//! ```
//!
//! # Common Features
//!
//! All charts support:
//!
//! - **Custom colors** - Set color schemes and palettes
//! - **Axes** - Configure X and Y axes with labels
//! - **Grid lines** - Show/hide grid lines
//! - **Legends** - Add legends with customizable position
//! - **Labels** - Add labels to data points
//! - **Orientation** - Horizontal or vertical layouts

pub mod barchart;
pub mod boxplot;
pub mod candlechart;
pub mod chart_common;
pub mod chart_render;
pub mod chart_stats;
pub mod heatmap;
pub mod helper;
pub mod histogram;
pub mod piechart;
pub mod scatterchart;
pub mod sparkline;
pub mod timeseries;
pub mod types;
pub mod waveline;

// Re-exports for convenience
// Some chart_common types are re-exported for public API but not used internally
#[allow(unused_imports)]
pub use chart_common::{
    Axis, AxisFormat, ChartGrid, ChartOrientation, ColorScheme, GridStyle, Legend,
    LegendOrientation, LegendPosition, Marker,
};

pub use barchart::{barchart, BarChart, BarOrientation};
pub use boxplot::{boxplot, BoxGroup, BoxPlot, BoxStats, WhiskerStyle};
pub use candlechart::{candle_chart, ohlc_chart, Candle, CandleChart, ChartStyle as CandleStyle};
pub use heatmap::{contribution_map, heatmap, CellDisplay, ColorScale, HeatMap};
pub use helper::{chart, line_chart, scatter_plot, Chart};
pub use histogram::{histogram, BinConfig, Histogram, HistogramBin};
pub use piechart::{donut_chart, pie_chart, PieChart, PieLabelStyle, PieSlice, PieStyle};
pub use scatterchart::{bubble_chart, scatter_chart, ScatterChart, ScatterSeries};
pub use sparkline::{sparkline, Sparkline, SparklineStyle};
pub use timeseries::{
    cpu_chart, memory_chart, network_chart, time_series, time_series_with_data, MarkerStyle,
    TimeFormat, TimeLineStyle, TimeMarker, TimePoint, TimeRange, TimeSeries, TimeSeriesData,
};
pub use types::{ChartType, LineStyle, Series};
pub use waveline::{
    area_wave, audio_waveform, sawtooth_wave, signal_wave, sine_wave, spectrum, square_wave,
    waveline, Interpolation, WaveStyle, Waveline,
};
