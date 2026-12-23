use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct PageWish {
    pub most_bytes: u32,
    pub picture: bool,
    pub act: Option<PageAct>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PageAct {
    pub site: String,
    pub deed: PageDeed,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum PageDeed {
    Press(u32),
    Type {
        on: u32,
        text: Option<String>,
        enter: bool,
    },
    Scroll(PageScroll),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PageScroll {
    Up,
    Down,
}
