mod choosing;
mod content;
mod painting;
#[cfg(test)]
mod tests;

use appcui::graphics::{Point, Rect};
use common::{Ask, AskId};

use crate::desk::Desk;
use crate::text::{Buffer, Row};

const EDGES: usize = 2;
const BEFORE: i32 = 3;
const HINT: usize = 2;
const SETTLES: f64 = 0.5;

#[derive(Default)]
pub struct Card {
    ask: Option<AskId>,
    since: f64,
    selected: usize,
    words: Buffer,
    body: Vec<Row>,
    waits: bool,
    width: u32,
    first: usize,
    options: Vec<String>,
    own_words: &'static str,
    area: Rect,
}

pub fn wanted(desk: &Desk) -> Option<&Ask> {
    desk.talk()?.asks.first()
}

impl Card {
    pub fn attend(&mut self, desk: &Desk, width: u32) -> bool {
        let Some(ask) = wanted(desk) else {
            self.ask = None;
            return false;
        };
        let is_new = self.ask != Some(ask.id);
        if is_new {
            *self = Self {
                ask: Some(ask.id),
                since: desk.now(),
                ..Self::default()
            };
            (self.options, self.own_words) = content::options(ask);
        }
        if is_new || self.waits || self.width != width {
            let page = content::body(desk, ask, inside(width));
            (self.body, self.waits) = (page.rows, page.is_waiting);
            self.width = width;
        }
        true
    }

    pub fn height(&self, most: u32) -> u32 {
        let whole = self.body.len() + self.fixed();
        (whole as u32).min(most)
    }

    pub fn lay_out(&mut self, rect: Rect) {
        self.area = rect;
        self.first = self.first.min(self.last_first());
    }

    pub fn is_long(&self) -> bool {
        self.last_first() > 0
    }

    pub fn holds(&self, x: i32, y: i32) -> bool {
        self.area.contains(Point::new(x, y))
    }

    fn fixed(&self) -> usize {
        EDGES + 1 + self.options.len() + 1 + HINT
    }

    fn body_height(&self) -> usize {
        (self.area.height() as usize).saturating_sub(self.fixed())
    }

    fn last_first(&self) -> usize {
        self.body.len().saturating_sub(self.body_height())
    }

    fn has_settled(&self, desk: &Desk) -> bool {
        desk.now() - self.since >= SETTLES
    }
}

fn inside(width: u32) -> usize {
    (width as usize).saturating_sub(2 * BEFORE as usize).max(4)
}
