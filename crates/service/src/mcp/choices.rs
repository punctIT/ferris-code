use std::path::Path;
use std::sync::Arc;

use agent::mcp::{Allowance, Definition, Wanted, mark_of};

use crate::consent::PerFolder;
use crate::mcp::own_servers::OwnServers;
use crate::storage::Keys;

pub struct Choices {
    pub own: OwnServers,
    allowed: PerFolder,
    off: PerFolder,
}

impl Choices {
    pub fn load(data: Option<&Path>, keys: Arc<dyn Keys>) -> Self {
        Self {
            own: OwnServers::load(data, keys),
            allowed: PerFolder::allowed_servers(data),
            off: PerFolder::servers_off(data),
        }
    }

    pub fn allow(&mut self, folder: &str, definition: &Definition) {
        self.off.remove(folder, &definition.name);
        self.allowed.add(folder, &definition.mark());
    }

    pub fn always_allow(&mut self, folder: &str, whole: &str) {
        self.allowed.add(folder, &mark_of(whole));
    }

    pub fn forget(&mut self, folder: &str) {
        self.allowed.forget(folder);
        self.off.forget(folder);
    }

    pub fn turn_off(&mut self, folder: &str, name: &str) {
        self.off.add(folder, name);
    }

    pub fn wanted(&self, folder: Option<&str>, project: Vec<Definition>) -> Vec<Wanted> {
        let of = |list: &PerFolder| folder.map(|folder| list.of(folder)).unwrap_or_default();
        let (allowed, off) = (of(&self.allowed), of(&self.off));
        let project = project.into_iter().map(|definition| {
            let allowance = if off.contains(&definition.name) {
                Allowance::Off
            } else if allowed.contains(&definition.mark()) {
                Allowance::Given
            } else {
                Allowance::Wanted
            };
            Wanted {
                definition,
                allowance,
            }
        });
        let mut wanted: Vec<Wanted> = project.collect();
        for own in self.own.wanted() {
            let name = &own.definition.name;
            if !wanted.iter().any(|w| w.definition.name == *name) {
                wanted.push(own);
            }
        }
        wanted
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::storage::MemoryKeys;
    use agent::fake::TestFolder;
    use agent::mcp::in_text;
    use common::{McpDraft, McpPlace, Origin};

    #[test]
    fn a_server_of_a_project_waits_for_a_yes_to_exactly_what_it_starts() {
        let test = TestFolder::new("choices");
        test.write("app/a.txt", "");
        let folder = test.path().join("app").display().to_string();
        let project = |command: &str| {
            let text = format!(r#"{{"notes": {{"command": "{command}"}}}}"#);
            in_text(&text, Origin::Project).unwrap()
        };
        let data = test.path().join("data");
        let load = || Choices::load(Some(&data), Arc::new(MemoryKeys::default()));
        let mut choices = load();
        let allowance = |choices: &Choices, command: &str| {
            choices.wanted(Some(&folder), project(command))[0].allowance
        };
        assert_eq!(allowance(&choices, "node"), Allowance::Wanted);
        choices.always_allow(&folder, &project("node")[0].whole());
        let mut choices = load();
        assert_eq!(allowance(&choices, "node"), Allowance::Given);
        assert_eq!(allowance(&choices, "other"), Allowance::Wanted);
        choices.turn_off(&folder, "notes");
        assert_eq!(allowance(&choices, "node"), Allowance::Off);
        choices.allow(&folder, &project("other")[0]);
        assert_eq!(allowance(&choices, "other"), Allowance::Given);
    }

    #[test]
    fn a_server_of_the_project_wins_over_the_same_name() {
        let mut choices = Choices::load(None, Arc::new(MemoryKeys::default()));
        for name in ["notes", "mail"] {
            let draft = McpDraft {
                instead_of: None,
                name: name.into(),
                place: McpPlace::Program("node".into()),
                key: None,
                secrets: Vec::new(),
            };
            choices.own.save(draft).unwrap();
        }
        let project = in_text(r#"{"notes": {"command": "x"}}"#, Origin::Project).unwrap();
        let wanted = choices.wanted(Some("C:\\none"), project);
        let seen: Vec<_> = wanted
            .iter()
            .map(|w| (w.definition.name.as_str(), w.definition.origin, w.allowance))
            .collect();
        assert_eq!(
            seen,
            [
                ("notes", Origin::Project, Allowance::Wanted),
                ("mail", Origin::Personal, Allowance::Given),
            ]
        );
    }
}
