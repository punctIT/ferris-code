use serde::{Deserialize, Serialize};

use crate::{McpPlace, Origin};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct McpServer {
    pub name: String,
    pub origin: Origin,
    pub place: McpPlace,
    pub secrets: Vec<String>,
    pub status: McpStatus,
    pub signed_in: bool,
    pub tools: Vec<McpTool>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum McpStatus {
    Off,
    NeedsYes,
    Resting,
    Starting,
    Ready,
    NeedsSignIn,
    SigningIn,
    Failed { why: String, words: Vec<String> },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum McpSignIn {
    Start,
    GiveUp,
    Leave,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct McpTool {
    pub name: String,
    pub description: String,
    pub only_reads: bool,
}
