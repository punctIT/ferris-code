use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

pub type At = [i32; 2];
pub type Colors = BTreeMap<&'static str, String>;
pub type Rules = Vec<(String, String)>;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Told {
    pub page: Option<String>,
    pub order: Order,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Spot {
    pub page: String,
    pub name: String,
    pub at: Option<At>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub enum Order {
    Colors(Colors),
    Arrange(Habits),
    Pages(Vec<Spot>),
    Show {
        html: String,
        width: u32,
        part: Option<usize>,
        edition: u64,
    },
    Focus,
    GoTo,
    Hold(Tool),
    Try(String),
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
pub enum Tool {
    #[default]
    Change,
    Try,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Habits {
    pub adjusts: bool,
    pub side: Side,
    pub hidden: bool,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Side {
    #[default]
    Bottom,
    Top,
    Left,
    Right,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Heard {
    pub page: Option<String>,
    pub edition: Option<u64>,
    pub said: Said,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub enum Said {
    Ready,
    Arranged(Habits),
    Focused,
    Moved(At),
    Fitted(Screen),
    Tried,
    Went(String),
    Stopped,
    Escaped,
    Picked(usize),
    Left,
    Asked(usize),
    Undone,
    Redone,
    Rested,
    #[serde(untagged)]
    Changed(Edit),
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Look {
    pub part: usize,
    pub rules: Rules,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub enum Edit {
    Styled(Vec<Look>),
    Written {
        part: usize,
        html: String,
        looks: Vec<Look>,
    },
    Placed {
        part: usize,
        beside: usize,
        after: bool,
        rules: Rules,
    },
    Copied(Look),
    Added(String),
    Removed {
        part: usize,
        looks: Vec<Look>,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub enum Screen {
    Computer,
    Tablet,
    Phone,
}

impl Screen {
    pub fn width(self) -> u32 {
        match self {
            Self::Computer => 1280,
            Self::Tablet => 820,
            Self::Phone => 390,
        }
    }

    pub fn of(width: u32) -> Self {
        match width {
            0..600 => Self::Phone,
            600..1000 => Self::Tablet,
            _ => Self::Computer,
        }
    }
}
