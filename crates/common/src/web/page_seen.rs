use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct PageSeen {
    pub address: String,
    pub title: String,
    pub text: String,
    pub above: u32,
    pub goes_on: bool,
    pub items: Vec<PageItem>,
    pub picture: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PageItem {
    pub number: u32,
    pub name: String,
    pub is_secret: bool,
}
