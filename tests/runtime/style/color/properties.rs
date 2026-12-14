//! Color Property tests

use proptest::prelude::*;
use revue::style::Color;

proptest! {
    #![proptest_config(ProptestConfig::with_cases(1000))]

    /// RGB values are preserved in Color construction, and the color is opaque
    #[test]
    fn color_rgb_preserved(r: u8, g: u8, b: u8) {
        let color = Color::rgb(r, g, b);
        prop_assert_eq!(color.r, r);
        prop_assert_eq!(color.g, g);
        prop_assert_eq!(color.b, b);
        prop_assert_eq!(color.a, 255);
    }

}
