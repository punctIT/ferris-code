use serde::{Deserialize, Serialize};

use crate::{OwnProvider, PlanInfo, ProviderKind};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ProviderStatus {
    NotConfigured,
    Checking,
    Connected { models: u32 },
    Unreachable(String),
    Failed(String),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProviderInfo {
    pub kind: ProviderKind,
    pub name: String,
    pub label: String,
    pub needs_key: bool,
    pub takes_key: bool,
    pub key_placeholder: String,
    pub key_page: Option<String>,
    pub usage_page: Option<String>,
    pub default_url: String,
    pub enabled: bool,
    pub key_hint: Option<String>,
    pub base_url: String,
    pub own: Option<OwnProvider>,
    pub plan: Option<PlanInfo>,
    pub status: ProviderStatus,
}

impl ProviderInfo {
    pub fn is_connected(&self) -> bool {
        self.enabled && matches!(self.status, ProviderStatus::Connected { .. })
    }

    pub fn has_access(&self) -> bool {
        match &self.plan {
            Some(plan) => plan.state.is_in(),
            None => self.key_hint.is_some() || !self.needs_key,
        }
    }

    pub fn is_ready(&self) -> bool {
        self.enabled && self.has_access()
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProviderUpdate {
    pub kind: ProviderKind,
    pub enabled: bool,
    pub api_key: Option<String>,
    pub base_url: String,
}

pub fn key_hint(key: &str) -> String {
    let key = key.trim();
    let chars: Vec<char> = key.chars().collect();
    if chars.len() <= 10 {
        return "•".repeat(chars.len().max(4));
    }
    let head: String = chars[..chars.len().min(6)].iter().collect();
    let tail: String = chars[chars.len() - 4..].iter().collect();
    format!("{head}…{tail}")
}

#[cfg(test)]
mod tests {
    use super::key_hint;

    #[test]
    fn hides_the_key() {
        assert_eq!(key_hint("sk-ant-api03-abcdefghijklmnop1234"), "sk-ant…1234");
        assert_eq!(key_hint("short"), "•••••");
        assert!(!key_hint("sk-ant-api03-secretsecret-9999").contains("secret"));
    }
}
