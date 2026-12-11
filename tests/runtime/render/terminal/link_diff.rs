//! A terminal writes a hyperlink or escape-sequence cell again only when what
//! it says changed (#1761).
//!
//! Each buffer numbers its links and sequences in its own registry. The
//! terminal kept the ids of the cells it drew but not what they named, so a
//! diff against what is on screen saw every such cell as changed and wrote
//! it on every render.

use revue::layout::Rect;
use revue::render::{Buffer, Terminal};

const W: u16 = 20;
const H: u16 = 4;

fn linked(url: &str) -> Buffer {
    let mut buffer = Buffer::new(W, H);
    buffer.put_hyperlink(0, 0, "docs", url, None, None);
    buffer
}

/// The bytes `draw` makes the terminal write
fn written(terminal: &mut Terminal<Vec<u8>>, draw: impl FnOnce(&mut Terminal<Vec<u8>>)) -> String {
    let before = terminal.writer().len();
    draw(terminal);
    String::from_utf8_lossy(&terminal.writer()[before..]).into_owned()
}

#[test]
fn a_hyperlink_rendered_again_writes_nothing() {
    let buffer = linked("https://example.com/a");
    let mut terminal = Terminal::with_size(Vec::new(), W, H);
    let first = written(&mut terminal, |t| t.render(&buffer).unwrap());
    assert!(first.contains("https://example.com/a"), "{first:?}");

    assert_eq!(written(&mut terminal, |t| t.render(&buffer).unwrap()), "");
}

#[test]
fn a_hyperlink_rendered_again_through_dirty_rects_writes_nothing() {
    let buffer = linked("https://example.com/a");
    let mut terminal = Terminal::with_size(Vec::new(), W, H);
    let dirty = [Rect::new(0, 0, W, 1)];
    terminal.render_dirty(&buffer, &dirty).unwrap();

    assert_eq!(
        written(&mut terminal, |t| t.render_dirty(&buffer, &dirty).unwrap()),
        ""
    );
}

#[test]
fn a_hyperlink_after_a_forced_redraw_writes_nothing() {
    let buffer = linked("https://example.com/a");
    let mut terminal = Terminal::with_size(Vec::new(), W, H);
    terminal.force_redraw(&buffer).unwrap();

    assert_eq!(written(&mut terminal, |t| t.render(&buffer).unwrap()), "");
}

#[test]
fn an_escape_sequence_rendered_again_writes_nothing() {
    let mut buffer = Buffer::new(W, H);
    buffer.put_sequence(0, 0, "\x1b]66;s=2;AB\x07", 2, 1);
    let mut terminal = Terminal::with_size(Vec::new(), W, H);
    let first = written(&mut terminal, |t| t.render(&buffer).unwrap());
    assert!(first.contains("\x1b]66;s=2;AB\x07"), "{first:?}");

    assert_eq!(written(&mut terminal, |t| t.render(&buffer).unwrap()), "");
}

/// The next frame is a new buffer: the same link under another id is the
/// same link
#[test]
fn the_same_link_under_another_id_writes_nothing() {
    let mut terminal = Terminal::with_size(Vec::new(), W, H);
    terminal.render(&linked("https://example.com/a")).unwrap();

    let mut next = Buffer::new(W, H);
    next.register_hyperlink("https://example.com/unused");
    next.put_hyperlink(0, 0, "docs", "https://example.com/a", None, None);
    assert_ne!(next.get(0, 0).unwrap().hyperlink_id, Some(0));

    assert_eq!(written(&mut terminal, |t| t.render(&next).unwrap()), "");
}

/// ... and another link under the same id is another link
#[test]
fn another_link_under_the_same_id_is_written() {
    let mut terminal = Terminal::with_size(Vec::new(), W, H);
    terminal.render(&linked("https://example.com/a")).unwrap();

    let out = written(&mut terminal, |t| {
        t.render(&linked("https://example.com/b")).unwrap()
    });
    assert!(out.contains("https://example.com/b"), "{out:?}");
}

/// The terminal forgets the links and sequences that left the screen; those
/// that stay are still known after that, and not written again. They first
/// show up a few frames in, so they do not keep the ids they had.
#[test]
fn what_stays_on_screen_survives_thousands_of_other_links() {
    const STAY_LINK: &str = "https://example.com/stay";
    const STAY_SEQUENCE: &str = "\x1b]66;s=2;ST\x07";
    let mut terminal = Terminal::with_size(Vec::new(), W, H);
    for n in 0..3000 {
        let mut buffer = Buffer::new(W, H);
        let url = format!("https://example.com/{n}");
        buffer.put_hyperlink(0, 0, "next", &url, None, None);
        let sequence = format!("\x1b]66;s=2;{n}\x07");
        buffer.put_sequence(0, 1, &sequence, 2, 1);
        if n >= 10 {
            buffer.put_hyperlink(0, 2, "stay", STAY_LINK, None, None);
            buffer.put_sequence(0, 3, STAY_SEQUENCE, 2, 1);
        }

        let out = written(&mut terminal, |t| t.render(&buffer).unwrap());
        assert!(out.contains(&url), "frame {n}: {out:?}");
        assert!(out.contains(&sequence), "frame {n}: {out:?}");
        if n > 10 {
            assert!(
                !out.contains(STAY_LINK),
                "frame {n} wrote the link that stayed: {out:?}"
            );
            assert!(
                !out.contains(STAY_SEQUENCE),
                "frame {n} wrote the sequence that stayed: {out:?}"
            );
        }
        assert_eq!(
            written(&mut terminal, |t| t.render(&buffer).unwrap()),
            "",
            "frame {n} drawn again"
        );
    }
}
