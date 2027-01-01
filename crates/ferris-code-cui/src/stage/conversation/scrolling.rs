use crate::desk::BlockKey;
use crate::stage::conversation::Conversation;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Anchor {
    key: BlockKey,
    inside: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Scroll {
    Lines(i32),
    Pages(i32),
    Start,
    End,
}

impl Conversation {
    pub fn first_row(&self) -> usize {
        let last = self.last_start();
        let anchor = self.anchor.and_then(|anchor| {
            let start = self.cells.start_of(anchor.key)?;
            Some(start + anchor.inside)
        });
        anchor.map_or(last, |row| row.min(last))
    }

    pub fn is_at_start(&self) -> bool {
        self.first_row() == 0
    }

    pub fn scroll(&mut self, scroll: Scroll) {
        let page = self.area.height.saturating_sub(2).max(1) as i32;
        let first = self.first_row() as i32;
        let wanted = match scroll {
            Scroll::Lines(lines) => first + lines,
            Scroll::Pages(pages) => first + pages * page,
            Scroll::Start => 0,
            Scroll::End => i32::MAX,
        };
        self.show_from(usize::try_from(wanted).unwrap_or(0));
    }

    pub fn point_at_the_bar(&mut self, y: i32) {
        let height = self.area.height.max(1);
        let part = (y - self.area.top).clamp(0, height as i32) as usize;
        self.show_from(self.count() * part / height);
    }

    fn show_from(&mut self, row: usize) {
        let is_end = row >= self.last_start();
        let place = self.cells.place_of(row).filter(|_| !is_end);
        self.anchor = place.map(|(key, inside)| Anchor { key, inside });
    }

    fn last_start(&self) -> usize {
        self.count().saturating_sub(self.area.height)
    }

    pub(super) fn bar(&self) -> Option<(i32, i32)> {
        let (count, height) = (self.count(), self.area.height);
        if count <= height || height == 0 {
            return None;
        }
        let long = (height * height / count).max(1);
        let place = self.first_row() * (height - long) / self.last_start().max(1);
        Some((place as i32, long as i32))
    }
}
