#[cfg(test)]
mod tests;

use std::path::{Path, PathBuf};
use std::{fs, io};

use common::{AgentModels, Choice, Effort, PermissionMode};
use serde::{Deserialize, Serialize};
use toml::Table;

use crate::look::Light;

const FILE: &str = "terminal.toml";
const FILE_OF_THE_WINDOW: &str = "settings.toml";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Saved {
    pub model: String,
    pub thinking: bool,
    pub effort: Option<Effort>,
    pub mode: PermissionMode,
    pub light: Light,
    pub shows_sessions: bool,
    pub shows_details: bool,
    pub sessions_width: u16,
    pub details_width: u16,
    pub is_still: bool,
    pub folded: Vec<String>,
    #[serde(skip)]
    pub agents: AgentModels,
}

impl Default for Saved {
    fn default() -> Self {
        let usual = Choice::default();
        Self {
            model: usual.model,
            thinking: usual.thinking,
            effort: usual.effort,
            mode: usual.mode,
            light: Light::default(),
            shows_sessions: true,
            shows_details: true,
            sessions_width: 32,
            details_width: 38,
            is_still: false,
            folded: Vec::new(),
            agents: AgentModels::default(),
        }
    }
}

impl Saved {
    pub fn read(data: &Path) -> Self {
        let table = |name: &str| {
            let text = fs::read_to_string(data.join(name)).ok()?;
            text.parse::<Table>().ok()
        };
        let window = table(FILE_OF_THE_WINDOW).unwrap_or_default();
        let own = table(FILE).and_then(|own| own.try_into().ok());
        let mut saved = own.unwrap_or_else(|| Self::like_the_window(&window));
        let agents = window.get("agent_models").cloned();
        let agents = agents.and_then(|agents| agents.try_into().ok());
        saved.agents = agents.unwrap_or_default();
        if saved.mode.never_asks() {
            saved.mode = PermissionMode::default();
        }
        saved
    }

    fn like_the_window(window: &Table) -> Self {
        let usual = Self::default();
        let part = |name: &str| window.get(name).cloned();
        let model = part("model").and_then(|model| model.try_into().ok());
        let thinking = part("thinking").and_then(|thinking| thinking.as_bool());
        let effort = part("effort").and_then(|effort| effort.try_into().ok());
        let is_still = part("reduce_motion").and_then(|still| still.as_bool());
        Self {
            model: model.unwrap_or_default(),
            thinking: thinking.unwrap_or(usual.thinking),
            effort,
            is_still: is_still.unwrap_or_default(),
            ..usual
        }
    }

    pub fn write(&self, data: &Path) -> io::Result<()> {
        let text = toml::to_string_pretty(self).map_err(io::Error::other)?;
        fs::create_dir_all(data)?;
        let fresh: PathBuf = data.join(format!("{FILE}.new"));
        fs::write(&fresh, text)?;
        fs::rename(fresh, data.join(FILE))
    }

    pub fn choice(&self) -> Choice {
        Choice {
            model: self.model.clone(),
            mode: self.mode,
            thinking: self.thinking,
            effort: self.effort,
        }
    }

    pub fn remember(&mut self, choice: &Choice) {
        self.model.clone_from(&choice.model);
        (self.thinking, self.effort) = (choice.thinking, choice.effort);
        self.mode = choice.mode;
    }
}
