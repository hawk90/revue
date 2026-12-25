//! Waveline display style and interpolation method

/// Display style for the waveline
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum WaveStyle {
    /// Simple line
    #[default]
    Line,
    /// Filled area under the line
    Filled,
    /// Mirrored (centered, like audio visualization)
    Mirrored,
    /// Bars instead of smooth line
    Bars,
    /// Dots instead of a line, one per column
    Dots,
    /// Drawn the same as `Line`; the [`Interpolation`] sets the smoothness
    Smooth,
}

/// Interpolation method for smooth curves
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Interpolation {
    /// Straight lines between the points
    #[default]
    Linear,
    /// Drawn the same as `CatmullRom`
    Bezier,
    /// Catmull-Rom spline
    CatmullRom,
    /// Step function
    Step,
}
