mod keys;
mod moving;
#[cfg(test)]
mod tests;

use std::ops::Range;

pub use moving::Step;

const MOST_UNDONE: usize = 60;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
struct Moment {
    text: String,
    cursor: usize,
}

#[derive(Debug, Default)]
pub struct Buffer {
    text: String,
    cursor: usize,
    anchor: Option<usize>,
    undone: Vec<Moment>,
    types: bool,
}

impl Buffer {
    pub fn text(&self) -> &str {
        &self.text
    }

    pub fn is_empty(&self) -> bool {
        self.text.trim().is_empty()
    }

    pub fn cursor(&self) -> usize {
        self.cursor
    }

    pub fn selection(&self) -> Option<Range<usize>> {
        let anchor = self.anchor.filter(|anchor| *anchor != self.cursor)?;
        Some(anchor.min(self.cursor)..anchor.max(self.cursor))
    }

    pub fn selected(&self) -> Option<&str> {
        self.selection().map(|place| &self.text[place])
    }

    pub fn set(&mut self, text: impl Into<String>) {
        self.keep(false);
        self.text = text.into();
        self.cursor = self.text.len();
        self.anchor = None;
    }

    pub fn take(&mut self) -> String {
        let text = std::mem::take(&mut self.text);
        *self = Self::default();
        text
    }

    pub fn write(&mut self, text: &str) {
        self.keep(text.chars().count() == 1 && !text.starts_with(char::is_whitespace));
        let place = self.selection().unwrap_or(self.cursor..self.cursor);
        self.replace(place, text);
    }

    pub fn put(&mut self, place: Range<usize>, text: &str) {
        self.keep(false);
        self.replace(place, text);
    }

    pub fn erase(&mut self, step: Step) {
        self.keep(false);
        let place = self.selection().unwrap_or_else(|| {
            let other = self.after(step, 1);
            self.cursor.min(other)..self.cursor.max(other)
        });
        self.replace(place, "");
    }

    pub fn select_all(&mut self) {
        self.anchor = Some(0);
        self.cursor = self.text.len();
    }

    pub fn undo(&mut self) {
        if let Some(before) = self.undone.pop() {
            (self.text, self.cursor) = (before.text, before.cursor);
            self.anchor = None;
            self.types = false;
        }
    }

    pub fn point_at(&mut self, place: usize, selects: bool) {
        self.move_to(place, selects);
    }

    fn move_to(&mut self, place: usize, selects: bool) {
        self.types = false;
        self.anchor = selects.then(|| self.anchor.unwrap_or(self.cursor));
        self.cursor = place.min(self.text.len());
    }

    fn replace(&mut self, place: Range<usize>, text: &str) {
        self.cursor = place.start + text.len();
        self.text.replace_range(place, text);
        self.anchor = None;
    }

    fn keep(&mut self, types: bool) {
        let goes_on = types && self.types && self.selection().is_none();
        self.types = types;
        if goes_on {
            return;
        }
        if self.undone.len() == MOST_UNDONE {
            self.undone.remove(0);
        }
        self.undone.push(Moment {
            text: self.text.clone(),
            cursor: self.cursor,
        });
    }
}
