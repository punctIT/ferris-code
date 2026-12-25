use std::path::{Path, PathBuf};

use agent::context::user_message;
use agent::context::{Budget, Setting, instructions};
use agent::project::workspace::Boundary;
use agent::prompts::rules::Rules;
use agent::prompts::skills::Skills;
use agent::provider::ChatMessage;
use agent::subagent::{Crew, OtherModels, OwnAgents};
use agent::tools::{Kit, Toolbox, at_a_glance};
use agent::web::Engine;
use chrono::Local;
use common::{MessageId, SessionKind, SessionSummary, TeamTask};

use crate::mcp::Pool;

pub struct Preparation {
    pub summary: SessionSummary,
    pub kit: Kit,
    pub question: Option<MessageId>,
    pub budget: Budget,
    pub home: Option<PathBuf>,
    pub typed: Option<String>,
    pub talk: Vec<ChatMessage>,
    pub is_aside: bool,
    pub former: Vec<String>,
    pub team_tasks: Vec<TeamTask>,
    pub servers: Option<Pool>,
    pub engine: Option<Engine>,
    pub models: OtherModels,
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
        let is_new = self.talk.len() == 1;
        history.extend(self.talk);
        let inside = boundary.as_ref().map(at_a_glance);
        let mut crew = Crew::new(workspace, rules.as_deref(), own)
            .choosing_from(self.models)
            .after(self.former)
            .with_a_list(self.team_tasks);
        if let Some(inside) = &inside {
            crew = crew.seeing(inside);
        }
        let completed = self.typed.and_then(|text| {
            let permissions = &self.kit.permissions;
            let crew = in_folder.then_some(&crew);
            let whole = user_message::whole(&text, &skills, crew, self.budget.most, permissions);
            match inside.filter(|_| is_new) {
                Some(inside) => {
                    let today = Local::now().format("%Y-%m-%d").to_string();
                    let text = whole.as_deref().unwrap_or(&text);
                    Some(user_message::at_the_start(text, &inside, &today))
                }
                None => whole,
            }
        });
        let completed = completed.map(ChatMessage::user);
        let completed = completed.map(|message| {
            let typed = history.pop();
            let pictures = typed.map_or(Vec::new(), |typed| typed.pictures().to_vec());
            let message = message.with_pictures(pictures);
            history.push(message.clone());
            message
        });
        let turn = self.question.map_or(0, |question| question.0);
        let tools = boundary.map(|boundary| {
            let tools = Toolbox::new(boundary, skills.into(), self.kit, turn)
                .within(self.budget)
                .leading(crew)
                .searching_with(self.engine);
            let tools = match self.is_aside {
                true => tools.only_looking(),
                false => tools,
            };
            match self.servers {
                Some(pool) => {
                    pool.refresh(true);
                    tools.served_by(pool.servers)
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
