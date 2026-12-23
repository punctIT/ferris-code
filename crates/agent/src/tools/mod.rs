mod allowed;
mod ask_user;
mod change;
mod check_command;
mod edit_file;
mod find_mcp_tools;
mod found;
mod kit;
mod list_files;
mod propose_plan;
mod read_file;
mod read_web_page;
mod role;
mod run_command;
mod search;
mod show_page;
mod spawn_agent;
mod update_tasks;
mod use_mcp_tool;
mod use_skill;
mod write_file;

use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Weak};

use common::{Question, Task, ToolKind, ToolOutput};
use serde::de::DeserializeOwned;
use serde_json::{Value, json};

use crate::context::Budget;
use crate::files::Seen;
use crate::markdown::shorten;
use crate::mcp::{Offer, PREFIX, ServedTool, Servers};
use crate::provider::{Call, ToolSpec};
use crate::skills::Skills;
use crate::subagent::Crew;
use crate::tools::find_mcp_tools::FindMcpTools;
use crate::tools::list_files::ListFiles;
use crate::tools::read_file::ReadFile;
use crate::tools::search::Search;
use crate::tools::use_mcp_tool::UseMcpTool;
use crate::web::Shelf;
use crate::workspace::Boundary;
pub use allowed::Allowed;
pub use change::Change;
pub use check_command::CheckCommand;
pub use kit::Kit;
pub use propose_plan::{NAME as PROPOSE_PLAN, title as plan_title};
pub use read_web_page::ReadWebPage;
pub use role::Role;
pub use run_command::{RunCommand, in_one_line};
pub use show_page::ShowPage;
pub use spawn_agent::{Errand, NAME as SPAWN_AGENT, SpawnAgent};
pub use use_skill::UseSkill;

const LEAST: usize = 3_000;
const MOST: usize = 48_000;

#[derive(Debug, Clone)]
pub struct Toolbox {
    pub boundary: Arc<Boundary>,
    pub skills: Arc<Skills>,
    pub kit: Kit,
    pub shelf: Arc<Shelf>,
    turn: Arc<AtomicU64>,
    pub servers: Arc<Servers>,
    role: Role,
    budget: Budget,
}

impl Toolbox {
    pub fn new(boundary: Boundary, skills: Arc<Skills>, kit: Kit, turn: u64) -> Self {
        Self {
            boundary: Arc::new(boundary),
            skills,
            kit,
            shelf: Arc::default(),
            turn: Arc::new(AtomicU64::new(turn)),
            servers: Arc::default(),
            role: Role::Alone,
            budget: Budget::new(None, None),
        }
    }

    pub fn served_by(mut self, servers: Arc<Servers>, budget: Budget) -> Self {
        self.servers = servers;
        self.budget = budget;
        self
    }

    pub fn leading(mut self, crew: Crew) -> Self {
        self.role = Role::Lead(Arc::new(crew));
        self
    }

    pub(crate) fn for_helper(&self, allowed: Allowed, budget: Budget) -> Self {
        Self {
            boundary: self.boundary.clone(),
            skills: Arc::default(),
            kit: Kit {
                seen: Arc::default(),
                ..self.kit.clone()
            },
            shelf: Arc::default(),
            turn: self.turn.clone(),
            servers: self.servers.clone(),
            role: Role::Helper(allowed),
            budget,
        }
    }

    pub(crate) fn turn(&self) -> u64 {
        self.turn.load(Ordering::Relaxed)
    }

    pub(crate) fn now_in_turn(&self, turn: u64) {
        self.turn.store(turn, Ordering::Relaxed);
    }

    pub(crate) fn crew(&self) -> Option<&Crew> {
        match &self.role {
            Role::Lead(crew) => Some(crew),
            Role::Alone | Role::Helper(_) => None,
        }
    }

    pub(crate) fn talks_to_the_user(&self) -> bool {
        self.role.talks_to_the_user()
    }

    pub(crate) fn offer(&self) -> Offer {
        let only_plans = self.kit.permissions.only_plans();
        let mut tools = self.servers.tools();
        tools.retain(|tool| {
            let fits = tool.only_reads || !only_plans;
            fits && self.role.may_use(&tool.full_name)
        });
        Offer::new(tools, self.budget.served_bytes())
    }

    pub(crate) fn about_servers(&self) -> Option<String> {
        let used = self.offer() != Offer::Nothing;
        let about = used.then(|| self.servers.about())?;
        about.map(|about| shorten(&about, self.budget.catalog_bytes()))
    }

    pub fn specs(&self) -> Vec<ToolSpec> {
        let only_plans = self.kit.permissions.only_plans();
        let talks = self.role.talks_to_the_user();
        let mut specs = vec![
            list_files::spec(),
            search::spec(),
            read_file::spec(),
            read_web_page::spec(),
        ];
        if talks {
            specs.extend([show_page::spec(), update_tasks::spec(), ask_user::spec()]);
        }
        if only_plans && talks {
            specs.push(propose_plan::spec());
        } else if !only_plans {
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
        if let Some(crew) = self.crew() {
            specs.push(spawn_agent::spec(&crew.names(only_plans)));
        }
        specs.retain(|spec| self.role.may_use(&spec.name));
        match self.offer() {
            Offer::Nothing => {}
            Offer::Each(tools) => specs.extend(tools.iter().map(|tool| tool.spec())),
            offer @ Offer::Search(_) => {
                specs.extend([find_mcp_tools::spec(&offer), use_mcp_tool::spec()]);
            }
        }
        specs
    }

    pub fn read(&self, call: &Call) -> Result<Action, String> {
        match call.name.as_str() {
            find_mcp_tools::NAME => input(call).map(Action::FindServed),
            use_mcp_tool::NAME => {
                let UseMcpTool { name, input } = input(call)?;
                self.served(&name, input)
            }
            name if name.starts_with(PREFIX) => self.served(name, input(call)?),
            name if self.role.may_use(name) => Action::read(call),
            name => Err(no_tool(name)),
        }
    }

    fn served(&self, name: &str, input: Value) -> Result<Action, String> {
        let mut tools = self.servers.tools().into_iter();
        let tool = tools.find(|tool| tool.full_name == name);
        let tool = tool.filter(|_| self.role.may_use(name));
        let input = match input {
            Value::Null => json!({}),
            Value::Object(_) => input,
            _ => return Err(format!("The input of {name} has to be a JSON object.")),
        };
        match tool {
            Some(tool) => Ok(Action::UseServed(tool, input)),
            None => Err(no_tool(name)),
        }
    }
}

#[derive(Debug, PartialEq)]
pub enum Action {
    Look(Look),
    OpenPage(ReadWebPage),
    ShowPage(ShowPage),
    Change(Change),
    Run(RunCommand),
    Check(CheckCommand),
    Tasks(Vec<Task>),
    Ask(Question),
    Propose(String),
    Skill(UseSkill),
    FindServed(FindMcpTools),
    UseServed(Arc<ServedTool>, Value),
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
            read_web_page::NAME => input(call).map(Self::OpenPage),
            show_page::NAME => input(call).map(Self::ShowPage),
            edit_file::NAME => Ok(Self::Change(Change::Edit(input(call)?))),
            write_file::NAME => Ok(Self::Change(Change::Write(input(call)?))),
            run_command::NAME => input::<RunCommand>(call)?.checked().map(Self::Run),
            check_command::NAME => Ok(Self::Check(input(call)?)),
            update_tasks::NAME => update_tasks::read(input(call)?).map(Self::Tasks),
            ask_user::NAME => ask_user::read(input(call)?).map(Self::Ask),
            propose_plan::NAME => propose_plan::read(&input(call)?).map(Self::Propose),
            use_skill::NAME => input(call).map(Self::Skill),
            other => Err(no_tool(other)),
        }
    }
}

fn no_tool(name: &str) -> String {
    format!("There is no tool named {name}.")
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
