use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum DetailsList {
    Agents,
    Servers,
    Processes,
    Changes,
}

pub struct PanelSize {
    pub min: f32,
    pub usual: f32,
    pub max: f32,
}

pub const SIDEBAR: PanelSize = PanelSize {
    min: 232.0,
    usual: 296.0,
    max: 440.0,
};

pub const DETAILS: PanelSize = PanelSize {
    min: 240.0,
    usual: 300.0,
    max: 480.0,
};

pub const PREVIEW: PanelSize = PanelSize {
    min: 340.0,
    usual: 520.0,
    max: 960.0,
};

pub struct SidePanel {
    pub open: bool,
    pub width: f32,
}

impl SidePanel {
    pub(in crate::state) fn opened(size: &PanelSize) -> Self {
        Self {
            open: true,
            width: size.usual,
        }
    }
}
