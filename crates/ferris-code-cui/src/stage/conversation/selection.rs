use crate::stage::conversation::Conversation;
use crate::text::Row;
use crate::text::width::columns;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Spot {
    pub row: usize,
    pub column: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Selection {
    start: Spot,
    end: Spot,
}

impl Selection {
    fn ordered(self) -> (Spot, Spot) {
        (self.start.min(self.end), self.start.max(self.end))
    }

    fn is_empty(self) -> bool {
        self.start == self.end
    }

    pub fn columns_of(self, row: usize, gutter: usize) -> Option<(usize, usize)> {
        let (first, last) = self.ordered();
        if self.is_empty() || !(first.row..=last.row).contains(&row) {
            return None;
        }
        let from = if row == first.row { first.column } else { 0 };
        let to = if row == last.row {
            last.column + 1
        } else {
            usize::MAX
        };
        let from = from.max(gutter);
        (from < to).then_some((from, to))
    }
}

impl Conversation {
    pub fn starts_selecting(&mut self, x: i32, y: i32) {
        self.selection = self.spot(x, y).map(|start| Selection { start, end: start });
    }

    pub fn selects_to(&mut self, x: i32, y: i32) {
        let bottom = self.area.top + self.area.height as i32 - 1;
        let spot = self.spot(x, y.clamp(self.area.top, bottom.max(self.area.top)));
        if let (Some(selection), Some(end)) = (&mut self.selection, spot) {
            selection.end = end;
        }
    }

    pub fn has_selection(&self) -> bool {
        self.selection
            .is_some_and(|selection| !selection.is_empty())
    }

    pub fn forget_selection(&mut self) {
        self.selection = None;
    }

    pub fn selected(&self) -> Option<String> {
        let selection = self.selection.filter(|selection| !selection.is_empty())?;
        let (first, last) = selection.ordered();
        let empty = Row::default();
        let mut text = String::new();
        for row in first.row..=last.row {
            let line = self.cells.row(row).unwrap_or(&empty);
            if let Some((from, to)) = selection.columns_of(row, line.gutter.into()) {
                text += part(&line.text(), from, to).trim_end();
            }
            if row < last.row {
                text += line.goes_on.unwrap_or("\n");
            }
        }
        let text = text.trim_matches('\n').to_owned();
        (!text.is_empty()).then_some(text)
    }

    fn spot(&self, x: i32, y: i32) -> Option<Spot> {
        let last = self.cells.count().checked_sub(1)?;
        let inside = usize::try_from(y - self.area.top).ok()?;
        let row = (self.first_row() + inside).min(last);
        let column = usize::try_from(x - self.area.left).unwrap_or(0);
        Some(Spot { row, column })
    }
}

fn part(text: &str, from: usize, to: usize) -> &str {
    let mut wide = 0;
    let (mut start, mut end) = (text.len(), text.len());
    for (at, c) in text.char_indices() {
        if wide >= from && start == text.len() {
            start = at;
        }
        if wide >= to {
            end = at;
            break;
        }
        wide += columns(c);
    }
    &text[start.min(end)..end]
}
