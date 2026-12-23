use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum GitChange {
    New,
    Edited,
    Deleted,
    Conflict,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GitFile {
    pub path: String,
    pub change: GitChange,
    pub added: u32,
    pub removed: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct GitState {
    pub branch: Option<String>,
    pub branches: Vec<String>,
    pub files: Vec<GitFile>,
    pub more_files: u32,
    pub to_push: u32,
    pub to_pull: u32,
    pub cant_push: Option<String>,
    pub cant_open_pull_request: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum GitWork {
    Commit { message: String, paths: Vec<String> },
    StartBranch(String),
    SwitchTo(String),
    Push,
    OpenPullRequest,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum GitDone {
    Told(String),
    OpenPage(String),
}
