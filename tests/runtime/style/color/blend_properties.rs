//! Color blending, lightening and darkening property tests

use proptest::prelude::*;
use revue::style::Color;

proptest! {
    #![proptest_config(ProptestConfig::with_cases(100))]

    /// Test that color blending is commutative at 0.5
    #[test]
    fn test_color_blending_commutative(
        r1 in 0u8.., g1 in 0u8.., b1 in 0u8..,
        r2 in 0u8.., g2 in 0u8.., b2 in 0u8..
    ) {
        let color1 = Color::rgb(r1, g1, b1);
        let color2 = Color::rgb(r2, g2, b2);

        let blend1 = color1.blend(color2, 0.5);
        let blend2 = color2.blend(color1, 0.5);

        prop_assert_eq!(blend1, blend2);
    }

    /// Test that color blend with 0.0 returns first color
    #[test]
    fn test_color_blend_zero_ratio(
        r1 in 0u8.., g1 in 0u8.., b1 in 0u8..,
        r2 in 0u8.., g2 in 0u8.., b2 in 0u8..
    ) {
        let color1 = Color::rgb(r1, g1, b1);
        let color2 = Color::rgb(r2, g2, b2);

        prop_assert_eq!(color1.blend(color2, 0.0), color1);
    }

    /// Test that color blend with 1.0 returns second color
    #[test]
    fn test_color_blend_one_ratio(
        r1 in 0u8.., g1 in 0u8.., b1 in 0u8..,
        r2 in 0u8.., g2 in 0u8.., b2 in 0u8..
    ) {
        let color1 = Color::rgb(r1, g1, b1);
        let color2 = Color::rgb(r2, g2, b2);

        prop_assert_eq!(color1.blend(color2, 1.0), color2);
    }

    /// Darkening twice by an amount equals darkening once by double it
    #[test]
    fn test_color_darken_twice_equals_darken_by_double(r in 0u8.., g in 0u8.., b in 0u8.., amount in 0u8..) {
        let color = Color::rgb(r, g, b);
        let darkened_once = color.darken(amount);
        let darkened_twice = darkened_once.darken(amount);

        // Darkening twice should give same result as darkening once by 2*amount
        let double_darken = color.darken(amount.saturating_mul(2));
        prop_assert_eq!(darkened_twice, double_darken);
    }

    /// Test that color lightening is monotonic
    #[test]
    fn test_color_lighten_monotonic(r in 0u8.., g in 0u8.., b in 0u8.., amount1 in 0u8.., amount2 in 0u8..) {
        let color = Color::rgb(r, g, b);

        // Order the amounts so no case is skipped
        let (less, more) = (amount1.min(amount2), amount1.max(amount2));
        let lighten1 = color.lighten(less);
        let lighten2 = color.lighten(more);

        prop_assert!(lighten1.r <= lighten2.r);
        prop_assert!(lighten1.g <= lighten2.g);
        prop_assert!(lighten1.b <= lighten2.b);
    }

    /// Test that color darkening is monotonic
    #[test]
    fn test_color_darken_monotonic(r in 0u8.., g in 0u8.., b in 0u8.., amount1 in 0u8.., amount2 in 0u8..) {
        let color = Color::rgb(r, g, b);

        // Order the amounts so no case is skipped
        let (less, more) = (amount1.min(amount2), amount1.max(amount2));
        let darken1 = color.darken(less);
        let darken2 = color.darken(more);

        prop_assert!(darken1.r >= darken2.r);
        prop_assert!(darken1.g >= darken2.g);
        prop_assert!(darken1.b >= darken2.b);
    }
}
