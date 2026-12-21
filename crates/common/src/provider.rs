use serde::{Deserialize, Serialize};

use crate::ProviderKind;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ProviderStatus {
    NotConfigured,
    Checking,
    Connected { models: u32 },
    Failed(String),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProviderInfo {
    pub kind: ProviderKind,
    pub enabled: bool,
    pub key_hint: Option<String>,
    pub base_url: String,
    pub status: ProviderStatus,
}

impl ProviderInfo {
    pub fn new(kind: ProviderKind) -> Self {
        Self {
            kind,
            enabled: true,
            key_hint: None,
            base_url: kind.default_url().to_owned(),
            status: ProviderStatus::NotConfigured,
        }
    }

    pub fn is_connected(&self) -> bool {
        self.enabled && matches!(self.status, ProviderStatus::Connected { .. })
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
