use common::{SessionKind, SkillInfo};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AppCommand {
    New,
    Folder,
    Rename,
    Pin,
    Copy,
    Compact,
    Delete,
    Search,
    Skills,
    Providers,
    Usage,
    Settings,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Scope {
    pub kind: SessionKind,
    pub in_session: bool,
}

impl AppCommand {
    const ALL: [Self; 12] = [
        Self::New,
        Self::Folder,
        Self::Rename,
        Self::Pin,
        Self::Copy,
        Self::Compact,
        Self::Delete,
        Self::Search,
        Self::Skills,
        Self::Providers,
        Self::Usage,
        Self::Settings,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::New => "new",
            Self::Folder => "folder",
            Self::Rename => "rename",
            Self::Pin => "pin",
            Self::Copy => "copy",
            Self::Compact => "compact",
            Self::Delete => "delete",
            Self::Search => "search",
            Self::Skills => "skills",
            Self::Providers => "providers",
            Self::Usage => "usage",
            Self::Settings => "settings",
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::New => "Start a new session",
            Self::Folder => "Choose the folder to work in",
            Self::Rename => "Rename this session",
            Self::Pin => "Pin this session to the top, or unpin it",
            Self::Copy => "Copy the whole conversation",
            Self::Compact => "Summarize the conversation to make room for more",
            Self::Delete => "Delete this session",
            Self::Search => "Find a session",
            Self::Skills => "See your skills and learn how to add one",
            Self::Providers => "Add a key and connect models",
            Self::Usage => "See what you used and what is left",
            Self::Settings => "Open settings",
        }
    }

    fn fits(self, scope: Scope) -> bool {
        match self {
            Self::New | Self::Rename | Self::Pin | Self::Copy | Self::Compact | Self::Delete => {
                scope.in_session
            }
            Self::Folder => !scope.in_session && scope.kind == SessionKind::Code,
            Self::Search | Self::Skills | Self::Providers | Self::Usage | Self::Settings => true,
        }
    }

    pub fn typed(text: &str, skills: &[SkillInfo], scope: Scope) -> Option<Self> {
        let name = typed_name(text.trim_end())?;
        Self::offered(skills, scope).find(|command| command.name() == name)
    }

    fn offered(skills: &[SkillInfo], scope: Scope) -> impl Iterator<Item = Self> {
        let free = |command: &Self| !skills.iter().any(|skill| skill.name == command.name());
        let commands = Self::ALL.into_iter();
        commands.filter(move |command| command.fits(scope) && free(command))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Entry<'a> {
    App(AppCommand),
    Skill(&'a SkillInfo),
}

impl<'a> Entry<'a> {
    pub fn matching(skills: &'a [SkillInfo], scope: Scope, name: &str) -> Vec<Self> {
        let commands = AppCommand::offered(skills, scope).map(Self::App);
        let all = skills.iter().map(Self::Skill).chain(commands);
        let mut found: Vec<(u8, Self)> = all
            .filter_map(|entry| Some((rank(entry.name(), name)?, entry)))
            .collect();
        found.sort_by_key(|(rank, _)| *rank);
        found.into_iter().map(|(_, entry)| entry).collect()
    }

    pub fn name(&self) -> &'a str {
        match self {
            Self::App(command) => command.name(),
            Self::Skill(skill) => &skill.name,
        }
    }

    pub fn description(&self) -> &'a str {
        match self {
            Self::App(command) => command.description(),
            Self::Skill(skill) => &skill.description,
        }
    }

    pub fn hint(&self) -> Option<&'a str> {
        match self {
            Self::App(_) => None,
            Self::Skill(skill) => skill.hint.as_deref(),
        }
    }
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

pub fn typed_name(text: &str) -> Option<&str> {
    let name = text.strip_prefix('/')?;
    (!name.contains(|c: char| c.is_whitespace() || c == '/')).then_some(name)
}

pub fn missing_arguments<'a>(text: &str, skills: &'a [SkillInfo]) -> Option<&'a str> {
    let name = text.strip_prefix('/')?.strip_suffix(' ')?;
    let skill = skills.iter().find(|skill| skill.name == name)?;
    skill.hint.as_deref()
}

#[derive(Default)]
pub struct CommandList {
    pub open: bool,
    pub selected: usize,
    pub completed: bool,
    typed: String,
    dismissed: bool,
}

impl CommandList {
    pub fn follow(&mut self, text: &str, found: usize) -> bool {
        let started = self.typed.is_empty();
        if self.typed != text {
            text.clone_into(&mut self.typed);
            self.selected = 0;
            self.dismissed = false;
        }
        self.open = found > 0 && !self.dismissed;
        self.selected = self.selected.min(found.saturating_sub(1));
        started
    }

    pub fn close(&mut self) {
        self.open = false;
        self.typed.clear();
    }

    pub fn dismiss(&mut self) {
        self.open = false;
        self.dismissed = true;
    }

    pub fn step(&mut self, forward: bool, count: usize) {
        let count = count.max(1);
        let step = if forward { 1 } else { count - 1 };
        self.selected = (self.selected + step) % count;
    }
}

#[cfg(test)]
mod tests {
    use common::SkillOrigin;

    use super::*;

    const HOME: Scope = Scope {
        kind: SessionKind::Code,
        in_session: false,
    };
    const SESSION: Scope = Scope {
        kind: SessionKind::Code,
        in_session: true,
    };

    fn skills() -> Vec<SkillInfo> {
        let skill = |name: &str, hint: Option<&str>| SkillInfo {
            name: name.into(),
            description: String::new(),
            hint: hint.map(str::to_owned),
            origin: SkillOrigin::Project,
            file: String::new(),
        };
        vec![
            skill("code-review", Some("[file]")),
            skill("prepare", None),
            skill("review", None),
            skill("search", None),
        ]
    }

    fn names(scope: Scope, typed: &str) -> Vec<String> {
        let skills = skills();
        let found = Entry::matching(&skills, scope, typed);
        found.iter().map(|entry| entry.name().to_owned()).collect()
    }

    #[test]
    fn the_best_matches_come_first() {
        assert_eq!(names(HOME, "Re"), ["review", "code-review", "prepare"]);
        assert_eq!(
            names(SESSION, "re"),
            ["review", "rename", "code-review", "prepare"]
        );
        assert_eq!(names(HOME, "folder"), ["folder"]);
        assert!(names(SESSION, "folder").is_empty());
        assert_eq!(names(HOME, "").len(), 9);
    }

    #[test]
    fn a_skill_takes_the_place_of_a_command_with_its_name() {
        assert_eq!(names(HOME, "sear"), ["search"]);
        let typed = |text| AppCommand::typed(text, &skills(), SESSION);
        assert_eq!(typed("/search"), None);
        assert_eq!(typed("/settings "), Some(AppCommand::Settings));
        assert_eq!(typed("/settings of the app"), None);
        assert_eq!(typed("settings"), None);
    }

    #[test]
    fn arguments_are_hinted_until_they_are_written() {
        let hint = |text| missing_arguments(text, &skills()).map(str::to_owned);
        assert_eq!(hint("/code-review ").as_deref(), Some("[file]"));
        assert_eq!(hint("/code-review a"), None);
        assert_eq!(hint("/review "), None);
    }

    #[test]
    fn the_list_follows_what_is_typed() {
        assert_eq!(typed_name("/re"), Some("re"));
        assert_eq!(typed_name("/usr/bin"), None);
        assert_eq!(typed_name("/review now"), None);
        assert_eq!(typed_name(" /re"), None);

        let mut list = CommandList::default();
        assert!(list.follow("/", 3) && list.open);
        list.step(false, 3);
        assert_eq!(list.selected, 2);
        assert!(!list.follow("/", 3));
        list.dismiss();
        list.follow("/", 3);
        assert!(!list.open);
        list.follow("/r", 2);
        assert_eq!((list.open, list.selected), (true, 0));
        list.follow("/rx", 0);
        assert!(!list.open);
        list.close();
        assert!(list.follow("/", 3));
    }
}
