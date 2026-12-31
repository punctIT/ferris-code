use common::client::suggestions::{Typed, best, only_mention};
use common::{AgentInfo, SkillInfo, SubagentKind};

use crate::desk::{Action, Command, Desk};
use crate::stage::composer::{Composer, Outcome};

const TASK_OF_AN_AGENT: &str = "what it should do";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    pub name: String,
    pub about: String,
    waits_for_words: bool,
    pub command: Option<Command>,
}

impl Entry {
    fn of_command(command: Command) -> Self {
        Self {
            name: command.name().to_owned(),
            about: command.description().to_owned(),
            waits_for_words: command.hint().is_some(),
            command: Some(command),
        }
    }

    fn of_skill(skill: &SkillInfo) -> Self {
        Self {
            name: skill.name.clone(),
            about: skill.description.clone(),
            waits_for_words: true,
            command: None,
        }
    }

    fn of_agent(agent: &AgentInfo) -> Self {
        Self {
            name: agent.kind.name().to_owned(),
            about: agent.description.clone(),
            waits_for_words: true,
            command: None,
        }
    }
}

fn matching(desk: &Desk, typed: &Typed) -> Vec<Entry> {
    let (prompts, scope) = (desk.prompts(), desk.scope());
    let name = |entry: &Entry| entry.name.clone();
    let found = |all: Vec<Entry>, typed: &str| {
        let named: Vec<(String, Entry)> = all.into_iter().map(|e| (name(&e), e)).collect();
        let best = best(named.iter(), typed, |(name, _)| name.as_str());
        best.into_iter().map(|(_, entry)| entry.clone()).collect()
    };
    match typed {
        Typed::Command(typed) => {
            let skills = prompts.skills.iter().map(Entry::of_skill);
            let commands = Command::offered(prompts, scope).map(Entry::of_command);
            found(skills.chain(commands).collect(), typed)
        }
        Typed::Agent { name: typed, .. } if scope.in_folder => {
            let can_start = |agent: &&AgentInfo| {
                if scope.mode.only_plans() {
                    agent.can.look && agent.kind != SubagentKind::General
                } else {
                    agent.can.anything()
                }
            };
            let agents = prompts.agents.iter().filter(can_start);
            found(agents.map(Entry::of_agent).collect(), typed)
        }
        Typed::Agent { .. } => Vec::new(),
    }
}

pub fn missing_words(text: &str, desk: &Desk) -> Option<String> {
    let prompts = desk.prompts();
    if let Some(name) = only_mention(text) {
        let known = desk.scope().in_folder && prompts.agents.iter().any(|a| a.is_called(name));
        return known.then(|| TASK_OF_AN_AGENT.to_owned());
    }
    let name = text.strip_prefix('/')?.strip_suffix(' ')?;
    if let Some(command) = Command::typed(text, prompts, desk.scope()) {
        return command.hint().map(str::to_owned);
    }
    let skill = prompts.skills.iter().find(|skill| skill.name == name)?;
    skill.hint.clone()
}

impl Composer {
    pub(super) fn follow(&mut self, desk: &Desk) {
        let text = self.buffer.text();
        let cursor = text[..self.buffer.cursor()].chars().count();
        let Some(typed) = Typed::at(text, Some(cursor)) else {
            self.list.close();
            self.entries.clear();
            return;
        };
        self.entries = matching(desk, &typed);
        self.list.follow(&typed, self.entries.len());
    }

    pub(super) fn pick(&mut self, sends: bool) -> Outcome {
        let Some(entry) = self.entries.get(self.list.selected).cloned() else {
            return Outcome::Ignored;
        };
        if let Some(command) = entry.command.filter(|_| sends && !entry.waits_for_words) {
            self.clear();
            return Outcome::Does(Action::Run(command));
        }
        let place = self.list.place.clone();
        let sign = &self.buffer.text()[place.start..=place.start];
        let written = format!("{sign}{} ", entry.name);
        self.buffer.put(place, &written);
        self.list.close();
        Outcome::Taken
    }

    pub(super) fn first_entry(&self, shown: usize) -> usize {
        self.list.selected.saturating_sub(shown.saturating_sub(1))
    }
}
