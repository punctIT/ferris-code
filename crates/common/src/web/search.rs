use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SearchEngine {
    #[default]
    Exa,
    Tavily,
    Brave,
}

impl SearchEngine {
    pub const ALL: [Self; 3] = [Self::Exa, Self::Tavily, Self::Brave];

    pub fn name(self) -> &'static str {
        match self {
            Self::Exa => "Exa",
            Self::Tavily => "Tavily",
            Self::Brave => "Brave Search",
        }
    }

    pub fn needs_key(self) -> bool {
        self != Self::Exa
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SearchInfo {
    pub on: bool,
    pub engine: SearchEngine,
    pub engines: Vec<SearchEngineInfo>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SearchEngineInfo {
    pub engine: SearchEngine,
    pub about: String,
    pub key_hint: Option<String>,
    pub key_page: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SearchUpdate {
    pub on: bool,
    pub engine: SearchEngine,
    pub api_key: Option<String>,
}
