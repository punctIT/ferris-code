use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

use agent::project::workspace::{plain, real};
use serde::{Deserialize, Serialize};

use crate::storage::SavedFile;

#[derive(Default, Serialize, Deserialize)]
struct Lists {
    folders: BTreeMap<String, BTreeSet<String>>,
}

pub struct PerFolder {
    file: SavedFile<Lists>,
    lists: Lists,
}

impl PerFolder {
    fn load(data: Option<&Path>, name: &str) -> Self {
        let file = SavedFile::new(data, name);
        let lists = file.read();
        Self { file, lists }
    }

    pub fn allowed_commands(data: Option<&Path>) -> Self {
        Self::load(data, "allowed-commands.toml")
    }

    pub fn allowed_tools(data: Option<&Path>) -> Self {
        Self::load(data, "allowed-tools.toml")
    }

    pub fn allowed_sites(data: Option<&Path>) -> Self {
        Self::load(data, "allowed-sites.toml")
    }

    pub fn approved(data: Option<&Path>) -> Self {
        Self::load(data, "approved-here.toml")
    }

    pub fn allowed_servers(data: Option<&Path>) -> Self {
        Self::load(data, "allowed-servers.toml")
    }

    pub fn servers_off(data: Option<&Path>) -> Self {
        Self::load(data, "servers-off.toml")
    }

    pub fn of(&self, folder: &str) -> BTreeSet<String> {
        let known = real_name(folder).and_then(|name| self.lists.folders.get(&name));
        known.cloned().unwrap_or_default()
    }

    pub fn add(&mut self, folder: &str, entry: &str) {
        let Some(name) = real_name(folder) else {
            return;
        };
        let list = self.lists.folders.entry(name).or_default();
        if list.insert(entry.to_owned()) {
            self.file.write(&self.lists);
        }
    }

    pub fn remove(&mut self, folder: &str, entry: &str) {
        let known = real_name(folder).and_then(|name| self.lists.folders.get_mut(&name));
        if known.is_some_and(|list| list.remove(entry)) {
            self.lists.folders.retain(|_, list| !list.is_empty());
            self.write();
        }
    }

    pub fn forget(&mut self, folder: &str) -> BTreeSet<String> {
        let forgotten = self.lists.folders.remove(&known_name(folder));
        if forgotten.is_some() {
            self.write();
        }
        forgotten.unwrap_or_default()
    }

    fn write(&self) {
        if self.lists.folders.is_empty() {
            self.file.remove();
        } else {
            self.file.write(&self.lists);
        }
    }
}

pub fn real_name(folder: &str) -> Option<String> {
    let folder = fs::canonicalize(folder).ok()?;
    Some(plain(&folder).display().to_string())
}

pub fn known_name(folder: &str) -> String {
    let folder = Path::new(folder);
    let name = real(folder).map(|real| plain(&real));
    let name = name.unwrap_or_else(|| folder.components().collect());
    name.display().to_string()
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
        let mut allowed = PerFolder::allowed_commands(Some(&data));
        let command = "cargo test -- \"a b\"\n# and 'more'";
        allowed.add(&folder("one"), command);
        allowed.add(&folder("gone"), command);
        let mut allowed = PerFolder::allowed_commands(Some(&data));
        let found = allowed.of(&folder("two/../one"));
        assert_eq!(found, BTreeSet::from([command.to_owned()]));
        assert!(allowed.of(&folder("two")).is_empty());
        assert!(allowed.of(&folder("gone")).is_empty());
        allowed.remove(&folder("one"), command);
        let allowed = PerFolder::allowed_commands(Some(&data));
        assert!(allowed.of(&folder("one")).is_empty());

        let mut allowed = allowed;
        for command in ["a", "b"] {
            allowed.add(&folder("one"), command);
            allowed.add(&folder("two"), command);
        }
        allowed.forget(&folder("one"));
        let allowed = PerFolder::allowed_commands(Some(&data));
        assert!(allowed.of(&folder("one")).is_empty());
        assert_eq!(allowed.of(&folder("two")).len(), 2);
    }
}
