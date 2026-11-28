//! `HeadlessRun`: a program's own `main` runs against a buffer and a script
//! of events, without the process terminal (#1165)

use revue::core::app::App;
use revue::event::{Event, Key, KeyEvent};
use revue::testing::HeadlessRun;
use revue::widget::{RenderContext, View};
use std::cell::Cell;
use std::rc::Rc;

/// Shows how many keys it has seen, and the screen width on the second row
struct Keys(usize);

impl View for Keys {
    fn render(&self, ctx: &mut RenderContext) {
        ctx.draw_text(
            0,
            0,
            &format!("keys {}", self.0),
            revue::style::Color::WHITE,
        );
        let width = ctx.area.width.to_string();
        ctx.draw_text(0, 1, &width, revue::style::Color::WHITE);
    }
}

/// An app that counts keys, quits on `q`, and records every event it got
fn counting_main(seen: Rc<Cell<usize>>, ticks: Rc<Cell<usize>>) -> revue::Result<()> {
    App::builder()
        .build()
        .run(Keys(0), move |event, view, app| match event {
            Event::Key(key) => {
                seen.set(seen.get() + 1);
                if key.key == Key::Char('q') {
                    app.quit();
                    return false;
                }
                view.0 += 1;
                true
            }
            Event::Tick => {
                ticks.set(ticks.get() + 1);
                false
            }
            _ => false,
        })
}

fn row(buffer: &revue::render::Buffer, y: u16) -> String {
    (0..buffer.width())
        .map(|x| buffer.get(x, y).map_or(' ', |cell| cell.symbol))
        .collect::<String>()
        .trim_end()
        .to_string()
}

#[test]
fn the_script_reaches_the_handler_in_order_and_the_run_ends_with_it() {
    let (seen, ticks) = (Rc::new(Cell::new(0)), Rc::new(Cell::new(0)));
    let (s, t) = (seen.clone(), ticks.clone());
    let run = HeadlessRun::new(10, 2)
        .ticks(2)
        .keys([Key::Char('a'), Key::Char('b')])
        .ticks(1)
        .capture(move || counting_main(s, t));

    assert!(run.output.is_ok());
    assert_eq!(run.runs, 1);
    assert_eq!(
        (seen.get(), ticks.get()),
        (2, 3),
        "every event, nothing else"
    );
    let first = run.first_frame.as_ref().unwrap();
    let last = run.last_frame.as_ref().unwrap();
    assert_eq!((first.width(), first.height()), (10, 2));
    assert_eq!(row(first, 0), "keys 0");
    assert_eq!(row(first, 1), "10");
    assert_eq!(row(last, 0), "keys 2");
    assert_eq!(run.first_text(), "keys 0\n10");
    assert_eq!(run.last_text(), "keys 2\n10");
}

#[test]
fn quitting_drops_the_rest_of_the_script() {
    let (seen, ticks) = (Rc::new(Cell::new(0)), Rc::new(Cell::new(0)));
    let (s, t) = (seen.clone(), ticks.clone());
    let run = HeadlessRun::new(10, 2)
        .keys([Key::Char('a'), Key::Char('q'), Key::Char('b')])
        .ticks(5)
        .capture(move || counting_main(s, t));

    assert!(run.output.is_ok());
    assert_eq!((seen.get(), ticks.get()), (2, 0));
    assert_eq!(run.last_text(), "keys 1\n10");
}

#[test]
fn an_empty_script_draws_one_frame_and_ends() {
    let (seen, ticks) = (Rc::new(Cell::new(0)), Rc::new(Cell::new(0)));
    let (s, t) = (seen.clone(), ticks.clone());
    let run = HeadlessRun::new(10, 2).capture(move || counting_main(s, t));

    assert!(run.output.is_ok());
    assert_eq!(run.runs, 1);
    assert_eq!((seen.get(), ticks.get()), (0, 0));
    assert_eq!(run.first_text(), "keys 0\n10");
    assert_eq!(run.last_text(), run.first_text());
}

#[test]
fn a_scripted_resize_changes_the_screen() {
    let run = HeadlessRun::new(10, 2)
        .events([Event::Resize(30, 3)])
        .capture(|| App::builder().build().run(Keys(0), |_, _, _| false));

    assert!(run.output.is_ok());
    let last = run.last_frame.unwrap();
    assert_eq!((last.width(), last.height()), (30, 3));
    assert_eq!(row(&last, 1), "30");
    assert_eq!(run.first_frame.unwrap().width(), 10);
}

#[test]
fn a_zero_size_screen_runs_and_shows_nothing() {
    let run = HeadlessRun::new(0, 0)
        .keys([Key::Char('a')])
        .capture(|| App::builder().build().run(Keys(0), |_, _, _| true));

    assert!(run.output.is_ok());
    assert_eq!(run.runs, 1);
    assert_eq!(run.first_text(), "");
    assert_eq!(run.last_text(), "");
}

#[test]
fn run_with_handler_takes_the_same_path() {
    let run = HeadlessRun::new(10, 2)
        .events([Event::Key(KeyEvent::new(Key::Char('x')))])
        .capture(|| {
            App::builder().build().run_with_handler(Keys(0), |_, view| {
                view.0 += 1;
                true
            })
        });

    assert!(run.output.is_ok());
    assert_eq!(run.last_text(), "keys 1\n10");
}

#[test]
fn every_run_gets_the_whole_script_and_the_frames_span_them() {
    let run = HeadlessRun::new(10, 2)
        .keys([Key::Char('a')])
        .capture(|| -> revue::Result<()> {
            App::builder().build().run(Keys(0), |_, _, _| false)?;
            App::builder().build().run(Keys(5), |_, view, _| {
                view.0 += 1;
                true
            })
        });

    assert!(run.output.is_ok());
    assert_eq!(run.runs, 2);
    assert_eq!(
        run.first_text(),
        "keys 0\n10",
        "the first run's first frame"
    );
    assert_eq!(run.last_text(), "keys 6\n10", "the last run's last frame");
}

#[test]
fn nothing_ran_means_no_frames() {
    let run = HeadlessRun::new(10, 2).capture(|| 7);
    assert_eq!(run.output, 7);
    assert_eq!(run.runs, 0);
    assert!(run.first_frame.is_none() && run.last_frame.is_none());
    assert_eq!(run.first_text(), "");
}

#[test]
fn an_inner_capture_keeps_its_frames_and_the_outer_run_is_back_after_it() {
    let outer = HeadlessRun::new(12, 2).capture(|| {
        let inner = HeadlessRun::new(10, 2).keys([Key::Char('a')]).capture(|| {
            App::builder().build().run(Keys(0), |_, view, _| {
                view.0 += 1;
                true
            })
        });
        assert_eq!(inner.runs, 1);
        assert_eq!(inner.last_text(), "keys 1\n10");
        App::builder().build().run(Keys(0), |_, _, _| false)
    });

    assert!(outer.output.is_ok());
    assert_eq!(outer.runs, 1, "the inner run is not counted here");
    assert_eq!(outer.last_text(), "keys 0\n12", "the outer size and script");
}
