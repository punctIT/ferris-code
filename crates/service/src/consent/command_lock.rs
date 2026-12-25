use std::path::Path;

use agent::project::commands::lock_is_possible;
use common::CommandLock;
use serde::{Deserialize, Serialize};

use crate::storage::SavedFile;

const FILE: &str = "command-lock.toml";

#[derive(Serialize, Deserialize)]
#[serde(default)]
struct Saved {
    on: bool,
}

impl Default for Saved {
    fn default() -> Self {
        Self { on: true }
    }
}

pub struct LockChoice {
    file: SavedFile<Saved>,
    saved: Saved,
}

impl LockChoice {
    pub fn load(data: Option<&Path>) -> Self {
        let file = SavedFile::new(data, FILE);
        let saved = file.read();
        Self { file, saved }
    }

    pub fn is_on(&self) -> bool {
        lock_is_possible() && self.saved.on
    }

    pub fn info(&self) -> CommandLock {
        CommandLock {
            possible: lock_is_possible(),
            on: self.is_on(),
        }
    }

    pub fn turn(&mut self, on: bool) {
        self.saved.on = on;
        self.file.write(&self.saved);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use agent::fake::TestFolder;

    #[test]
    fn commands_stay_locked_until_the_user_says_otherwise() {
        let test = TestFolder::new("lock-choice");
        let load = || LockChoice::load(Some(test.path()));
        assert_eq!(load().is_on(), lock_is_possible());
        load().turn(false);
        assert!(!load().is_on());
        load().turn(true);
        assert_eq!(load().info().on, lock_is_possible());
    }
}
