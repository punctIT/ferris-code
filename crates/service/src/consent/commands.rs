use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

use agent::workspace::plain;
use serde::{Deserialize, Serialize};

use crate::storage::SavedFile;

const FILE: &str = "allowed-commands.toml";

#[derive(Default, Serialize, Deserialize)]
struct Commands {
    folders: BTreeMap<String, BTreeSet<String>>,
}

pub struct AllowedCommands {
    file: SavedFile<Commands>,
    commands: Commands,
}

impl AllowedCommands {
    pub fn load(data: Option<&Path>) -> Self {
        let file = SavedFile::new(data, FILE);
        let commands = file.read();
        Self { file, commands }
    }

    pub fn in_folder(&self, folder: &str) -> BTreeSet<String> {
        let known = name(folder).and_then(|name| self.commands.folders.get(&name));
        known.cloned().unwrap_or_default()
    }

    pub fn add(&mut self, folder: &str, command: &str) {
        let Some(name) = name(folder) else {
            return;
        };
        let commands = self.commands.folders.entry(name).or_default();
        if commands.insert(command.to_owned()) {
            self.file.write(&self.commands);
        }
    }
}

fn name(folder: &str) -> Option<String> {
    let folder = fs::canonicalize(folder).ok()?;
    Some(plain(&folder).display().to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use agent::fake::TestFolder;

    #[test]
    fn a_command_is_allowed_only_in_its_folder() {
        let test = TestFolder::new("allowed");
        test.write("one/a.txt", "");
        test.write("two/a.txt", "");
        let folder = |name: &str| test.path().join(name).display().to_string();
        let data = test.path().join("data");
        let mut allowed = AllowedCommands::load(Some(&data));
        let command = "cargo test -- \"a b\"\n# and 'more'";
        allowed.add(&folder("one"), command);
        allowed.add(&folder("gone"), command);
        let allowed = AllowedCommands::load(Some(&data));
        let found = allowed.in_folder(&folder("two/../one"));
        assert_eq!(found, BTreeSet::from([command.to_owned()]));
        assert!(allowed.in_folder(&folder("two")).is_empty());
        assert!(allowed.in_folder(&folder("gone")).is_empty());
    }
}
