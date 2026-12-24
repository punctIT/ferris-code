pub(super) mod staffing;
#[cfg(test)]
mod tests;
pub(super) mod wording;

use std::collections::{BTreeMap, BTreeSet};
use std::mem;

use common::{TeamChange, TeamTask, TeamTaskState};

use crate::prompts::markdown::shorten;

const MOST_TASKS: usize = 200;
const LONGEST_RESULT: usize = 2000;
const MOST_TRIES: usize = 2;

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct NewTask {
    pub text: String,
    pub after: Vec<u32>,
    pub only: Option<String>,
}

#[derive(Debug, Default)]
pub(super) struct Board {
    tasks: Vec<TeamTask>,
    changed: BTreeSet<u32>,
    is_new: bool,
    untold: BTreeSet<u32>,
    tells_left: bool,
    tries: BTreeMap<u32, usize>,
}

impl Board {
    pub fn left_from(mut tasks: Vec<TeamTask>) -> Self {
        for task in &mut tasks {
            task.put_down();
        }
        let board = Self {
            tasks,
            ..Self::default()
        };
        if board.is_over() {
            return Self::default();
        }
        board
    }

    fn lost(&self) -> BTreeSet<u32> {
        let failed = self.tasks.iter();
        let failed = failed.filter(|task| task.state == TeamTaskState::Failed);
        let mut lost: BTreeSet<u32> = failed.map(|task| task.number).collect();
        loop {
            let before = lost.len();
            for task in &self.tasks {
                if task.after.iter().any(|number| lost.contains(number)) {
                    lost.insert(task.number);
                }
            }
            if lost.len() == before {
                return lost;
            }
        }
    }

    fn open(&self) -> impl Iterator<Item = &TeamTask> {
        let lost = self.lost();
        let tasks = self.tasks.iter();
        tasks.filter(move |task| !task.state.is_over() && !lost.contains(&task.number))
    }

    pub fn is_over(&self) -> bool {
        self.open().next().is_none()
    }

    pub fn add(&mut self, new: Vec<NewTask>) -> Result<(), String> {
        let starts_again = self.is_over() && !new.is_empty();
        let known = if starts_again { 0 } else { self.tasks.len() };
        let all = known + new.len();
        if all > MOST_TASKS {
            return Err(format!("Keep the list to {MOST_TASKS} tasks."));
        }
        let numbers = (1..).skip(known);
        let new: Vec<TeamTask> = new
            .into_iter()
            .zip(numbers)
            .map(|(task, number)| TeamTask {
                number,
                text: task.text,
                after: task.after,
                only: task.only,
                ..TeamTask::default()
            })
            .collect();
        check(&new, known, all)?;
        if starts_again {
            *self = Self {
                is_new: true,
                ..Self::default()
            };
        }
        self.changed.extend(new.iter().map(|task| task.number));
        self.tasks.extend(new);
        self.tells_left = true;
        self.set_free();
        Ok(())
    }

    fn set_free(&mut self) {
        let done: BTreeSet<u32> = (self.tasks.iter())
            .filter(|task| task.state == TeamTaskState::Done)
            .map(|task| task.number)
            .collect();
        for task in &mut self.tasks {
            let may_start = task.after.iter().all(|number| done.contains(number));
            if task.state == TeamTaskState::Waits && may_start {
                task.state = TeamTaskState::Free;
                self.changed.insert(task.number);
            }
        }
    }

    pub fn how_many(&self) -> usize {
        self.tasks.len()
    }

    pub fn how_many_are_open(&self) -> usize {
        self.open().count()
    }

    pub fn names(&self) -> BTreeSet<String> {
        self.open().filter_map(|task| task.only.clone()).collect()
    }

    pub fn has_more_for(&self, name: &str) -> bool {
        self.open().any(|task| is_for(task, name))
    }

    pub fn is_later_for(&self, name: &str) -> bool {
        let mut free = self.tasks.iter();
        let is_free = free.any(|task| task.state == TeamTaskState::Free && is_for(task, name));
        !is_free && self.has_more_for(name)
    }

    pub fn held_by(&self, name: &str) -> Option<&TeamTask> {
        let mut tasks = self.tasks.iter();
        tasks.find(|task| is_held(task, name))
    }

    pub fn take_next(&mut self, name: &str) -> Option<u32> {
        let free = |task: &&mut TeamTask| task.state == TeamTaskState::Free && is_for(task, name);
        let mine = self.tasks.iter().position(|task| {
            task.state == TeamTaskState::Free && task.only.as_deref() == Some(name)
        });
        let task = match mine {
            Some(place) => &mut self.tasks[place],
            None => self.tasks.iter_mut().find(free)?,
        };
        (task.state, task.who) = (TeamTaskState::Taken, Some(name.to_owned()));
        self.changed.insert(task.number);
        Some(task.number)
    }

    pub fn finish(&mut self, name: &str, said: &str, went_well: bool) -> bool {
        let Some(task) = self.tasks.iter_mut().find(|task| is_held(task, name)) else {
            return false;
        };
        let said = shorten(said.trim(), LONGEST_RESULT);
        task.state = match went_well && !wording::says_failed(&said) {
            true => TeamTaskState::Done,
            false => TeamTaskState::Failed,
        };
        task.result = (!said.is_empty()).then_some(said);
        self.changed.insert(task.number);
        self.untold.insert(task.number);
        self.set_free();
        true
    }

    pub fn give_back(&mut self, name: &str, why: &str) {
        let Some(task) = self.tasks.iter_mut().find(|task| is_held(task, name)) else {
            return;
        };
        let number = task.number;
        let tries = self.tries.entry(number).or_default();
        *tries += 1;
        if *tries < MOST_TRIES {
            task.put_down();
            self.changed.insert(number);
        } else {
            self.finish(name, why, false);
        }
    }

    pub fn goes_without(&mut self, name: &str) {
        let tasks = self.tasks.iter_mut();
        let its = tasks.filter(|task| !task.state.is_over() && task.only.as_deref() == Some(name));
        for task in its {
            task.only = None;
            self.changed.insert(task.number);
        }
    }

    pub fn for_worker(&self, number: u32, most_bytes: usize) -> String {
        wording::for_worker(&self.tasks, number, most_bytes)
    }

    pub fn news(&mut self, is_over: bool, most_bytes: usize) -> Option<String> {
        let tells_left = is_over && mem::take(&mut self.tells_left) && !self.is_over();
        if self.untold.is_empty() && !tells_left {
            return None;
        }
        let told = mem::take(&mut self.untold);
        let tasks = self.tasks.iter();
        let over: Vec<&TeamTask> = tasks.filter(|task| told.contains(&task.number)).collect();
        let left = self.tasks.iter().filter(|task| !task.state.is_over());
        let left: Vec<&TeamTask> = left.filter(|_| is_over).collect();
        Some(wording::news(&over, &left, is_over, most_bytes))
    }

    pub fn has_news(&self) -> bool {
        !self.untold.is_empty() || (self.tells_left && !self.is_over())
    }

    pub fn change(&mut self) -> Option<TeamChange> {
        if self.changed.is_empty() && !self.is_new {
            return None;
        }
        let changed = mem::take(&mut self.changed);
        let tasks = self.tasks.iter();
        let tasks = tasks.filter(|task| changed.contains(&task.number));
        Some(TeamChange {
            is_new: mem::take(&mut self.is_new),
            tasks: tasks.cloned().collect(),
        })
    }
}

fn is_for(task: &TeamTask, name: &str) -> bool {
    task.only.as_ref().is_none_or(|only| only == name)
}

fn is_held(task: &TeamTask, name: &str) -> bool {
    task.state == TeamTaskState::Taken && task.who.as_deref() == Some(name)
}

fn check(new: &[TeamTask], known: usize, all: usize) -> Result<(), String> {
    let is_there = |number: u32| number > 0 && number as usize <= all;
    for task in new {
        if let Some(wrong) = task.after.iter().find(|number| !is_there(**number)) {
            return Err(format!(
                "Task {} waits for task {wrong}, which isn't on the list. The first of these tasks is number {}.",
                task.number,
                known + 1
            ));
        }
    }
    let mut waiting: Vec<&TeamTask> = new.iter().collect();
    loop {
        let numbers: BTreeSet<u32> = waiting.iter().map(|task| task.number).collect();
        waiting.retain(|task| task.after.iter().any(|number| numbers.contains(number)));
        if waiting.is_empty() {
            return Ok(());
        }
        if waiting.len() == numbers.len() {
            let numbers: Vec<String> = numbers.iter().map(u32::to_string).collect();
            return Err(format!(
                "These tasks wait for each other, so none could start: {}.",
                numbers.join(", ")
            ));
        }
    }
}
