use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::themes::library::built_in::USUAL;
use crate::ui::theme::fonts::FontFile;
use crate::ui::theme::fonts::installed::Family;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum BackgroundChoice {
    #[default]
    Theme,
    Beach,
    Lights,
    Picture,
    Plain,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum MascotChoice {
    #[default]
    Theme,
    Ferris,
    Own,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FontChoice {
    pub name: String,
    pub text: FontFile,
    pub strong: Option<FontFile>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct LookChoice {
    pub theme: String,
    pub accent: Option<String>,
    pub text_size: Option<u32>,
    pub code_size: Option<u32>,
    pub background: BackgroundChoice,
    pub picture: Option<PathBuf>,
    pub mascot: MascotChoice,
    pub own_mascot: Option<PathBuf>,
    pub text_font: Option<FontChoice>,
    pub code_font: Option<FontChoice>,
}

impl FontChoice {
    pub fn of(family: &Family) -> Self {
        Self {
            name: family.name.clone(),
            text: family.text.clone(),
            strong: family.strong.clone(),
        }
    }
}

impl Default for LookChoice {
    fn default() -> Self {
        Self {
            theme: USUAL.into(),
            accent: None,
            text_size: None,
            code_size: None,
            background: BackgroundChoice::default(),
            picture: None,
            mascot: MascotChoice::default(),
            own_mascot: None,
            text_font: None,
            code_font: None,
        }
    }
}

impl LookChoice {
    pub fn wear(&mut self, theme: String) {
        self.theme = theme;
        self.accent = None;
        self.background = BackgroundChoice::default();
        self.mascot = MascotChoice::default();
    }
}
