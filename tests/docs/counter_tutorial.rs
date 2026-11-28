//! The two programs in `docs/tutorials/02-counter.md` build, run headless and
//! quit on the `q` they list (#1641)
//!
//! `counter_tutorial/*.rs` are the tutorial's code fences with a `fn main`,
//! byte for byte; the first test keeps them that way.

use revue::event::Key;
use revue::testing::HeadlessRun;
use serial_test::serial;

const TUTORIAL: &str = include_str!("../../docs/tutorials/02-counter.md");
const BASIC: &str = include_str!("counter_tutorial/basic.rs");
const REACTIVE: &str = include_str!("counter_tutorial/reactive.rs");

mod basic {
    include!("counter_tutorial/basic.rs");

    pub fn run() -> Result<()> {
        main()
    }
}

mod reactive {
    include!("counter_tutorial/reactive.rs");

    pub fn run() -> Result<()> {
        main()
    }
}

/// The Rust code fences of the tutorial that hold a `fn main`, in order
fn programs() -> Vec<String> {
    let mut out = Vec::new();
    let mut current: Option<String> = None;
    for line in TUTORIAL.lines() {
        match current.as_mut() {
            Some(block) if line.starts_with("```") => {
                out.push(std::mem::take(block));
                current = None;
            }
            Some(block) => {
                block.push_str(line);
                block.push('\n');
            }
            None if line == "```rust" => current = Some(String::new()),
            None => {}
        }
    }
    out.retain(|block| block.contains("fn main"));
    out
}

#[test]
fn the_tested_files_are_the_tutorials_programs() {
    assert_eq!(programs(), [BASIC, REACTIVE]);
}

/// The line of `text` that starts with `Count:`, trimmed
fn count_line(text: &str) -> &str {
    text.lines()
        .map(str::trim)
        .find(|line| line.starts_with("Count:"))
        .unwrap_or_else(|| panic!("no count in\n{text}"))
}

#[test]
#[serial]
fn the_basic_counter_counts_and_quits_on_q() {
    let run = HeadlessRun::new(40, 6)
        .keys([Key::Char('+'), Key::Char('+'), Key::Char('-')])
        .keys([Key::Char('q')])
        .capture(basic::run);
    assert!(run.output.is_ok());
    assert_eq!(run.runs, 1);
    assert!(run.quit_by_app, "the script ran out before `q` quit it");
    assert_eq!(count_line(&run.first_text()), "Count: 0");
    assert_eq!(count_line(&run.last_text()), "Count: 1");
}

#[test]
#[serial]
fn the_basic_counter_quits_on_escape() {
    let run = HeadlessRun::new(40, 6)
        .keys([Key::Escape])
        .capture(basic::run);
    assert!(run.output.is_ok());
    assert!(run.quit_by_app, "the script ran out before Escape quit it");
}

#[test]
#[serial]
fn the_reactive_counter_counts_resets_and_quits_on_q() {
    let run = HeadlessRun::new(40, 6)
        .keys([Key::Char('+'), Key::Up, Key::Char('r'), Key::Char('+')])
        .keys([Key::Char('q')])
        .capture(reactive::run);
    assert!(run.output.is_ok());
    assert_eq!(run.runs, 1);
    assert!(run.quit_by_app, "the script ran out before `q` quit it");
    assert_eq!(count_line(&run.first_text()), "Count: 0");
    assert_eq!(count_line(&run.last_text()), "Count: 1");
}
