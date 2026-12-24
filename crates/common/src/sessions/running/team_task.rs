use serde::{Deserialize, Serialize};

use crate::Letter;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TeamTaskState {
    #[default]
    Waits,
    Free,
    Taken,
    Done,
    Failed,
}

impl TeamTaskState {
    pub fn is_over(self) -> bool {
        matches!(self, Self::Done | Self::Failed)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct TeamTask {
    pub number: u32,
    pub text: String,
    pub state: TeamTaskState,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub after: Vec<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub only: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub who: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub result: Option<String>,
}

impl TeamTask {
    pub fn label(&self) -> &str {
        let mut lines = self.text.lines().map(str::trim);
        lines.find(|line| !line.is_empty()).unwrap_or_default()
    }

    pub fn put_down(&mut self) -> bool {
        let was_taken = self.state == TeamTaskState::Taken;
        if was_taken {
            (self.state, self.who) = (TeamTaskState::Free, None);
        }
        was_taken
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct TeamSoFar {
    pub letters: Vec<Letter>,
    pub tasks: Vec<TeamTask>,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct TeamChange {
    pub is_new: bool,
    pub tasks: Vec<TeamTask>,
}

impl TeamChange {
    pub fn apply(self, list: &mut Vec<TeamTask>) {
        if self.is_new {
            list.clear();
        }
        for task in self.tasks {
            match list.iter_mut().find(|known| known.number == task.number) {
                Some(known) => *known = task,
                None => list.push(task),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn task(number: u32, state: TeamTaskState) -> TeamTask {
        TeamTask {
            number,
            text: format!("\n Task {number}\nmore"),
            state,
            ..TeamTask::default()
        }
    }

    #[test]
    fn a_change_touches_only_its_tasks() {
        use TeamTaskState::{Done, Free, Taken};
        let mut list = vec![task(1, Free), task(2, Free)];
        let change = |is_new, tasks| TeamChange { is_new, tasks };
        change(false, vec![task(2, Done), task(3, Free)]).apply(&mut list);
        assert_eq!(list, [task(1, Free), task(2, Done), task(3, Free)]);
        assert_eq!(list[0].label(), "Task 1");
        change(true, vec![task(1, Taken)]).apply(&mut list);
        assert_eq!(list, [task(1, Taken)]);
        assert!(list[0].put_down() && !list[0].put_down());
        assert_eq!(list, [task(1, Free)]);
    }
}
