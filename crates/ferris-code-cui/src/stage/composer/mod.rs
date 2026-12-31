mod history;
mod keys;
mod painting;
mod suggestions;
#[cfg(test)]
mod tests;

use std::time::Instant;

use appcui::graphics::Rect;
use common::client::suggestions::SuggestionList;

use crate::desk::{Action, Desk};
use crate::stage::composer::history::History;
use crate::stage::composer::suggestions::Entry;
use crate::text::Buffer;
use crate::text::wrapping::lines;

const MOST_ROWS: usize = 10;
const MOST_ENTRIES: usize = 7;
const AROUND: u32 = 3;
const BEFORE: i32 = 3;

#[derive(Debug, PartialEq)]
pub enum Outcome {
    Ignored,
    Taken,
    Does(Action),
}

#[derive(Default)]
pub struct Composer {
    buffer: Buffer,
    history: History,
    list: SuggestionList,
    entries: Vec<Entry>,
    area: Rect,
    first_row: usize,
    space: u32,
    last_key: Option<Instant>,
}

impl Composer {
    pub fn is_empty(&self) -> bool {
        self.buffer.is_empty()
    }

    pub fn selected(&self) -> Option<&str> {
        self.buffer.selected()
    }

    pub fn breathe(&mut self, has_room: bool) {
        self.space = u32::from(has_room);
    }

    pub fn clear(&mut self) {
        self.buffer.set("");
        self.list.close();
    }

    pub fn give_back(&mut self, text: String) {
        let draft = self.buffer.take();
        let text = match draft.trim() {
            "" => text,
            draft => format!("{text}\n{draft}"),
        };
        self.buffer.set(text);
    }

    pub fn height(&self, width: u32) -> u32 {
        let rows = lines(self.buffer.text(), inside(width)).len();
        let shown = self.entries.len().min(MOST_ENTRIES);
        let entries = if self.list.open { shown } else { 0 };
        (rows.min(MOST_ROWS) + entries) as u32 + AROUND + self.space
    }

    pub fn lay_out(&mut self, desk: &Desk, rect: Rect) {
        self.area = rect;
        self.follow(desk);
        let (row, _) = self.buffer.spot(inside(rect.width()));
        let last = row.saturating_sub(MOST_ROWS - 1);
        self.first_row = self.first_row.clamp(last, row);
    }
}

fn inside(width: u32) -> usize {
    (width as usize).saturating_sub(2 * BEFORE as usize).max(4)
}
