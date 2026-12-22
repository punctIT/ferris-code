mod ask_user;
mod change;
mod check_command;
mod edit_file;
mod found;
mod kit;
mod list_files;
mod propose_plan;
mod read_file;
mod run_command;
mod search;
mod update_tasks;
mod use_skill;
mod write_file;

use std::path::Path;
use std::sync::{Arc, Weak};

use common::{Question, Task, ToolKind, ToolOutput};
use serde::de::DeserializeOwned;

use crate::files::Seen;
use crate::provider::{Call, ToolSpec};
use crate::skills::Skills;
use crate::tools::list_files::ListFiles;
use crate::tools::read_file::ReadFile;
use crate::tools::search::Search;
use crate::workspace::Boundary;
pub use change::Change;
pub use check_command::CheckCommand;
pub use kit::Kit;
pub use propose_plan::{NAME as PROPOSE_PLAN, title as plan_title};
pub use run_command::{RunCommand, in_one_line};
pub use use_skill::UseSkill;

const LEAST: usize = 3_000;
const MOST: usize = 48_000;

#[derive(Debug, Clone)]
pub struct Toolbox {
    pub boundary: Arc<Boundary>,
    pub skills: Arc<Skills>,
    pub kit: Kit,
    pub turn: u64,
}

impl Toolbox {
    pub fn new(boundary: Boundary, skills: Arc<Skills>, kit: Kit, turn: u64) -> Self {
        Self {
            boundary: Arc::new(boundary),
            skills,
            kit,
            turn,
        }
    }

    pub fn specs(&self) -> Vec<ToolSpec> {
        let mut specs = vec![
            list_files::spec(),
            search::spec(),
            read_file::spec(),
            update_tasks::spec(),
            ask_user::spec(),
        ];
        if self.kit.permissions.only_plans() {
            specs.push(propose_plan::spec());
        } else {
            specs.extend([
                edit_file::spec(),
                write_file::spec(),
                run_command::spec(),
                check_command::spec(),
            ]);
        }
        if self.skills.any_for_model() {
            specs.push(use_skill::spec());
        }
        specs
    }
}

#[derive(Debug, PartialEq)]
pub enum Action {
    Look(Look),
    Change(Change),
    Run(RunCommand),
    Check(CheckCommand),
    Tasks(Vec<Task>),
    Ask(Question),
    Propose(String),
    Skill(UseSkill),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Look {
    List(ListFiles),
    Search(Search),
    Read(ReadFile),
}

impl Action {
    pub fn read(call: &Call) -> Result<Self, String> {
        match call.name.as_str() {
            list_files::NAME => Ok(Self::Look(Look::List(input(call)?))),
            search::NAME => Ok(Self::Look(Look::Search(input(call)?))),
            read_file::NAME => Ok(Self::Look(Look::Read(input(call)?))),
            edit_file::NAME => Ok(Self::Change(Change::Edit(input(call)?))),
            write_file::NAME => Ok(Self::Change(Change::Write(input(call)?))),
            run_command::NAME => input::<RunCommand>(call)?.checked().map(Self::Run),
            check_command::NAME => Ok(Self::Check(input(call)?)),
            update_tasks::NAME => update_tasks::read(input(call)?).map(Self::Tasks),
            ask_user::NAME => ask_user::read(input(call)?).map(Self::Ask),
            propose_plan::NAME => propose_plan::read(&input(call)?).map(Self::Propose),
            use_skill::NAME => input(call).map(Self::Skill),
            other => Err(format!("There is no tool named {other}.")),
        }
    }
}

fn input<T: DeserializeOwned>(call: &Call) -> Result<T, String> {
    let input = call
        .input()
        .ok_or_else(|| format!("The input of {} has to be a JSON object.", call.name))?;
    serde_json::from_value(input).map_err(|err| format!("Wrong input for {}: {err}.", call.name))
}

impl Look {
    pub fn kind(&self) -> ToolKind {
        match self {
            Self::List(_) => ToolKind::List,
            Self::Search(_) => ToolKind::Search,
            Self::Read(_) => ToolKind::Read,
        }
    }

    pub fn path(&self) -> &str {
        let path = match self {
            Self::List(list) => list.path.as_deref(),
            Self::Search(search) => search.path.as_deref(),
            Self::Read(read) => Some(read.path.as_str()),
        };
        path.unwrap_or_default()
    }

    pub fn target(&self, shown: &str) -> String {
        match self {
            Self::List(list) => list.target(shown),
            Self::Search(search) => search.target(shown),
            Self::Read(_) => shown.to_owned(),
        }
    }

    pub fn run(&self, scene: &Scene<'_>) -> Report {
        let done = match self {
            Self::List(list) => list.run(scene),
            Self::Search(search) => search.run(scene),
            Self::Read(read) => read.run(scene),
        };
        done.unwrap_or_else(Report::failed)
    }
}

pub struct Scene<'a> {
    pub boundary: &'a Boundary,
    pub path: &'a Path,
    pub seen: &'a Seen,
    pub most_bytes: usize,
    pub wanted: Wanted,
}

#[derive(Debug, Clone)]
pub struct Wanted(Weak<()>);

impl Wanted {
    pub fn new() -> (Arc<()>, Self) {
        let held = Arc::new(());
        let wanted = Self(Arc::downgrade(&held));
        (held, wanted)
    }

    fn is_over(&self) -> bool {
        self.0.strong_count() == 0
    }
}

pub fn may_repeat(call: &Call) -> bool {
    call.name == check_command::NAME
}

pub fn most_bytes(most_tokens: u32) -> usize {
    (most_tokens as usize / 2).clamp(LEAST, MOST)
}

#[derive(Debug, Clone, PartialEq)]
pub struct Report {
    pub content: String,
    pub failed: bool,
    pub note: Option<String>,
    pub output: ToolOutput,
}

impl Report {
    pub(crate) fn failed(why: impl Into<String>) -> Self {
        let why = why.into();
        Self {
            output: ToolOutput::Text(vec![why.clone()]),
            content: why,
            failed: true,
            note: None,
        }
    }
}

fn count(number: usize, one: &str, many: &str) -> String {
    match number {
        1 => format!("1 {one}"),
        number => format!("{number} {many}"),
    }
}

fn clip(line: &str, most: usize) -> String {
    match line.char_indices().nth(most) {
        Some((end, _)) => format!("{}…", &line[..end]),
        None => line.to_owned(),
    }
}

#[cfg(test)]
mod tests;
