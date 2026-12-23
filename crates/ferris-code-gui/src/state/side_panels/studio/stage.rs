use serde::{Deserialize, Serialize};

pub type At = [i32; 2];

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
    Pages(Vec<Spot>),
    Show {
        html: String,
        width: u32,
        part: Option<usize>,
    },
    Focus,
    GoTo,
    Hold(Tool),
    Try(String),
    Zoom(Zoom),
    Choose(Option<usize>),
    Restyle {
        part: usize,
        style: String,
    },
    Reword(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum Zoom {
    In,
    Out,
    All,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
pub enum Tool {
    #[default]
    Look,
    Change,
    Try,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Heard {
    pub page: Option<String>,
    pub said: Said,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub enum Said {
    Ready,
    Zoomed(f32),
    Focused,
    Moved(At),
    Went(String),
    Stopped,
    Escaped,
    Left,
    Picked(Picked),
}

#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
pub struct Picked {
    pub part: usize,
    pub text: Option<String>,
    pub color: [u8; 4],
    pub back: [u8; 4],
    pub size: f32,
    pub weight: f32,
    pub align: String,
    pub padding: f32,
    pub corners: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Screen {
    Computer,
    Tablet,
    Phone,
}

impl Screen {
    pub const ALL: [Self; 3] = [Self::Computer, Self::Tablet, Self::Phone];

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

    pub fn name(self) -> &'static str {
        match self {
            Self::Computer => "As on a computer",
            Self::Tablet => "As on a tablet",
            Self::Phone => "As on a phone",
        }
    }
}
