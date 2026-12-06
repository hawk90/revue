//! The styles of a plugin registered after the app was built reach the
//! stylesheet on the app's next loop (#1395)

use revue::core::app::App;
use revue::event::{Event, Key};
use revue::plugin::Plugin;
use revue::render::Buffer;
use revue::style::Color;
use revue::testing::HeadlessRun;
use revue::widget::Text;

/// A plugin that only brings styles
struct Styled {
    name: &'static str,
    css: Option<&'static str>,
    priority: i32,
}

impl Plugin for Styled {
    fn name(&self) -> &str {
        self.name
    }
    fn styles(&self) -> Option<&str> {
        self.css
    }
    fn priority(&self) -> i32 {
        self.priority
    }
}

fn red() -> Styled {
    Styled {
        name: "red",
        css: Some(".p { color: #ff0000; }"),
        priority: 0,
    }
}

fn blue() -> Styled {
    Styled {
        name: "blue",
        css: Some(".p { color: #0000ff; }"),
        priority: 0,
    }
}

/// The color of the text's first cell and of the cell after it
fn colors(frame: &Option<Buffer>) -> (Option<Color>, Option<Color>) {
    let frame = frame.as_ref().expect("a frame");
    (frame.get(0, 0).unwrap().fg, frame.get(2, 0).unwrap().fg)
}

const RED: Option<Color> = Some(Color::rgb(255, 0, 0));
const BLUE: Option<Color> = Some(Color::rgb(0, 0, 255));

/// Run an app showing a `.p` text; `before` registers plugins between build
/// and run, and the key `r` registers `on_key`'s plugin from the handler
fn run(
    builder: impl FnOnce() -> App,
    before: impl FnOnce(&mut App),
    mut on_key: Option<Styled>,
    keys: &[Key],
) -> revue::testing::HeadlessCapture<revue::Result<()>> {
    HeadlessRun::new(6, 1)
        .keys(keys.iter().copied())
        .capture(move || {
            let mut app = builder();
            before(&mut app);
            app.run(Text::new("ab").class("p"), move |event, _view, app| {
                if let Event::Key(key) = event {
                    if key.key == Key::Char('r') {
                        if let Some(plugin) = on_key.take() {
                            app.plugins_mut().register(plugin);
                        }
                    }
                }
                false // the restyle redraws by itself
            })
        })
}

#[test]
fn a_plugin_registered_with_the_builder_styles_the_first_frame() {
    let run = run(|| App::builder().plugin(red()).build(), |_| {}, None, &[]);
    assert!(run.output.is_ok());
    assert_eq!(colors(&run.first_frame).0, RED);
}

#[test]
fn a_plugin_registered_between_build_and_run_styles_the_first_frame() {
    let run = run(
        || App::builder().build(),
        |app| app.plugins_mut().register(red()),
        None,
        &[],
    );
    assert_eq!(colors(&run.first_frame).0, RED);
}

#[test]
fn a_plugin_registered_by_the_handler_styles_the_next_frame() {
    let run = run(
        || App::builder().build(),
        |_| {},
        Some(red()),
        &[Key::Char('x'), Key::Char('r')],
    );
    assert_ne!(colors(&run.first_frame).0, RED);
    // Both letters, and nothing past the text
    let (first, past) = colors(&run.last_frame);
    assert_eq!(first, RED);
    assert_eq!(run.last_frame.as_ref().unwrap().get(1, 0).unwrap().fg, RED);
    assert_ne!(past, RED);
}

#[test]
fn a_late_plugin_wins_a_tie_with_the_styles_the_app_was_built_with() {
    // The app's own stylesheet and a build-time plugin say red; the late
    // plugin's rule comes after them
    for builder in [
        (|| App::builder().css(".p { color: #ff0000; }").build()) as fn() -> App,
        || App::builder().plugin(red()).build(),
    ] {
        let run = run(builder, |_| {}, Some(blue()), &[Key::Char('r')]);
        assert_eq!(colors(&run.first_frame).0, RED);
        assert_eq!(colors(&run.last_frame).0, BLUE);
    }
}

#[test]
fn a_late_plugin_without_styles_changes_nothing() {
    let none = Styled {
        name: "none",
        css: None,
        priority: 0,
    };
    let run = run(
        || App::builder().plugin(red()).build(),
        |_| {},
        Some(none),
        &[Key::Char('r')],
    );
    assert_eq!(colors(&run.first_frame).0, RED);
    assert_eq!(colors(&run.last_frame).0, RED);
}

#[test]
fn late_styles_are_applied_once_in_priority_order() {
    // Two plugins registered before run: the lower priority comes later and
    // wins the tie, as with plugins registered with the builder
    let run = run(
        || App::builder().build(),
        |app| {
            let mut high = red();
            high.priority = 10;
            app.plugins_mut().register(blue());
            app.plugins_mut().register(high);
        },
        None,
        &[Key::Char('x')],
    );
    assert_eq!(colors(&run.first_frame).0, BLUE);
    assert_eq!(colors(&run.last_frame).0, BLUE);
}
