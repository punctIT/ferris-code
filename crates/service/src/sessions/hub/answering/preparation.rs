use std::path::{Path, PathBuf};

use agent::context::{Budget, Setting, instructions, typed};
use agent::provider::ChatMessage;
use agent::rules::Rules;
use agent::skills::Skills;
use agent::subagent::{Crew, OwnAgents};
use agent::tools::{Kit, Toolbox};
use agent::workspace::Boundary;
use common::{MessageId, SessionKind, SessionSummary};

use crate::mcp::Pool;

pub struct Preparation {
    pub summary: SessionSummary,
    pub kit: Kit,
    pub question: Option<MessageId>,
    pub budget: Budget,
    pub home: Option<PathBuf>,
    pub typed: Option<String>,
    pub talk: Vec<ChatMessage>,
    pub servers: Option<Pool>,
}

pub struct Ready {
    pub history: Vec<ChatMessage>,
    pub tools: Option<Toolbox>,
    pub completed: Option<ChatMessage>,
}

impl Preparation {
    pub fn ready(self) -> Option<Ready> {
        let kind = self.summary.kind;
        let workspace = self.summary.workspace.as_ref();
        let workspace = workspace.filter(|_| kind == SessionKind::Code);
        let boundary = match workspace {
            Some(workspace) => Some(Boundary::new(Path::new(&workspace.folder)).ok()?),
            None => None,
        };
        let home = self.home.as_deref();
        let skills = Skills::find(boundary.as_ref(), home);
        let own = OwnAgents::find(boundary.as_ref(), home);
        let rules = Rules::find(boundary.as_ref(), home, self.budget.most).text();
        let in_folder = boundary.is_some();
        let room = self.budget.catalog_bytes();
        let known_skills = skills.catalog(room).filter(|_| in_folder);
        let known_agents = own.catalog(room / 2).filter(|_| in_folder);
        let mut history = vec![instructions(Setting {
            kind,
            workspace,
            tools: in_folder,
            skills: known_skills.as_deref(),
            agents: known_agents.as_deref(),
            rules: rules.as_deref(),
        })];
        history.extend(self.talk);
        let crew = Crew::new(workspace, rules.as_deref(), own);
        let completed = self.typed.and_then(|text| {
            let grants = &self.kit.permissions.grants;
            let crew = in_folder.then_some(&crew);
            typed::whole(&text, &skills, crew, self.budget.most, grants)
        });
        let completed = completed.map(ChatMessage::user);
        if let Some(message) = &completed {
            history.pop();
            history.push(message.clone());
        }
        let turn = self.question.map_or(0, |question| question.0);
        let tools = boundary.map(|boundary| {
            let tools = Toolbox::new(boundary, skills.into(), self.kit, turn).leading(crew);
            match self.servers {
                Some(pool) => {
                    pool.refresh(true);
                    tools.served_by(pool.servers, self.budget)
                }
                None => tools,
            }
        });
        Some(Ready {
            history,
            tools,
            completed,
        })
    }
}
