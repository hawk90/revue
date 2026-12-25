//! Image widget tests

use revue::layout::Rect;
use revue::render::Buffer;
use revue::widget::image_from_file;
use revue::widget::traits::RenderContext;
use revue::widget::traits::View;
use revue::widget::try_image_from_file;
use revue::widget::Image;
use revue::widget::ImageError;
use revue::widget::ImageFormat;
use revue::widget::ScaleMode;

#[test]
fn test_image_from_rgb() {
    let data = vec![255, 0, 0, 0, 255, 0]; // 2 pixels: red, green
    let img = Image::from_rgb(data, 2, 1);
    assert_eq!(img.width(), 2);
    assert_eq!(img.height(), 1);

    let data = vec![255, 0, 0, 0, 255, 0]; // 2 pixels: red, green
    let img = Image::from_rgb(data.clone(), 2, 1);

    assert_eq!(img.width(), 2);
    assert_eq!(img.height(), 1);
}

#[test]
fn test_image_from_rgba() {
    let data = vec![255, 0, 0, 255, 0, 255, 0, 255]; // 2 pixels
    let img = Image::from_rgba(data, 2, 1);
    assert_eq!(img.width(), 2);
    assert_eq!(img.height(), 1);
}

#[test]
fn test_image_scale() {
    let img = Image::from_rgb(vec![0; 3], 1, 1).scale(ScaleMode::Stretch);

    let (w, h) = img.scaled_dimensions(80, 24);
    assert_eq!(w, 80);
    assert_eq!(h, 24);
}

#[test]
fn test_image_fit_wide() {
    let img = Image::from_rgb(vec![0; 600], 200, 100); // 2:1 aspect
    let (w, h) = img.scaled_dimensions(80, 40);
    assert_eq!(w, 80);
    assert_eq!(h, 40);
}

#[test]
fn test_image_fit_tall() {
    let img = Image::from_rgb(vec![0; 600], 100, 200); // 1:2 aspect
    let (w, h) = img.scaled_dimensions(80, 40);
    assert_eq!(w, 20);
    assert_eq!(h, 40);
}

#[test]
fn test_image_render_placeholder() {
    let mut buffer = Buffer::new(10, 5);
    let area = Rect::new(0, 0, 10, 5);
    let mut ctx = RenderContext::new(&mut buffer, area);

    let img = Image::from_rgb(vec![0; 300], 10, 10).placeholder('#');
    img.render(&mut ctx);

    assert_eq!(buffer.get(0, 0).unwrap().symbol, '#');
}

#[test]
fn test_kitty_escape() {
    let data = vec![0u8; 12]; // Small RGB data
    let img = Image::from_rgb(data, 2, 2);
    let escape = img.kitty_escape(10, 5);

    // Should start with Kitty APC
    assert!(escape.starts_with("\x1b_G"));
    // Should end with ST
    assert!(escape.ends_with("\x1b\\"));
}

#[test]
fn test_scale_mode_none() {
    let img = Image::from_rgb(vec![0; 300], 100, 50);
    // None keeps original dimensions
    let img = img.scale(ScaleMode::None);
    let (w, h) = img.scaled_dimensions(80, 40);
    assert_eq!(w, 100);
    assert_eq!(h, 50);
}

#[test]
fn test_from_png_invalid_data() {
    let invalid_data = vec![0, 1, 2, 3]; // Not valid PNG
    let result = Image::from_png(invalid_data);
    assert!(result.is_err());
    assert!(matches!(result, Err(ImageError::DecodeError(_))));
}

#[test]
fn test_try_from_png_invalid_data() {
    let invalid_data = vec![0, 1, 2, 3];
    let result = Image::try_from_png(invalid_data);
    assert!(result.is_none());
}

#[test]
fn test_from_file_not_found() {
    let result = Image::from_file("/nonexistent/path/image.png");
    assert!(result.is_err());
    if let Err(ImageError::FileRead { path, .. }) = result {
        assert_eq!(path.to_str().unwrap(), "/nonexistent/path/image.png");
    } else {
        panic!("Expected FileRead error");
    }
}

#[test]
fn test_try_from_file_not_found() {
    let result = Image::try_from_file("/nonexistent/path/image.png");
    assert!(result.is_none());
}

#[test]
fn test_image_error_display() {
    use std::path::PathBuf;
    let err = ImageError::FileRead {
        path: PathBuf::from("/test/path.png"),
        message: "file not found".to_string(),
    };
    let display = format!("{}", err);
    assert!(display.contains("/test/path.png"));
    assert!(display.contains("file not found"));

    let err = ImageError::DecodeError("invalid format".to_string());
    let display = format!("{}", err);
    assert!(display.contains("invalid format"));
}

#[test]
fn test_scale_mode_default() {
    assert_eq!(ScaleMode::default(), ScaleMode::Fit);
}

#[test]
fn test_scale_mode_clone() {
    let mode = ScaleMode::Fill;
    assert_eq!(mode, mode.clone());
}

#[test]
fn test_scale_mode_copy() {
    let m1 = ScaleMode::Stretch;
    let m2 = m1;
    assert_eq!(m1, ScaleMode::Stretch);
    assert_eq!(m2, ScaleMode::Stretch);
}

/// `get_format` returns a type users can name (#1200), one per source.
#[test]
fn test_image_format_is_nameable_per_source() {
    let rgb: ImageFormat = Image::from_rgb(vec![0; 3], 1, 1).get_format();
    assert_eq!(rgb, ImageFormat::Rgb);
    let rgba: ImageFormat = Image::from_rgba(vec![0; 4], 1, 1).get_format();
    assert_eq!(rgba, ImageFormat::Rgba);
    let copied = rgba; // ImageFormat implements Copy
    assert_eq!(rgba, copied);
}

#[test]
fn test_image_placeholder() {
    let img = Image::from_rgb(vec![0; 3], 1, 1).placeholder('X');
    // Only that it builds: test_image_render_placeholder checks the cell
    let _ = img;

    let _img = Image::from_rgb(vec![0; 300], 10, 10).placeholder('#');
}

#[test]
fn test_image_scale_fit() {
    let img = Image::from_rgb(vec![0; 3], 1, 1).scale(ScaleMode::Fit);
    let (w, h) = img.scaled_dimensions(80, 40);
    // 1x1 image fits in 80x40, preserving aspect ratio gives 40x40
    assert_eq!(w, 40);
    assert_eq!(h, 40);
}

#[test]
fn test_image_scale_fill() {
    let img = Image::from_rgb(vec![0; 300], 10, 10).scale(ScaleMode::Fill);
    let (w, h) = img.scaled_dimensions(80, 40);
    assert!(w > 0);
    assert!(h > 0);
}

#[test]
fn test_image_width() {
    let img = Image::from_rgb(vec![0; 300], 10, 10);
    assert_eq!(img.width(), 10);

    let img = Image::from_rgb(vec![0; 300], 100, 50);
    assert_eq!(img.width(), 100);
}

#[test]
fn test_image_height() {
    let img = Image::from_rgb(vec![0; 300], 10, 10);
    assert_eq!(img.height(), 10);

    let img = Image::from_rgb(vec![0; 300], 100, 50);
    assert_eq!(img.height(), 50);
}

#[test]
fn test_image_id() {
    let img = Image::from_rgb(vec![0; 3], 1, 1);
    assert!(img.id() > 0);

    let img = Image::from_rgb(vec![0; 300], 10, 10);

    assert_ne!(img.id(), 0, "Image should have a non-zero ID");
}

#[test]
fn test_image_unique_id() {
    let img1 = Image::from_rgb(vec![0; 3], 1, 1);
    let img2 = Image::from_rgb(vec![0; 3], 1, 1);
    // Nothing is compared: that the two ids differ is not checked
    let _ = (img1.id(), img2.id());
}

#[test]
fn test_scaled_dimensions_none() {
    let img = Image::from_rgb(vec![0; 300], 100, 50).scale(ScaleMode::None);
    let (w, h) = img.scaled_dimensions(80, 40);
    assert_eq!(w, 100);
    assert_eq!(h, 50);
}

#[test]
fn test_scaled_dimensions_stretch() {
    let img = Image::from_rgb(vec![0; 300], 10, 10).scale(ScaleMode::Stretch);
    let (w, h) = img.scaled_dimensions(80, 40);
    assert_eq!(w, 80);
    assert_eq!(h, 40);
}

#[test]
fn test_scaled_dimensions_fit_square() {
    let img = Image::from_rgb(vec![0; 300], 100, 100).scale(ScaleMode::Fit);
    let (w, h) = img.scaled_dimensions(80, 40);
    assert_eq!(w, 40);
    assert_eq!(h, 40);
}

#[test]
fn test_scaled_dimensions_fill_square() {
    let img = Image::from_rgb(vec![0; 300], 100, 100).scale(ScaleMode::Fill);
    let (w, h) = img.scaled_dimensions(80, 40);
    // 100x100 image fills 80x40, preserving aspect ratio gives 80x80 (then cropped)
    assert_eq!(w, 80);
    assert_eq!(h, 80);
}

#[test]
fn test_kitty_escape_format_code() {
    let img = Image::from_rgb(vec![0u8; 12], 2, 2);
    let escape = img.kitty_escape(10, 5);
    // RGB format code is 24
    assert!(escape.contains("f=24,"));
}

#[test]
fn test_kitty_escape_contains_id() {
    let img = Image::from_rgb(vec![0u8; 12], 2, 2);
    let id = img.id();
    let escape = img.kitty_escape(10, 5);
    assert!(escape.contains(&format!("i={}", id)));
}

#[test]
fn test_kitty_escape_dimensions() {
    let img = Image::from_rgb(vec![0u8; 12], 2, 2);
    let escape = img.kitty_escape(20, 10);
    assert!(escape.contains("c=20,"));
    assert!(escape.contains("r=10,"));
}

#[test]
fn test_is_kitty_supported_returns_bool() {
    // Only that the call returns: the answer depends on the environment
    let supported = Image::is_kitty_supported();
    let _ = supported;
}

#[test]
fn test_image_from_file_helper() {
    let result = image_from_file("/nonexistent/test.png");
    assert!(result.is_err());
}

#[test]
fn test_try_image_from_file_helper() {
    let result = try_image_from_file("/nonexistent/test.png");
    assert!(result.is_none());
}

#[test]
fn test_image_error_clone() {
    let err = ImageError::DecodeError("test".to_string());
    let cloned = err.clone();
    assert_eq!(format!("{}", err), format!("{}", cloned));
}

#[test]
fn test_image_error_unknown_format_display() {
    let err = ImageError::UnknownFormat;
    let display = format!("{}", err);
    assert!(display.contains("determine") || display.contains("format"));
}

#[test]
fn test_image_result_type() {
    let result: Result<Image, ImageError> = Ok(Image::from_rgb(vec![0; 3], 1, 1));
    assert!(result.is_ok());
}

#[test]
fn test_image_from_rgb_single_pixel() {
    let img = Image::from_rgb(vec![255, 128, 64], 1, 1);
    assert_eq!(img.width(), 1);
    assert_eq!(img.height(), 1);
}

#[test]
fn test_image_from_rgba_single_pixel() {
    let img = Image::from_rgba(vec![255, 128, 64, 255], 1, 1);
    assert_eq!(img.width(), 1);
    assert_eq!(img.height(), 1);
}

#[test]
fn test_image_large_dimensions() {
    let width = 1920u32;
    let height = 1080u32;
    let img = Image::from_rgb(vec![0; (width * height * 3) as usize], width, height);
    assert_eq!(img.width(), width);
    assert_eq!(img.height(), height);
}

#[test]
fn test_image_render_zero_width() {
    let mut buffer = Buffer::new(10, 5);
    let area = Rect::new(0, 0, 0, 5); // Zero width
    let mut ctx = RenderContext::new(&mut buffer, area);

    let img = Image::from_rgb(vec![0; 3], 1, 1);
    img.render(&mut ctx); // Should not panic
}

#[test]
fn test_image_render_zero_height() {
    let mut buffer = Buffer::new(10, 5);
    let area = Rect::new(0, 0, 10, 0); // Zero height
    let mut ctx = RenderContext::new(&mut buffer, area);

    let img = Image::from_rgb(vec![0; 3], 1, 1);
    img.render(&mut ctx); // Should not panic
}

#[test]
fn test_image_scale_modes() {
    // Only the default scale: the `scale` builder is not called
    let _img_stretch = Image::from_rgb(vec![0; 300], 10, 10);
    let _img_fit = Image::from_rgb(vec![0; 300], 10, 10);
    let _img_fill = Image::from_rgb(vec![0; 300], 10, 10);
    let _img_none = Image::from_rgb(vec![0; 300], 10, 10);
}

#[test]
fn test_image_scaled_dimensions_none() {
    let img = Image::from_rgb(vec![0; 600], 200, 100);

    let (w, h) = img.scaled_dimensions(80, 40);
    assert!(w > 0 && h > 0);
}

#[test]
fn test_image_kitty_escape() {
    let data = vec![0u8; 12]; // Small RGB data
    let img = Image::from_rgb(data, 2, 2);
    let escape = img.kitty_escape(10, 5);

    // Should start with Kitty APC (ESC_G)
    assert!(escape.starts_with("\u{1b}_G"));
    // Should end with ST (ESC \)
    assert!(escape.ends_with("\u{1b}\\"));
}

#[test]
fn test_image_kitty_support() {
    // Only that the call returns
    let _supported = Image::is_kitty_supported();
}

#[test]
fn test_image_from_png_invalid() {
    let invalid_data = vec![0, 1, 2, 3];
    let result = Image::from_png(invalid_data);
    assert!(result.is_err());
}

#[test]
fn test_image_try_from_png_invalid() {
    let invalid_data = vec![0, 1, 2, 3];
    let result = Image::try_from_png(invalid_data);
    assert!(result.is_none());
}

#[test]
fn test_image_from_file_not_found() {
    let path = "/nonexistent/path/image.bin";
    let result = Image::from_file(path);
    assert!(result.is_err());
}

#[test]
fn test_image_try_from_file_not_found() {
    let path = "/nonexistent/path/image.bin";
    let result = Image::try_from_file(path);
    assert!(result.is_none());
}

#[test]
fn test_image_builder_pattern() {
    let img = Image::from_rgb(vec![0; 300], 100, 50).placeholder('x');

    assert_eq!(img.width(), 100);
    assert_eq!(img.height(), 50);
}

#[test]
fn test_image_square() {
    let img = Image::from_rgb(vec![0; 3], 1, 1);
    assert_eq!(img.width(), 1);
    assert_eq!(img.height(), 1);
}

#[test]
fn test_image_wide() {
    let img = Image::from_rgb(vec![0; 600], 200, 100);
    assert_eq!(img.width(), 200);
    assert_eq!(img.height(), 100);
}

#[test]
fn test_image_tall() {
    let img = Image::from_rgb(vec![0; 600], 100, 200);
    assert_eq!(img.width(), 100);
    assert_eq!(img.height(), 200);
}

#[test]
fn test_image_empty_data() {
    let img = Image::from_rgb(vec![], 0, 0);
    assert_eq!(img.width(), 0);
    assert_eq!(img.height(), 0);
}

/// Test Image widget edge cases
mod edge_cases {
    use revue::layout::Rect;
    use revue::render::Buffer;
    use revue::widget::traits::{RenderContext, View};

    use revue::widget::{Image, ImageError, ScaleMode};
    /// Create a minimal test image (1x1 red pixel)
    fn test_image() -> Image {
        Image::from_rgb(vec![255, 0, 0], 1, 1)
    }

    #[test]
    fn test_image_with_nonexistent_path() {
        let result = Image::try_from_file("/nonexistent/path/to/image.png");
        assert!(result.is_none(), "Should return None for nonexistent path");
    }

    #[test]
    fn test_image_from_file_error() {
        let result = Image::from_file("/nonexistent/path/to/image.png");
        assert!(result.is_err());
        if let Err(ImageError::FileRead { path, .. }) = result {
            assert!(path.to_str().unwrap().contains("nonexistent"));
        } else {
            panic!("Expected FileRead error");
        }
    }

    #[test]
    fn test_image_with_empty_path() {
        let result = Image::try_from_file("");
        assert!(result.is_none(), "Should return None for empty path");
    }

    #[test]
    fn test_image_with_zero_width_buffer() {
        let image = test_image();
        let mut buffer = Buffer::new(0, 10);
        let area = Rect::new(0, 0, 0, 10);
        let mut ctx = RenderContext::new(&mut buffer, area);

        // Must not panic
        image.render(&mut ctx);
    }

    #[test]
    fn test_image_with_zero_height_buffer() {
        let image = test_image();
        let mut buffer = Buffer::new(10, 0);
        let area = Rect::new(0, 0, 10, 0);
        let mut ctx = RenderContext::new(&mut buffer, area);

        image.render(&mut ctx);
    }

    #[test]
    fn test_image_with_both_zero() {
        let image = test_image();
        let mut buffer = Buffer::new(0, 0);
        let area = Rect::new(0, 0, 0, 0);
        let mut ctx = RenderContext::new(&mut buffer, area);

        image.render(&mut ctx);
    }

    #[test]
    fn test_image_width_height_getters() {
        let image = Image::from_rgb(vec![0; 12], 4, 3);
        assert_eq!(image.width(), 4);
        assert_eq!(image.height(), 3);
    }

    #[test]
    fn test_image_with_large_dimensions() {
        // 100x100, larger than the 10x10 buffer below
        let large_data = vec![0u8; 100 * 100 * 3]; // 100x100 RGB
        let image = Image::from_rgb(large_data, 100, 100);

        assert_eq!(image.width(), 100);
        assert_eq!(image.height(), 100);

        // Only that a smaller buffer does not panic
        let mut buffer = Buffer::new(10, 10);
        let area = Rect::new(0, 0, 10, 10);
        let mut ctx = RenderContext::new(&mut buffer, area);

        image.render(&mut ctx);
    }

    #[test]
    fn test_image_placeholder() {
        let image = Image::from_rgb(vec![255, 0, 0], 2, 2).placeholder('#');
        let mut buffer = Buffer::new(5, 5);
        let area = Rect::new(0, 0, 5, 5);
        let mut ctx = RenderContext::new(&mut buffer, area);

        image.render(&mut ctx);

        assert_eq!(buffer.get(0, 0).unwrap().symbol, '#');
    }

    #[test]
    fn test_image_scaled_dimensions_fit() {
        let image = Image::from_rgb(vec![0; 600], 200, 100); // 2:1 aspect
        let (w, h) = image.scaled_dimensions(80, 40);
        assert_eq!(w, 80);
        assert_eq!(h, 40);
    }

    #[test]
    fn test_image_scaled_dimensions_stretch() {
        let image = Image::from_rgb(vec![0; 300], 10, 10).scale(ScaleMode::Stretch);
        let (w, h) = image.scaled_dimensions(80, 24);
        assert_eq!(w, 80);
        assert_eq!(h, 24);
    }

    #[test]
    fn test_image_rgba() {
        let data = vec![255, 0, 0, 255, 0, 255, 0, 255]; // 2 pixels
        let image = Image::from_rgba(data, 2, 1);
        assert_eq!(image.width(), 2);
        assert_eq!(image.height(), 1);
    }
}
