use common::{AgentInfo, Prompts, SessionKind, SkillInfo, SubagentKind};

use crate::state::composer::suggestions::typed::only_mention;
use crate::state::composer::suggestions::{AppCommand, Scope, Typed};

const TASK_OF_AN_AGENT: &str = "what it should do";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Entry<'a> {
    App(AppCommand),
    Skill(&'a SkillInfo),
    Agent(&'a AgentInfo),
    ChooseFolder,
}

impl<'a> Entry<'a> {
    pub fn matching(prompts: &'a Prompts, scope: Scope, typed: &Typed) -> Vec<Self> {
        match typed {
            Typed::Command(name) => {
                let commands = AppCommand::offered(prompts, scope).map(Self::App);
                best(prompts.skills.iter().map(Self::Skill).chain(commands), name)
            }
            Typed::Agent { name, .. } if scope.in_folder => {
                let agents = prompts.agents.iter();
                let ready = agents.filter(|agent| can_start(agent, scope));
                best(ready.map(Self::Agent), name)
            }
            Typed::Agent { name, .. } => {
                let can_choose = scope.kind == SessionKind::Code && !scope.in_session;
                let entry = (can_choose && name.is_empty()).then_some(Self::ChooseFolder);
                entry.into_iter().collect()
            }
        }
    }

    pub fn name(&self) -> &'a str {
        match self {
            Self::App(command) => command.name(),
            Self::Skill(skill) => &skill.name,
            Self::Agent(agent) => agent.kind.name(),
            Self::ChooseFolder => "Choose a folder",
        }
    }

    pub fn shown(&self) -> String {
        match self {
            Self::App(_) | Self::Skill(_) => format!("/{}", self.name()),
            Self::Agent(_) => format!("@{}", self.name()),
            Self::ChooseFolder => self.name().to_owned(),
        }
    }

    pub fn description(&self) -> &'a str {
        match self {
            Self::App(command) => command.description(),
            Self::Skill(skill) => &skill.description,
            Self::Agent(agent) => &agent.description,
            Self::ChooseFolder => "Agents work on the files of a project",
        }
    }

    pub fn hint(&self) -> Option<&'a str> {
        match self {
            Self::Skill(skill) => skill.hint.as_deref(),
            Self::App(command) => command.hint(),
            Self::Agent(_) | Self::ChooseFolder => None,
        }
    }
}

pub fn missing_words<'a>(text: &str, prompts: &'a Prompts, scope: Scope) -> Option<&'a str> {
    if let Some(name) = only_mention(text) {
        let known = scope.in_folder && prompts.agents.iter().any(|agent| agent.is_called(name));
        return known.then_some(TASK_OF_AN_AGENT);
    }
    let name = text.strip_prefix('/')?.strip_suffix(' ')?;
    if let Some(command) = AppCommand::typed(text, prompts, scope) {
        return command.hint();
    }
    let skill = prompts.skills.iter().find(|skill| skill.name == name)?;
    skill.hint.as_deref()
}

fn can_start(agent: &AgentInfo, scope: Scope) -> bool {
    if scope.mode.only_plans() {
        agent.can.look && agent.kind != SubagentKind::General
    } else {
        agent.can.anything()
    }
}

fn best<'a>(all: impl Iterator<Item = Entry<'a>>, typed: &str) -> Vec<Entry<'a>> {
    let ranked = all.filter_map(|entry| Some((rank(entry.name(), typed)?, entry)));
    let mut found: Vec<(u8, Entry<'a>)> = ranked.collect();
    found.sort_by_key(|(rank, _)| *rank);
    found.into_iter().map(|(_, entry)| entry).collect()
}

fn rank(name: &str, typed: &str) -> Option<u8> {
    let (name, typed) = (name.to_lowercase(), typed.to_lowercase());
    let at = name.find(&typed)?;
    Some(match &name[..at] {
        "" => 0,
        before if before.ends_with(['-', '_', ':', '.']) => 1,
        _ => 2,
    })
}

#[cfg(test)]
mod tests {
    use common::{Abilities, Origin, PermissionMode};

    use super::*;

    const HOME: Scope = Scope {
        kind: SessionKind::Code,
        in_session: false,
        in_folder: true,
        mode: PermissionMode::AskBeforeEdits,
    };
    const SESSION: Scope = Scope {
        in_session: true,
        ..HOME
    };
    const NO_FOLDER: Scope = Scope {
        in_folder: false,
        ..HOME
    };
    const PLAN: Scope = Scope {
        mode: PermissionMode::Plan,
        ..HOME
    };

    fn prompts() -> Prompts {
        let skill = |name: &str, hint: Option<&str>| SkillInfo {
            name: name.into(),
            description: String::new(),
            hint: hint.map(str::to_owned),
            origin: Origin::Project,
            file: None,
        };
        let agent = |kind: SubagentKind, look, change_files| AgentInfo {
            kind,
            description: String::new(),
            can: Abilities {
                look,
                change_files,
                run_commands: false,
                use_servers: false,
            },
            model: None,
            origin: Origin::Personal,
            file: None,
        };
        let own = |name: &str| SubagentKind::Own(name.into());
        let skills = vec![
            skill("code-review", Some("[file]")),
            skill("prepare", None),
            skill("review", None),
            skill("search", None),
        ];
        let agents = vec![
            agent(SubagentKind::Explore, true, false),
            agent(SubagentKind::General, true, true),
            agent(own("code-reviewer"), true, false),
            agent(own("Reviewer"), true, true),
            agent(own("surfer"), false, false),
            agent(own("writer"), false, true),
        ];
        Prompts { skills, agents }
    }

    fn names(scope: Scope, typed: &str) -> Vec<String> {
        let prompts = prompts();
        let typed = Typed::at(typed, None).unwrap();
        let found = Entry::matching(&prompts, scope, &typed);
        found.iter().map(|entry| entry.name().to_owned()).collect()
    }

    #[test]
    fn the_best_matches_come_first() {
        assert_eq!(names(HOME, "/Re"), ["review", "code-review", "prepare"]);
        assert_eq!(
            names(SESSION, "/re"),
            ["review", "rename", "code-review", "prepare"]
        );
        assert_eq!(names(HOME, "/folder"), ["folder"]);
        assert!(names(SESSION, "/folder").is_empty());
        assert_eq!(names(HOME, "/").len(), 12);
        assert_eq!(
            names(HOME, "ask @re"),
            ["Reviewer", "code-reviewer", "explore"]
        );
    }

    #[test]
    fn a_skill_takes_the_place_of_a_command_with_its_name() {
        assert_eq!(names(HOME, "/sear"), ["search"]);
        let typed = |text| AppCommand::typed(text, &prompts(), SESSION);
        assert_eq!(typed("/search"), None);
        assert_eq!(typed("/settings "), Some(AppCommand::Settings));
        assert_eq!(typed("/settings of the app"), None);
        assert_eq!(typed("settings"), None);
    }

    #[test]
    fn a_question_on_the_side_is_told_apart() {
        let aside = |text, scope| {
            let prompts = prompts();
            let typed = AppCommand::with_words(text, &prompts, scope);
            typed.map(|(command, words)| (command, words.to_owned()))
        };
        let why = Some((AppCommand::Btw, "why\nthis?".to_owned()));
        assert_eq!(aside("/btw  why\nthis? ", SESSION), why);
        assert_eq!(aside("/btw ", SESSION), None);
        assert_eq!(aside("/btw why", HOME), None);
        assert_eq!(aside("/by why", SESSION), None);
        assert_eq!(aside("/copy that", SESSION), None);
        let hint = |text| missing_words(text, &prompts(), SESSION).map(str::to_owned);
        assert_eq!(hint("/btw ").as_deref(), Some("your question"));
        assert_eq!(hint("/btw a"), None);
        assert_eq!(hint("/copy "), None);
        assert_eq!(names(SESSION, "/bt"), ["btw"]);
    }

    #[test]
    fn a_team_can_be_followed_only_where_there_is_one() {
        assert_eq!(names(SESSION, "/tea"), ["team"]);
        assert!(names(HOME, "/tea").is_empty());
        let chat = Scope {
            in_folder: false,
            ..SESSION
        };
        assert!(names(chat, "/tea").is_empty());
    }

    #[test]
    fn only_agents_that_can_start_are_offered() {
        let all = ["explore", "general", "code-reviewer", "Reviewer", "writer"];
        assert_eq!(names(HOME, "@"), all);
        assert_eq!(names(PLAN, "@"), ["explore", "code-reviewer", "Reviewer"]);
        assert_eq!(names(NO_FOLDER, "@"), ["Choose a folder"]);
        assert!(names(NO_FOLDER, "@re").is_empty());
        let chat = Scope {
            kind: SessionKind::Chat,
            ..NO_FOLDER
        };
        assert!(names(chat, "@").is_empty());
    }

    #[test]
    fn what_is_missing_is_hinted_until_it_is_written() {
        let hint = |text| missing_words(text, &prompts(), HOME).map(str::to_owned);
        assert_eq!(hint("/code-review ").as_deref(), Some("[file]"));
        assert_eq!(hint("/code-review a"), None);
        assert_eq!(hint("/review "), None);
        assert_eq!(hint("@reviewer ").as_deref(), Some(TASK_OF_AN_AGENT));
        assert_eq!(hint("@somebody "), None);
        assert_eq!(hint("@reviewer look"), None);
    }
}
