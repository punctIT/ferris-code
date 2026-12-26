use std::path::Path;

use common::AllowedModels;
use serde::{Deserialize, Serialize};

use crate::storage::SavedFile;

const FILE: &str = "agent-models.toml";

#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
struct Saved {
    allowed: AllowedModels,
}

pub struct ModelsForAgents {
    file: SavedFile<Saved>,
    saved: Saved,
}

impl ModelsForAgents {
    pub fn load(data: Option<&Path>) -> Self {
        let file = SavedFile::new(data, FILE);
        let saved = file.read();
        Self { file, saved }
    }

    pub fn allowed(&self) -> AllowedModels {
        self.saved.allowed
    }

    pub fn allow(&mut self, allowed: AllowedModels) {
        self.saved.allowed = allowed;
        self.file.write(&self.saved);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use agent::fake::TestFolder;

    #[test]
    fn agents_keep_the_model_until_the_user_says_otherwise() {
        let test = TestFolder::new("agent-models");
        let load = || ModelsForAgents::load(Some(test.path()));
        assert_eq!(load().allowed(), AllowedModels::SameModel);
        for allowed in AllowedModels::ALL {
            load().allow(allowed);
            assert_eq!(load().allowed(), allowed);
        }
        test.write(FILE, "allowed = \"whatever\"");
        assert_eq!(load().allowed(), AllowedModels::SameModel);
    }
}
