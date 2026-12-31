use crate::text::Buffer;
use crate::text::width::columns;
use crate::text::wrapping::lines;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Step {
    Left,
    Right,
    WordLeft,
    WordRight,
    LineStart,
    LineEnd,
    Up,
    Down,
}

impl Buffer {
    pub fn go(&mut self, step: Step, selects: bool, width: usize) -> bool {
        let selected = self.selection().filter(|_| !selects);
        let place = match (selected, step) {
            (Some(place), Step::Left) => place.start,
            (Some(place), Step::Right) => place.end,
            _ => self.after(step, width),
        };
        let moves = place != self.cursor || self.selection().is_some();
        self.move_to(place, selects);
        moves
    }

    pub fn after(&self, step: Step, width: usize) -> usize {
        let (before, after) = self.text.split_at(self.cursor);
        match step {
            Step::Left => before.char_indices().next_back().map_or(0, |(at, _)| at),
            Step::Right => self.cursor + after.chars().next().map_or(0, char::len_utf8),
            Step::WordLeft => {
                let word = before.trim_end();
                let start = word.rfind(char::is_whitespace);
                start.map_or(0, |at| {
                    at + word[at..].chars().next().map_or(1, char::len_utf8)
                })
            }
            Step::WordRight => {
                let space = after.len() - after.trim_start().len();
                let word = after[space..].find(char::is_whitespace);
                self.cursor + word.map_or(after.len(), |end| space + end)
            }
            Step::LineStart => before.rfind('\n').map_or(0, |at| at + 1),
            Step::LineEnd => self.cursor + after.find('\n').unwrap_or(after.len()),
            Step::Up => self.beside(width, -1),
            Step::Down => self.beside(width, 1),
        }
    }

    pub fn spot(&self, width: usize) -> (usize, usize) {
        let lines = lines(&self.text, width);
        let row = lines.partition_point(|line| line.start <= self.cursor) - 1;
        let before = &self.text[lines[row].start..self.cursor];
        (row, before.chars().map(columns).sum())
    }

    pub fn place_at(&self, row: usize, column: usize, width: usize) -> usize {
        let lines = lines(&self.text, width);
        let row = row.min(lines.len() - 1);
        let line = lines[row].clone();
        let written = &self.text[line.clone()];
        let goes_on = row + 1 < lines.len() && !written.ends_with('\n');
        let last = written.char_indices().next_back().map_or(0, |(at, _)| at);
        let text = if goes_on {
            &written[..last]
        } else {
            written.trim_end_matches('\n')
        };
        let mut wide = 0;
        for (at, c) in text.char_indices() {
            if wide + columns(c) > column {
                return line.start + at;
            }
            wide += columns(c);
        }
        line.start + text.len()
    }

    fn beside(&self, width: usize, way: isize) -> usize {
        let (row, column) = self.spot(width);
        let last = lines(&self.text, width).len() - 1;
        match row.checked_add_signed(way).filter(|row| *row <= last) {
            Some(row) => self.place_at(row, column, width),
            None => self.cursor,
        }
    }
}
