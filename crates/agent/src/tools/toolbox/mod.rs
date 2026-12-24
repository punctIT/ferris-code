pub(super) mod allowed;
pub(super) mod kit;
pub(super) mod role;

use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use serde_json::{Value, json};

use crate::context::Budget;
use crate::mcp::{Offer, PREFIX, Servers};
use crate::project::files::Seen;
use crate::project::workspace::Boundary;
use crate::prompts::markdown::shorten;
use crate::prompts::skills::Skills;
use crate::provider::{Call, ToolSpec};
use crate::subagent::{Crew, Mailbox};
use crate::tools::action::{Action, input, no_tool};
use crate::tools::agents::{share_tasks, spawn_agent, tell_agent};
use crate::tools::commands::{check_command, run_command};
use crate::tools::extensions::use_mcp_tool::UseMcpTool;
use crate::tools::extensions::{find_mcp_tools, use_mcp_tool, use_skill};
use crate::tools::files::changing::{edit_file, write_file};
use crate::tools::files::looking::{list_files, read_file, search};
use crate::tools::toolbox::allowed::Allowed;
use crate::tools::toolbox::kit::Kit;
use crate::tools::toolbox::role::Role;
use crate::tools::user::{ask_user, propose_plan, update_tasks};
use crate::tools::web::{read_web_page, search_web, see_page, show_page, use_page};
use crate::web::{Engine, Shelf};

const ONLY_LOOKS: &str = "In this side chat you can only look: list files, search, read files and read web pages. Answer from what you know, without this tool.";

#[derive(Debug, Clone)]
pub struct Toolbox {
    pub boundary: Arc<Boundary>,
    pub skills: Arc<Skills>,
    pub kit: Kit,
    pub shelf: Arc<Shelf>,
    pub engine: Option<Arc<Engine>>,
    turn: Arc<AtomicU64>,
    pub servers: Arc<Servers>,
    role: Role,
    mail: Mailbox,
    budget: Budget,
    only_looks: bool,
}

impl Toolbox {
    pub fn new(boundary: Boundary, skills: Arc<Skills>, kit: Kit, turn: u64) -> Self {
        Self {
            boundary: Arc::new(boundary),
            skills,
            kit,
            shelf: Arc::default(),
            engine: None,
            turn: Arc::new(AtomicU64::new(turn)),
            servers: Arc::default(),
            role: Role::Alone,
            mail: Mailbox::of_main(&[], Vec::new()),
            budget: Budget::new(None, None),
            only_looks: false,
        }
    }

    pub fn within(mut self, budget: Budget) -> Self {
        self.budget = budget;
        self
    }

    pub fn served_by(mut self, servers: Arc<Servers>) -> Self {
        self.servers = servers;
        self
    }

    pub fn searching_with(mut self, engine: Option<Engine>) -> Self {
        self.engine = engine.map(Arc::new);
        self
    }

    pub fn leading(mut self, crew: Crew) -> Self {
        self.mail = Mailbox::of_main(crew.former(), crew.tasks().to_vec());
        self.role = Role::Lead(Arc::new(crew));
        self
    }

    pub fn only_looking(mut self) -> Self {
        self.only_looks = true;
        self
    }

    pub(crate) fn only_looks(&self) -> bool {
        self.only_looks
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
            engine: self.engine.clone(),
            turn: self.turn.clone(),
            servers: self.servers.clone(),
            role: Role::Helper(allowed),
            mail: self.mail.clone(),
            budget,
            only_looks: false,
        }
    }

    pub(crate) fn of_a_team(mut self, seen: Arc<Seen>, mail: Mailbox) -> Self {
        self.kit.seen = seen;
        self.mail = mail;
        self
    }

    pub(crate) fn mail(&self) -> &Mailbox {
        &self.mail
    }

    fn tells(&self) -> bool {
        let leads = self.crew().is_some();
        let always = leads && !self.budget.is_tight();
        always || self.mail.may_write()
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
        if self.engine.is_some() {
            specs.push(search_web::spec());
        }
        if talks {
            specs.extend([show_page::spec(), see_page::spec(), update_tasks::spec()]);
            if !self.kit.permissions.never_asks() {
                specs.push(ask_user::spec());
            }
        }
        let is_tight = self.budget.is_tight();
        if talks && !only_plans && (!is_tight || self.kit.panel.is_known()) {
            specs.push(use_page::spec());
        }
        if only_plans && talks {
            specs.push(propose_plan::spec());
        } else if !only_plans {
            specs.extend([
                edit_file::spec(),
                write_file::spec(),
                run_command::spec(self.kit.permissions.locks_commands()),
            ]);
            if !is_tight || !self.kit.commands.list().is_empty() {
                specs.push(check_command::spec());
            }
        }
        if self.skills.any_for_model() {
            specs.push(use_skill::spec());
        }
        if let Some(crew) = self.crew() {
            let kinds = crew.names(only_plans);
            specs.push(spawn_agent::spec(&kinds, crew.models(), only_plans));
            if !only_plans && (!is_tight || self.mail.expects_a_team()) {
                specs.push(share_tasks::spec(&kinds));
            }
        }
        specs.retain(|spec| self.role.may_use(&spec.name));
        if self.tells() {
            specs.push(tell_agent::spec(self.mail.is_main()));
        }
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
        if self.only_looks && !Allowed::looking().has(&call.name) {
            return Err(ONLY_LOOKS.into());
        }
        match call.name.as_str() {
            find_mcp_tools::NAME => input(call).map(Action::FindServed),
            use_mcp_tool::NAME => {
                let UseMcpTool { name, input } = input(call)?;
                self.served(&name, input)
            }
            tell_agent::NAME if self.tells() => input(call).map(Action::Tell),
            search_web::NAME if self.engine.is_none() => Err(no_tool(search_web::NAME)),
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
