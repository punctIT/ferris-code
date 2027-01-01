mod cells;
mod painting;
pub mod rows;
mod scrolling;
mod selection;
#[cfg(test)]
mod tests;

use std::ops::Range;
use std::rc::Rc;

use appcui::graphics::Rect;

use crate::desk::{Action, Desk};
use crate::stage::conversation::cells::{Cells, Seen};
use crate::stage::conversation::scrolling::Anchor;
use crate::stage::conversation::selection::Selection;

pub use scrolling::Scroll;

const SIDE: i32 = 3;
const WIDEST: u32 = 116;

#[derive(Default)]
pub struct Conversation {
    cells: Cells,
    seen: Option<Seen>,
    anchor: Option<Anchor>,
    area: Area,
    selection: Option<Selection>,
    pointed: Option<usize>,
    below: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
struct Area {
    left: i32,
    top: i32,
    width: usize,
    height: usize,
    edge: i32,
}

impl Area {
    fn of(rect: Rect) -> Self {
        let (left, width) = Conversation::column(rect.width());
        Self {
            left: rect.left() + left,
            top: rect.top(),
            width,
            height: rect.height() as usize,
            edge: rect.right(),
        }
    }

    fn holds(self, y: i32) -> bool {
        (self.top..self.top + self.height as i32).contains(&y)
    }
}

impl Conversation {
    pub fn column(width: u32) -> (i32, usize) {
        let wide = width.saturating_sub(2 * SIDE as u32);
        let inside = wide.min(WIDEST);
        (SIDE + (wide - inside) as i32 / 2, inside as usize)
    }

    pub fn is_on_the_bar(&self, x: i32, y: i32) -> bool {
        self.area.holds(y) && x == self.area.edge && self.bar().is_some()
    }

    pub fn beyond(&self, y: i32) -> Option<i32> {
        let bottom = self.area.top + self.area.height as i32;
        match y {
            y if y < self.area.top => Some(-1),
            y if y >= bottom => Some(1),
            _ => None,
        }
    }

    pub fn on_screen(&self) -> Range<i32> {
        self.area.top..self.area.top + self.area.height as i32
    }

    pub fn foot(&self) -> Option<(i32, i32)> {
        let row = self.cells.count() as i32 - self.first_row() as i32;
        (self.below > 0).then_some((self.area.left, self.area.top + row + 1))
    }

    pub fn lay_out(&mut self, desk: &Desk, rect: Rect, below: usize) {
        self.area = Area::of(rect);
        self.below = below;
        let seen = Seen::now(desk, self.area.width);
        if self.seen == Some(seen) && !self.cells.any_waits() {
            return;
        }
        let is_another = self
            .seen
            .is_none_or(|before| before.session != seen.session);
        if is_another {
            *self = Self {
                area: self.area,
                below,
                ..Self::default()
            };
        }
        self.cells.lay_out(desk, self.area.width);
        self.seen = Some(seen);
    }

    pub fn act_at(&self, x: i32, y: i32) -> Option<Rc<Action>> {
        let row = self.cells.row(self.row_at(y)?)?;
        let column = usize::try_from(x - self.area.left).ok()?;
        row.act_at(column)
            .filter(|_| column < self.area.width)
            .cloned()
    }

    fn count(&self) -> usize {
        self.cells.count() + self.below
    }

    fn row_at(&self, y: i32) -> Option<usize> {
        let inside = self.area.holds(y).then(|| y - self.area.top)?;
        let row = self.first_row() + inside as usize;
        (row < self.cells.count()).then_some(row)
    }
}
