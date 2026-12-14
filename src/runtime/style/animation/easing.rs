//! Easing functions for animations

/// Linear interpolation (no easing)
pub fn linear(t: f32) -> f32 {
    t
}

/// Ease in (slow start)
pub fn ease_in(t: f32) -> f32 {
    t * t
}

/// Ease out (slow end)
pub fn ease_out(t: f32) -> f32 {
    1.0 - (1.0 - t) * (1.0 - t)
}

/// Ease in-out (slow start and end)
pub fn ease_in_out(t: f32) -> f32 {
    if t < 0.5 {
        2.0 * t * t
    } else {
        1.0 - (-2.0 * t + 2.0).powi(2) / 2.0
    }
}

/// Cubic ease in
pub fn ease_in_cubic(t: f32) -> f32 {
    t * t * t
}

/// Cubic ease out
pub fn ease_out_cubic(t: f32) -> f32 {
    1.0 - (1.0 - t).powi(3)
}

/// Cubic ease in-out
pub fn ease_in_out_cubic(t: f32) -> f32 {
    if t < 0.5 {
        4.0 * t * t * t
    } else {
        1.0 - (-2.0 * t + 2.0).powi(3) / 2.0
    }
}

/// Bounce ease out
pub fn bounce_out(t: f32) -> f32 {
    let n1 = 7.5625;
    let d1 = 2.75;

    if t < 1.0 / d1 {
        n1 * t * t
    } else if t < 2.0 / d1 {
        let t = t - 1.5 / d1;
        n1 * t * t + 0.75
    } else if t < 2.5 / d1 {
        let t = t - 2.25 / d1;
        n1 * t * t + 0.9375
    } else {
        let t = t - 2.625 / d1;
        n1 * t * t + 0.984375
    }
}

/// Elastic ease out
pub fn elastic_out(t: f32) -> f32 {
    if t == 0.0 {
        0.0
    } else if t == 1.0 {
        1.0
    } else {
        let c4 = (2.0 * std::f32::consts::PI) / 3.0;
        2.0_f32.powf(-10.0 * t) * ((t * 10.0 - 0.75) * c4).sin() + 1.0
    }
}

/// Back ease out (overshoot)
pub fn back_out(t: f32) -> f32 {
    let c1 = 1.70158;
    let c3 = c1 + 1.0;
    1.0 + c3 * (t - 1.0).powi(3) + c1 * (t - 1.0).powi(2)
}

/// Spring ease out (elastic oscillation)
///
/// Simulates a spring that leaves 0 smoothly, overshoots and settles at the
/// target value: damped harmonic motion, `1 − e^(−5t)·cos(12πt)`, scaled so
/// it ends exactly at 1.
pub fn spring_out(t: f32) -> f32 {
    // Spring parameters: frequency and damping
    let frequency = 6.0; // Higher = more oscillations
    let damping = 5.0; // Lower = more bounce

    let omega = frequency * 2.0 * std::f32::consts::PI;
    let spring = |t: f32| 1.0 - (-damping * t).exp() * (omega * t).cos();
    // Divided by its value at 1 (`1 − e^(−5)`, as `cos(12π) = 1`), so the
    // end is 1 with no step
    spring(t) / spring(1.0)
}
