use std::collections::BTreeMap;

use common::{Effort, Sight, Speaks, Thinking};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SavedModel {
    pub id: String,
    pub name: Option<String>,
    pub context_window: Option<u32>,
    pub longest_answer: Option<u32>,
    #[serde(default)]
    pub thinking: Thinking,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub efforts: Vec<Effort>,
    #[serde(default)]
    pub sight: Sight,
    pub tokens_per_minute: Option<u32>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub refuses_tools: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub draws: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SavedOwn {
    pub name: String,
    #[serde(default)]
    pub speaks: Speaks,
    #[serde(default)]
    pub models: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub window: Option<u32>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SavedProvider {
    #[serde(default = "yes")]
    pub enabled: bool,
    pub address: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub own: Option<SavedOwn>,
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
            own: None,
            models: Vec::new(),
        }
    }
}

pub const FILE: &str = "providers.toml";

pub type Saved = BTreeMap<String, SavedProvider>;
