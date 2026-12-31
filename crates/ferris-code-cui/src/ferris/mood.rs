use std::cell::Cell;

use common::client::store::Link;
use common::{Activity, Block};

use crate::desk::Desk;

pub const FALLS_ASLEEP: f64 = 80.0;

const JOY: f64 = 30.0;
const A_POKE: f64 = 3.2;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Mood {
    #[default]
    Idle,
    Thinks,
    Works,
    Asks,
    Rests,
    Sleeps,
    Offline,
    Happy,
    Hurt,
    Poked,
}

#[derive(Default)]
pub struct Feelings {
    pub poked: Option<f64>,
    mood: Cell<(Mood, f64)>,
}

impl Feelings {
    pub fn now(&self, desk: &Desk) -> (Mood, f64) {
        let now = desk.now();
        let mood = Mood::of(desk);
        let (known, since) = self.mood.get();
        if known == mood {
            return (mood, now - since);
        }
        self.mood.set((mood, now));
        (mood, 0.0)
    }
}

impl Mood {
    pub fn of(desk: &Desk) -> Self {
        let is_alone = desk.now() - desk.touched.get() >= FALLS_ASLEEP;
        match Self::awake(desk) {
            Self::Idle if is_alone => Self::Sleeps,
            mood => mood,
        }
    }

    fn awake(desk: &Desk) -> Self {
        if desk.ferris.poked.is_some_and(|at| desk.now() - at < A_POKE) {
            return Self::Poked;
        }
        if !matches!(desk.store.link, Link::Online) {
            return Self::Offline;
        }
        let Some(talk) = desk.talk() else {
            return Self::Idle;
        };
        let since = desk.now() - talk.activity_since;
        match talk.summary.activity {
            Activity::Thinking => Self::Thinks,
            Activity::Working => Self::Works,
            Activity::NeedsInput => Self::Asks,
            Activity::Asleep | Activity::Queued | Activity::LimitReached { .. } => Self::Rests,
            Activity::Offline => Self::Offline,
            Activity::Done | Activity::Idle if since < JOY && is_new(talk.busy_since, since) => {
                let last = talk.messages.last().and_then(|last| last.blocks.last());
                match last {
                    Some(Block::Notice(notice)) if notice.remedy.is_some() => Self::Hurt,
                    _ if talk.summary.activity == Activity::Done => Self::Happy,
                    _ => Self::Idle,
                }
            }
            Activity::Done | Activity::Idle => Self::Idle,
        }
    }

    pub fn moves(self) -> bool {
        !matches!(self, Self::Idle | Self::Sleeps | Self::Offline)
    }
}

fn is_new(busy_since: Option<f64>, since: f64) -> bool {
    busy_since.is_none() && since > 0.0
}
