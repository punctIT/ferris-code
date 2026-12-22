use std::collections::BTreeMap;

use common::Thinking;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SavedModel {
    pub id: String,
    pub name: Option<String>,
    pub context_window: Option<u32>,
    pub longest_answer: Option<u32>,
    #[serde(default)]
    pub thinking: Thinking,
    pub tokens_per_minute: Option<u32>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SavedProvider {
    #[serde(default = "yes")]
    pub enabled: bool,
    pub address: Option<String>,
    #[serde(default)]
    pub models: Vec<SavedModel>,
}

fn yes() -> bool {
    true
}

impl Default for SavedProvider {
    fn default() -> Self {
        Self {
            enabled: true,
            address: None,
            models: Vec::new(),
        }
    }
}

pub const FILE: &str = "providers.toml";

pub type Saved = BTreeMap<String, SavedProvider>;
