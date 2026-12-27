pub(super) mod report;
pub(super) mod scene;

use std::sync::Arc;

use common::{PageDeed, Question, Task, ToolKind};
use serde::de::DeserializeOwned;
use serde_json::Value;

use crate::mcp::ServedTool;
use crate::provider::Call;
use crate::tools::action::report::Report;
use crate::tools::action::scene::Scene;
use crate::tools::agents::tell_agent::TellAgent;
use crate::tools::commands::check_command::CheckCommand;
use crate::tools::commands::run_command::{RunCommand, in_one_line};
use crate::tools::commands::{check_command, run_command};
use crate::tools::extensions::find_mcp_tools::FindMcpTools;
use crate::tools::extensions::use_skill;
use crate::tools::extensions::use_skill::UseSkill;
use crate::tools::files::changing::change::Change;
use crate::tools::files::changing::{edit_file, write_file};
use crate::tools::files::looking::list_files::ListFiles;
use crate::tools::files::looking::read_file::ReadFile;
use crate::tools::files::looking::search::Search;
use crate::tools::files::looking::{list_files, read_file, search};
use crate::tools::user::{ask_user, propose_plan, update_tasks};
use crate::tools::web::read_web_page::ReadWebPage;
use crate::tools::web::search_web::SearchWeb;
use crate::tools::web::see_page::SeePage;
use crate::tools::web::show_page::ShowPage;
use crate::tools::web::use_page::UsePage;
use crate::tools::web::{read_web_page, search_web, see_page, show_page, use_page};

const AIMS: [&str; 9] = [
    "command", "pattern", "path", "address", "query", "title", "question", "to", "name",
];

#[derive(Debug, PartialEq)]
pub enum Action {
    Look(Look),
    OpenPage(ReadWebPage),
    SearchWeb(SearchWeb),
    ShowPage(ShowPage),
    SeePage(SeePage),
    UsePage(PageDeed),
    Change(Change),
    Run(RunCommand),
    Check(CheckCommand),
    Tasks(Vec<Task>),
    Ask(Question),
    Propose(String),
    Skill(UseSkill),
    Tell(TellAgent),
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
            search_web::NAME => input(call).map(Self::SearchWeb),
            show_page::NAME => input(call).map(Self::ShowPage),
            see_page::NAME => input(call).map(Self::SeePage),
            use_page::NAME => input::<UsePage>(call)?.deed().map(Self::UsePage),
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

pub(super) fn no_tool(name: &str) -> String {
    format!("There is no tool named {name}.")
}

pub(super) fn input<T: DeserializeOwned>(call: &Call) -> Result<T, String> {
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

pub fn may_repeat(call: &Call) -> bool {
    call.name == check_command::NAME
}

pub fn changed_file(call: &Call) -> Option<String> {
    let changes = [edit_file::NAME, write_file::NAME].contains(&call.name.as_str());
    changes.then(|| path_in(call)).flatten()
}

pub fn can_look_again(call: &Call) -> bool {
    let looks = [
        list_files::NAME,
        read_file::NAME,
        read_web_page::NAME,
        search::NAME,
    ];
    looks.contains(&call.name.as_str())
}

pub fn read_again(earlier: &Call, later: &Call) -> bool {
    let both_read = [earlier, later].iter().all(|c| c.name == read_file::NAME);
    let (Some(earlier), Some(later)) = (earlier.input(), later.input()) else {
        return false;
    };
    let is_whole = later.as_object().is_some_and(|input| input.len() == 1);
    both_read && earlier["path"] == later["path"] && (is_whole || earlier == later)
}

fn path_in(call: &Call) -> Option<String> {
    Some(call.input()?["path"].as_str()?.to_owned())
}

pub fn aim_of(call: &Call) -> Option<String> {
    let input = call.input()?;
    let named = AIMS.iter().find_map(|name| input[*name].as_str());
    named.map(str::to_owned)
}

pub fn checks(call: &Call) -> Option<String> {
    let command = (call.name == run_command::NAME).then(|| call.input())??;
    Some(in_one_line(command["command"].as_str()?))
}

pub fn touches(call: &Call, paths: &[String]) -> bool {
    let looks = [read_file::NAME, search::NAME, check_command::NAME].contains(&&*call.name);
    let named = path_in(call).is_some_and(|path| paths.contains(&path));
    gives_a_page(call) || call.name == check_command::NAME || (looks && named)
}

pub fn tasks_in(call: &Call) -> Option<Vec<Task>> {
    let steps = (call.name == update_tasks::NAME).then(|| input(call));
    update_tasks::read(steps?.ok()?).ok()
}

pub fn steps_in(call: &Call) -> Option<String> {
    tasks_in(call).map(|steps| update_tasks::in_words(&steps))
}

pub fn gives_a_page(call: &Call) -> bool {
    [show_page::NAME, see_page::NAME, use_page::NAME].contains(&call.name.as_str())
}
