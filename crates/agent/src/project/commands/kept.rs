use std::sync::Arc;
use std::time::{Duration, Instant};

use common::{Process, ProcessId};
use tokio::time::sleep;

use crate::project::commands::Running;

const MOST_LINES: usize = 300;
const BETWEEN_NEWS: Duration = Duration::from_millis(250);
const IN_A_ROW: Duration = Duration::from_secs(60);

pub(super) type Tell = Arc<dyn Fn(Process) + Send + Sync>;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Nature {
    Work,
    Server,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Owner {
    pub who: usize,
    pub nature: Nature,
}

pub struct Look {
    pub command: String,
    pub running: Running,
    pub nature: Nature,
    pub in_a_row: u32,
}

pub struct Ended {
    pub id: ProcessId,
    pub command: String,
    pub running: Running,
}

pub(super) struct Kept {
    pub id: ProcessId,
    pub running: Running,
    command: String,
    owner: Owner,
    was_told: bool,
    looks: u32,
    looked: Option<Instant>,
}

pub(super) struct Shown {
    id: ProcessId,
    command: String,
    running: Running,
    is_awaited: bool,
}

impl Kept {
    pub fn new(id: ProcessId, command: &str, running: Running, owner: Owner) -> Self {
        Self {
            id,
            running,
            command: command.to_owned(),
            owner,
            was_told: false,
            looks: 0,
            looked: None,
        }
    }

    pub fn is_over(&self) -> bool {
        !self.running.status().is_running()
    }

    pub fn is_told(&mut self, who: usize) {
        self.was_told |= self.is_over() && self.is_of(who);
        self.looked = Some(Instant::now());
    }

    pub fn passes_to(&mut self, who: usize) {
        self.owner = Owner {
            who,
            nature: Nature::Server,
        };
    }

    pub fn is_of(&self, who: usize) -> bool {
        self.owner.who == who
    }

    pub fn wakes(&self, who: usize) -> bool {
        self.is_of(who) && self.owner.nature == Nature::Work && !self.was_told
    }

    pub fn look(&mut self) -> Look {
        let is_soon = self.looked.is_some_and(|last| last.elapsed() < IN_A_ROW);
        self.looks = if is_soon { self.looks + 1 } else { 0 };
        Look {
            command: self.command.clone(),
            running: self.running.clone(),
            nature: self.owner.nature,
            in_a_row: self.looks,
        }
    }

    pub fn end_for(&mut self, who: usize) -> Option<Ended> {
        let is_news = self.is_of(who) && self.is_over() && !self.was_told;
        is_news.then(|| {
            self.was_told = true;
            Ended {
                id: self.id,
                command: self.command.clone(),
                running: self.running.clone(),
            }
        })
    }

    pub fn describe(&self) -> Shown {
        Shown {
            id: self.id,
            command: self.command.clone(),
            running: self.running.clone(),
            is_awaited: self.owner.nature == Nature::Work,
        }
    }
}

impl Shown {
    pub fn now(&self) -> Process {
        Process {
            id: self.id,
            command: self.command.clone(),
            status: self.running.status(),
            elapsed_secs: self.running.elapsed().as_secs(),
            is_awaited: self.is_awaited,
            output: self.running.last_lines(MOST_LINES),
        }
    }

    pub async fn follow(self, tell: Tell) {
        let mut news = self.running.news();
        loop {
            news.mark_unchanged();
            let process = self.now();
            let over = !process.status.is_running();
            tell(process);
            if over {
                return;
            }
            sleep(BETWEEN_NEWS).await;
            let _ = news.changed().await;
        }
    }
}
