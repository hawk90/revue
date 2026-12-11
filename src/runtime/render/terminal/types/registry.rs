//! What the screen shows, kept so the next frame is diffed against it: its
//! cells' hyperlinks and escape sequences live in the terminal's own
//! registry (#1761)

use std::io::Write;

use super::Terminal;
use crate::render::{diff, Buffer, Cell};

/// The fewest hyperlinks and escape sequences the current buffer holds
/// before [`Terminal::prune_registries`] rebuilds its registries
pub(crate) const PRUNE_FLOOR: usize = 1024;

impl<W: Write> Terminal<W> {
    /// Record that the screen shows `cell` of `buffer` at (`x`, `y`).
    ///
    /// A cell names its hyperlink and escape sequence by an id in
    /// `buffer`'s registry, and the next buffer numbers its own, so the ids
    /// are moved into the current buffer's registry: a later diff then
    /// compares what they say, not ids that resolve to nothing (#1761).
    pub(crate) fn remember(&mut self, x: u16, y: u16, mut cell: Cell, buffer: &Buffer) {
        cell.hyperlink_id = cell
            .hyperlink_id
            .and_then(|id| buffer.get_hyperlink(id))
            .map(|url| self.current.register_hyperlink(url));
        cell.sequence_id = cell
            .sequence_id
            .and_then(|id| buffer.get_sequence(id))
            .map(|seq| self.current.register_sequence(seq));
        self.current.set(x, y, cell);
    }

    /// Whether the screen shows `cell` of `buffer` at (`x`, `y`)
    pub(crate) fn shows(&self, x: u16, y: u16, cell: &Cell, buffer: &Buffer) -> bool {
        self.current
            .get(x, y)
            .is_some_and(|shown| diff::same_cell(&self.current, shown, buffer, cell))
    }

    /// Drop the hyperlinks and escape sequences no cell on screen names any
    /// more. [`remember`](Self::remember) adds every one drawn, so a long
    /// run of different links would grow the registries without end; they
    /// are rebuilt from the screen once they hold twice what it showed at
    /// the last rebuild.
    pub(crate) fn prune_registries(&mut self) {
        let held = self.current.hyperlinks().len() + self.current.sequences().len();
        if held <= self.prune_at {
            return;
        }
        let links = self.current.hyperlinks().to_vec();
        let sequences = self.current.sequences().to_vec();
        self.current.clear_hyperlinks();
        self.current.clear_sequences();
        for y in 0..self.current.height() {
            for x in 0..self.current.width() {
                let Some(cell) = self.current.get(x, y).copied() else {
                    continue;
                };
                let link = cell
                    .hyperlink_id
                    .and_then(|id| links.get(id as usize))
                    .map(|url| self.current.register_hyperlink(url.as_str()));
                let sequence = cell
                    .sequence_id
                    .and_then(|id| sequences.get(id as usize))
                    .map(|seq| self.current.register_sequence(seq.as_str()));
                if let Some(cell) = self.current.get_mut(x, y) {
                    cell.hyperlink_id = link;
                    cell.sequence_id = sequence;
                }
            }
        }
        let live = self.current.hyperlinks().len() + self.current.sequences().len();
        self.prune_at = (2 * live).max(PRUNE_FLOOR);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::render::cell::Modifier;

    /// The bytes `draw` makes the terminal write
    fn written(
        terminal: &mut Terminal<Vec<u8>>,
        draw: impl FnOnce(&mut Terminal<Vec<u8>>),
    ) -> String {
        let before = terminal.writer().len();
        draw(terminal);
        String::from_utf8_lossy(&terminal.writer()[before..]).into_owned()
    }

    /// The caret's cells are compared with the screen by what their links
    /// say too: here both frames number their link 0 (#1761)
    #[test]
    fn a_caret_over_another_link_under_the_same_id_writes_it() {
        let mut terminal = Terminal::with_size(Vec::new(), 10, 2);
        let mut first = Buffer::new(10, 2);
        first.put_hyperlink(0, 0, "x", "https://example.com/a", None, None);
        terminal.render(&first).unwrap();

        let mut next = Buffer::new(10, 2);
        next.put_hyperlink(0, 0, "x", "https://example.com/b", None, None);
        let under = [*next.get(0, 0).unwrap()];
        next.get_mut(0, 0).unwrap().modifier = Modifier::REVERSE;
        next.set_caret(0, 0, &under);
        assert_eq!(under[0].hyperlink_id, first.get(0, 0).unwrap().hyperlink_id);

        let out = written(&mut terminal, |t| t.render(&next).unwrap());
        assert!(out.contains("https://example.com/b"), "{out:?}");
        assert_eq!(written(&mut terminal, |t| t.render(&next).unwrap()), "");
    }

    /// Links that left the screen are dropped, so the registry stays near
    /// what the screen shows
    #[test]
    fn the_screen_keeps_only_the_links_it_shows() {
        let mut terminal = Terminal::with_size(Vec::new(), 10, 2);
        for n in 0..5 * PRUNE_FLOOR {
            let mut buffer = Buffer::new(10, 2);
            buffer.put_hyperlink(0, 0, "x", &format!("https://example.com/{n}"), None, None);
            buffer.put_sequence(0, 1, &format!("\x1b]66;s=2;{n}\x07"), 2, 1);
            terminal.render(&buffer).unwrap();
            let held = terminal.current.hyperlinks().len() + terminal.current.sequences().len();
            assert!(held <= PRUNE_FLOOR, "frame {n}: {held} held");
        }
        assert_eq!(terminal.prune_at, PRUNE_FLOOR);
    }
}
