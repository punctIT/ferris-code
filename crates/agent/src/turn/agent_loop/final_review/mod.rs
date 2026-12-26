#[cfg(test)]
mod tests;

use common::{Task, TaskState};

use crate::provider::Call;
use crate::tools::{
    SHARE_TASKS, SPAWN_AGENT, TELL_AGENT, WRITE_FILE, changed_file, checks, steps_in, tasks_in,
    touches,
};
use crate::turn::step::Done;

const MANY_EDITS: usize = 3;
const MANY_FILES: usize = 2;
const MOST_NAMED: usize = 6;
const PROSE: [&str; 6] = ["md", "txt", "rst", "adoc", "csv", "log"];

const HEAD: &str = "[The app looked back at your work before you end. The user doesn't see this.]";
const NO_AGENTS: &str = "The user asked for agents and you started none. A file or a script is no agent: start them now with spawn_agent or share_tasks. If they meant something else, just end.";
const AGENTS_FIRST: &str = "Not written yet. The user asked for agents and none is at work: a file or a script is no agent. Start them first, with spawn_agent or share_tasks. If the user wants this very file, write it again.";
const PLAN_FIRST: &str = "Not started. Plan mode is on, so nobody works yet. Show your plan with propose_plan and say in it which agent does what: they start after the user says yes. Only if your plan needs something looked up in the project, send an agent for that, with a task that only looks.";
const FOR_THE_USER: &str = "Then end with only what is new: the user has already read what you wrote. If the user has to decide something first, ask that.";
const FOR_THE_REPORT: &str = "Then write your whole report again, with what is new.";

#[derive(Default)]
pub struct Review {
    steps: Vec<Task>,
    open: Vec<String>,
    changed: Vec<String>,
    unchecked: Vec<String>,
    edits: usize,
    failing: Option<String>,
    refused: bool,
    wants_agents: bool,
    held_files: bool,
    held_agents: bool,
    only_plans: bool,
    is_done: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Holds {
    Nothing,
    Files,
    Agents,
}

impl Holds {
    pub fn instead_of(self, call: &Call) -> Option<Done> {
        match self {
            Self::Files if plays_agents(call) => Some(Done::badly(AGENTS_FIRST)),
            Self::Agents if call.name == SPAWN_AGENT => Some(Done::badly(PLAN_FIRST)),
            _ => None,
        }
    }
}

fn plays_agents(call: &Call) -> bool {
    call.name == WRITE_FILE && call.arguments.to_lowercase().contains("agent")
}

impl Review {
    pub fn of(wants_agents: bool) -> Self {
        Self {
            wants_agents,
            ..Self::default()
        }
    }

    pub fn starts_over(&mut self, wants_agents: bool) {
        self.steps.clear();
        self.is_done = false;
        self.wants_agents |= wants_agents;
        self.held_files &= !wants_agents;
        self.held_agents &= !wants_agents;
    }

    pub fn holds(&mut self, calls: &[Call], only_plans: bool) -> Holds {
        self.only_plans = only_plans;
        let writes = calls.iter().any(plays_agents);
        let sends = calls
            .iter()
            .any(|call| [SPAWN_AGENT, SHARE_TASKS].contains(&&*call.name));
        if !self.wants_agents {
            Holds::Nothing
        } else if only_plans && sends && !self.held_agents {
            self.held_agents = true;
            Holds::Agents
        } else if !only_plans && writes && !sends && !self.held_files {
            self.held_files = true;
            Holds::Files
        } else {
            Holds::Nothing
        }
    }

    pub fn saw(&mut self, call: &Call, done: &Done) {
        self.refused = done.refused;
        if !self.only_plans && [SPAWN_AGENT, SHARE_TASKS, TELL_AGENT].contains(&&*call.name) {
            self.wants_agents &= done.failed;
        }
        if let Some(steps) = steps_in(call).filter(|_| !done.failed) {
            let open = steps.lines().filter(|step| !step.starts_with("done: "));
            self.open = open.map(str::to_owned).collect();
            self.steps = tasks_in(call).unwrap_or_default();
        }
        if let Some(path) = changed_file(call) {
            if !done.failed && !is_prose(&path) {
                self.edits += 1;
                keep(&mut self.changed, &path);
                keep(&mut self.unchecked, &path);
            }
        } else if let Some(command) = checks(call) {
            self.failing = done.failed.then_some(command);
            self.is_checked();
        } else if !done.failed && touches(call, &self.unchecked) {
            self.is_checked();
        }
    }

    pub fn closes(&self, said: &str) -> Option<Vec<Task>> {
        let is = |state| self.steps.iter().any(|step| step.state == state);
        let ends = is(TaskState::Active) && !is(TaskState::Pending);
        (ends && !said.trim_end().ends_with('?')).then(|| {
            let steps = self.steps.iter().cloned().map(|step| Task {
                state: TaskState::Done,
                ..step
            });
            steps.collect()
        })
    }

    fn is_checked(&mut self) {
        self.unchecked.clear();
        self.edits = 0;
    }

    pub fn before_the_end(&mut self, said: &str, to_the_user: bool) -> Option<String> {
        let said = said.trim_end();
        if self.is_done || self.refused || said.ends_with('?') {
            return None;
        }
        let left: Vec<String> = [
            self.wants_agents.then(|| NO_AGENTS.to_owned()),
            self.announced(said),
            self.fails(),
            self.not_checked(),
            self.not_done(),
        ]
        .into_iter()
        .flatten()
        .collect();
        if left.is_empty() {
            return None;
        }
        self.is_done = true;
        let end = match to_the_user {
            true => FOR_THE_USER,
            false => FOR_THE_REPORT,
        };
        Some(format!("{HEAD}\n- {}\n{end}", left.join("\n- ")))
    }

    fn announced(&self, said: &str) -> Option<String> {
        said.ends_with(':').then(|| {
            "Your last words announce something that you didn't do. Do it now, with your tools."
                .into()
        })
    }

    fn fails(&self) -> Option<String> {
        let command = self.failing.as_ref().filter(|_| !self.changed.is_empty())?;
        Some(format!(
            "This command failed when you last ran it: {command}\n  Find out why, repair it and run it again. If it can't work here, say why."
        ))
    }

    fn not_checked(&self) -> Option<String> {
        let is_much = self.edits >= MANY_EDITS || self.unchecked.len() >= MANY_FILES;
        let wanted = self.failing.is_none() && is_much;
        wanted.then(|| {
            let named = self.unchecked.iter().take(MOST_NAMED);
            let named: Vec<&str> = named.map(String::as_str).collect();
            format!(
                "Nothing was checked since you changed {}. Check it the quickest way that proves it: a test, the build, a run, or the page itself. Repair what you find.",
                named.join(", ")
            )
        })
    }

    fn not_done(&self) -> Option<String> {
        let waits = self.open.iter().any(|step| step.starts_with("pending: "));
        waits.then(|| {
            format!(
                "Your list still has these steps:\n  {}\n  Do what is left. If they are done, or no longer needed, bring the list up to date with update_tasks.",
                self.open.join("\n  ")
            )
        })
    }
}

fn keep(paths: &mut Vec<String>, path: &str) {
    if !paths.iter().any(|known| known == path) {
        paths.push(path.to_owned());
    }
}

fn is_prose(path: &str) -> bool {
    let end = path.rsplit('.').next().unwrap_or_default();
    PROSE.contains(&end.to_lowercase().as_str())
}
