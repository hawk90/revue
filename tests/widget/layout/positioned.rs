//! Positioned widget tests

mod float_inputs {
    //! NaN, infinite, negative and out-of-range floats do not overflow the
    //! `f32 as u16` conversions.

    use revue::layout::Rect;
    use revue::render::Buffer;
    use revue::widget::traits::{RenderContext, View};
    use revue::widget::Positioned;

    #[test]
    fn test_positioned_negative_percent() {
        let mut buffer = Buffer::new(40, 20);
        let area = Rect::new(0, 0, 40, 20);
        let mut ctx = RenderContext::new(&mut buffer, area);

        // Below 0 the position is clamped to 0; only that nothing panics is
        // checked, here and in the tests below
        let pos = Positioned::new(revue::widget::Text::new("Test")).percent(-50.0, -50.0);

        pos.render(&mut ctx);
    }

    #[test]
    fn test_positioned_greater_than_100_percent() {
        let mut buffer = Buffer::new(40, 20);
        let area = Rect::new(0, 0, 40, 20);
        let mut ctx = RenderContext::new(&mut buffer, area);

        // Clamped to the parent's size
        let pos = Positioned::new(revue::widget::Text::new("Test"))
            .percent(150.0, 150.0)
            .size(10, 1);

        pos.render(&mut ctx);
    }

    #[test]
    fn test_positioned_nan_percent() {
        let mut buffer = Buffer::new(40, 20);
        let area = Rect::new(0, 0, 40, 20);
        let mut ctx = RenderContext::new(&mut buffer, area);

        // NaN is raised to 0 by `max(0.0)`
        let pos = Positioned::new(revue::widget::Text::new("Test")).percent(f32::NAN, f32::NAN);

        pos.render(&mut ctx);
    }

    #[test]
    fn test_positioned_infinity_percent() {
        let mut buffer = Buffer::new(40, 20);
        let area = Rect::new(0, 0, 40, 20);
        let mut ctx = RenderContext::new(&mut buffer, area);

        // Clamped to the parent's size
        let pos =
            Positioned::new(revue::widget::Text::new("Test")).percent(f32::INFINITY, f32::INFINITY);

        pos.render(&mut ctx);
    }

    #[test]
    fn test_positioned_negative_position() {
        let mut buffer = Buffer::new(40, 20);
        let area = Rect::new(0, 0, 40, 20);
        let mut ctx = RenderContext::new(&mut buffer, area);

        // A negative position counts as 0
        let pos = Positioned::new(revue::widget::Text::new("Test")).at(-10, -5);

        pos.render(&mut ctx);
    }

    #[test]
    fn test_positioned_very_large_position() {
        let mut buffer = Buffer::new(40, 20);
        let area = Rect::new(0, 0, 40, 20);
        let mut ctx = RenderContext::new(&mut buffer, area);

        // Outside the area
        let pos = Positioned::new(revue::widget::Text::new("Test")).at(10000, 10000);

        pos.render(&mut ctx);
    }
}

mod boundary {
    //! Zero, maximum and out-of-range coordinates and percents. These only
    //! build the widget; nothing is drawn or checked.

    use revue::widget::{Positioned, Text};

    #[test]
    fn test_positioned_with_negative_coords() {
        let _positioned = Positioned::new(Text::new("Test")).x(-10).y(-5);
    }

    #[test]
    fn test_positioned_at_max_coords() {
        let _positioned = Positioned::new(Text::new("Test"))
            .x(u16::MAX as i16)
            .y(u16::MAX as i16);
    }

    #[test]
    fn test_positioned_percent_zero() {
        let _positioned = Positioned::new(Text::new("Test"))
            .percent_x(0.0)
            .percent_y(0.0);
    }

    #[test]
    fn test_positioned_percent_hundred() {
        let _positioned = Positioned::new(Text::new("Test"))
            .percent_x(100.0)
            .percent_y(100.0);
    }
}
