mod find;

use std::path::{Path, PathBuf};

use common::{Effort, Origin};

use crate::project::workspace::Boundary;
use crate::prompts::markdown::{Shelf, catalog};
use crate::tools::Allowed;

pub use find::describes_an_agent;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OwnAgent {
    pub name: String,
    pub description: String,
    pub allowed: Allowed,
    pub model: Option<String>,
    pub effort: Option<Effort>,
    pub origin: Origin,
    pub file: PathBuf,
    pub(in crate::subagent) instructions: String,
}

impl OwnAgent {
    fn is_called(&self, name: &str) -> bool {
        self.name.to_lowercase() == name.to_lowercase()
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct OwnAgents(Vec<OwnAgent>);

impl OwnAgents {
    pub fn find(project: Option<&Boundary>, home: Option<&Path>) -> Self {
        let mut agents: Vec<OwnAgent> = Vec::new();
        let shelves = [project.map(Shelf::Project), home.map(Shelf::Personal)];
        for agent in shelves.into_iter().flatten().flat_map(find::on) {
            if !agents.iter().any(|known| known.is_called(&agent.name)) {
                agents.push(agent);
            }
        }
        agents.sort_by_key(|agent| agent.name.to_lowercase());
        Self(agents)
    }

    pub fn iter(&self) -> impl Iterator<Item = &OwnAgent> + Clone {
        self.0.iter()
    }

    pub fn named(&self, name: &str) -> Option<&OwnAgent> {
        self.iter().find(|agent| agent.is_called(name))
    }

    pub fn catalog(&self, most_bytes: usize) -> Option<String> {
        let agents = self.iter().filter(|agent| !agent.allowed.is_empty());
        let agents = agents.map(|agent| (agent.name.as_str(), agent.description.as_str()));
        catalog(agents, most_bytes)
    }
}

#[cfg(test)]
mod tests;
