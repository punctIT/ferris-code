use std::collections::HashMap;
use std::rc::Rc;

use common::client::store::OpenSession;
use common::{Block, Message, MessageId, Role, SessionId};

use crate::desk::{BlockKey, Desk};
use crate::look::{colors, ink};
use crate::stage::conversation::rows::{self, Place};
use crate::text::Row;

const CHANGED_FILES: usize = usize::MAX;
const MORE_ABOVE: usize = usize::MAX - 1;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Seen {
    pub session: Option<SessionId>,
    count: u64,
    width: usize,
}

impl Seen {
    pub fn now(desk: &Desk, width: usize) -> Self {
        Self {
            session: desk.side.or(desk.shown),
            count: desk.marks.count(),
            width,
        }
    }
}

pub struct Cell {
    pub key: BlockKey,
    version: u64,
    width: usize,
    waits: bool,
    space: usize,
    rows: Rc<Vec<Row>>,
}

#[derive(Default)]
pub struct Cells {
    cells: Vec<Cell>,
    starts: Vec<usize>,
    count: usize,
}

impl Cells {
    pub fn count(&self) -> usize {
        self.count
    }

    pub fn any_waits(&self) -> bool {
        self.cells.iter().any(|cell| cell.waits)
    }

    pub fn row(&self, row: usize) -> Option<&Row> {
        let place = self.starts.partition_point(|start| *start <= row);
        let place = place.checked_sub(1)?;
        let inside = row - self.starts[place];
        let cell = &self.cells[place];
        cell.rows.get(inside.checked_sub(cell.space)?)
    }

    pub fn place_of(&self, row: usize) -> Option<(BlockKey, usize)> {
        let place = self.starts.partition_point(|start| *start <= row);
        let place = place.checked_sub(1)?;
        Some((self.cells[place].key, row - self.starts[place]))
    }

    pub fn start_of(&self, key: BlockKey) -> Option<usize> {
        let place = self.cells.iter().position(|cell| cell.key == key)?;
        Some(self.starts[place])
    }

    pub fn lay_out(&mut self, desk: &Desk, width: usize) {
        let known = std::mem::take(&mut self.cells);
        let mut known: HashMap<BlockKey, Cell> =
            known.into_iter().map(|cell| (cell.key, cell)).collect();
        let Some(talk) = desk.talk() else {
            *self = Self::default();
            return;
        };
        if !talk.is_whole() {
            self.cells.push(more_above(talk));
        }
        let mut asked = None;
        for (i, message) in talk.messages.iter().enumerate() {
            if message.role == Role::User {
                asked = Some(message.id);
            }
            self.lay_out_message(desk, talk, message, width, &mut known);
            let next = talk.messages.get(i + 1);
            let ends = next.map_or(!talk.is_busy(), |next| next.role == Role::User);
            if let Some(cell) = asked.filter(|_| ends).and_then(|id| changed(talk, id)) {
                self.cells.push(cell);
            }
        }
        self.count_rows();
    }

    fn lay_out_message(
        &mut self,
        desk: &Desk,
        talk: &OpenSession,
        message: &Message,
        width: usize,
        known: &mut HashMap<BlockKey, Cell>,
    ) {
        let mut before: Option<&Block> = None;
        for (index, block) in message.blocks.iter().enumerate() {
            let key = BlockKey {
                session: talk.summary.id,
                message: message.id,
                block: index,
            };
            let version = desk.marks.of(key);
            let is_same =
                |cell: &Cell| cell.version == version && cell.width == width && !cell.waits;
            let cell = known.remove(&key).filter(is_same).unwrap_or_else(|| {
                let place = Place {
                    desk,
                    key,
                    role: message.role,
                    width,
                };
                let page = rows::block(&place, block);
                Cell {
                    key,
                    version,
                    width,
                    waits: page.is_waiting,
                    space: 0,
                    rows: Rc::new(page.rows),
                }
            });
            if cell.rows.is_empty() {
                continue;
            }
            let is_tight = before.is_some_and(rows::is_tight) && rows::is_tight(block);
            let space = usize::from(!is_tight && !self.cells.is_empty());
            self.cells.push(Cell { space, ..cell });
            before = Some(block);
        }
    }

    fn count_rows(&mut self) {
        self.starts.clear();
        self.count = 0;
        for cell in &self.cells {
            self.starts.push(self.count);
            self.count += cell.space + cell.rows.len();
        }
    }
}

fn single(session: SessionId, message: MessageId, block: usize, row: Row) -> Cell {
    Cell {
        key: BlockKey {
            session,
            message,
            block,
        },
        version: 0,
        width: 0,
        waits: false,
        space: usize::from(block == CHANGED_FILES),
        rows: Rc::new(vec![row]),
    }
}

fn more_above(talk: &OpenSession) -> Cell {
    let words = Row::of(
        "⋯ Earlier messages come as you scroll up",
        ink(colors().muted),
    );
    single(talk.summary.id, MessageId(0), MORE_ABOVE, words)
}

fn changed(talk: &OpenSession, question: MessageId) -> Option<Cell> {
    let mut changed = talk.details.changed_by.iter();
    let changed = changed.find(|by| by.message == question)?;
    let row = rows::changed_files(*changed);
    Some(single(talk.summary.id, question, CHANGED_FILES, row))
}
