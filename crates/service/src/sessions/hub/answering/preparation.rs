use std::path::{Path, PathBuf};

use agent::context::{Budget, Setting, instructions};
use agent::provider::ChatMessage;
use agent::rules::Rules;
use agent::skills::Skills;
use agent::tools::{Kit, Toolbox, most_bytes};
use agent::workspace::Boundary;
use common::{MessageId, SessionKind, SessionSummary};

pub struct Preparation {
    pub summary: SessionSummary,
    pub kit: Kit,
    pub question: Option<MessageId>,
    pub budget: Budget,
    pub home: Option<PathBuf>,
    pub typed: Option<String>,
    pub talk: Vec<ChatMessage>,
}

pub struct Ready {
    pub history: Vec<ChatMessage>,
    pub tools: Option<Toolbox>,
    pub skill: Option<ChatMessage>,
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
        let rules = Rules::find(boundary.as_ref(), home, self.budget.most).text();
        let catalog = boundary
            .as_ref()
            .and_then(|_| skills.catalog(self.budget.catalog_bytes()));
        let mut history = vec![instructions(Setting {
            kind,
            workspace,
            tools: boundary.is_some(),
            skills: catalog.as_deref(),
            rules: rules.as_deref(),
        })];
        history.extend(self.talk);
        let skill = self.typed.and_then(|typed| {
            let room = most_bytes(self.budget.most);
            let grants = &self.kit.permissions.grants;
            let text = skills.started_by(&typed, room, grants)?;
            Some(ChatMessage::user(text))
        });
        if let Some(skill) = &skill {
            history.pop();
            history.push(skill.clone());
        }
        let turn = self.question.map_or(0, |question| question.0);
        let tools = boundary.map(|boundary| Toolbox::new(boundary, skills.into(), self.kit, turn));
        Some(Ready {
            history,
            tools,
            skill,
        })
    }
}
