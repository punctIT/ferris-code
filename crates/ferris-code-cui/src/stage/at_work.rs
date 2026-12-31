use appcui::graphics::Surface;
use common::client::words::{doing, elapsed};

use crate::desk::{Action, Desk};
use crate::ferris::tiny;
use crate::look::{colors, ink};
use crate::stage::conversation::Conversation;
use crate::text::width::{cut, width_of};
use crate::text::{Row, Run};

pub const ROWS: usize = 2;

const HIS_ROOM: u32 = 3;
const BEFORE: usize = (tiny::WIDTH + HIS_ROOM) as usize + 2;
const GAP: &str = "  ";

#[derive(Default)]
pub struct AtWork {
    line: Option<Row>,
    status: (i32, i32),
}

impl AtWork {
    pub fn of(desk: &Desk, status: (i32, i32), width: usize) -> Self {
        let Some(talk) = desk.talk().filter(|talk| talk.is_busy()) else {
            return Self::default();
        };
        let p = colors();
        let now = desk.now();
        let model = desk.store.model(&desk.choice().model);
        let words = doing(talk, now, model.is_some_and(|model| model.draws), false);
        let since = talk.busy_since.map(|since| (now - since).max(0.0) as u64);
        let took = since.map_or_else(String::new, |secs| format!("{} · ", elapsed(secs)));
        let stop = "esc to stop";
        let taken = BEFORE + GAP.len() + width_of(&took) + width_of(stop);
        let line = Row::new(vec![
            Run::new(" ".repeat(BEFORE), ink(p.muted)).doing(Action::Poke),
            Run::new(cut(&words, width.saturating_sub(taken)), ink(p.text)),
            Run::new(GAP, ink(p.muted)),
            Run::new(took, ink(p.muted)),
            Run::new(stop, ink(p.disabled)).doing(Action::Interrupt),
        ]);
        Self {
            line: Some(line),
            status,
        }
    }

    pub fn width(&self) -> usize {
        self.line.as_ref().map_or(0, Row::width)
    }

    pub fn act_at(&self, conversation: &Conversation, (x, y): (i32, i32)) -> Option<Action> {
        let (left, top) = self.place(conversation);
        let column = usize::try_from(x - left).ok().filter(|_| y == top)?;
        let act = self.line.as_ref()?.act_at(column)?;
        Some((**act).clone())
    }

    pub fn paint(&self, surface: &mut Surface, desk: &Desk, conversation: &Conversation) {
        let Some(line) = &self.line else {
            return;
        };
        let (left, top) = self.place(conversation);
        line.paint(surface, left, top, line.width() as u32);
        tiny::paint(surface, desk, (left, top), HIS_ROOM);
    }

    fn place(&self, conversation: &Conversation) -> (i32, i32) {
        let foot = conversation.foot();
        let is_seen = |(_, top): &(i32, i32)| conversation.on_screen().contains(top);
        foot.filter(is_seen).unwrap_or(self.status)
    }
}
