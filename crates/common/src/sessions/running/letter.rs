use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Correspondent {
    User,
    Main,
    Agent(String),
    Everyone,
}

impl Correspondent {
    pub fn name(&self) -> &str {
        match self {
            Self::User => "you",
            Self::Main => "main agent",
            Self::Agent(name) => name,
            Self::Everyone => "everyone at work",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Letter {
    pub from: Correspondent,
    pub to: Correspondent,
    pub text: String,
}
