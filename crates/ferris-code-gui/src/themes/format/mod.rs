pub mod background;
pub mod colors;
mod files;
pub mod mascot;
pub(in crate::themes) mod naming;
#[cfg(test)]
pub(in crate::themes) mod tests;
pub mod text;

use std::path::{Path, PathBuf};
use std::sync::Arc;

use serde::Deserialize;

use crate::mascot::OwnMascot;
use crate::themes::format::background::Background;
use crate::themes::format::colors::Colors;
use crate::themes::format::files::Files;
pub(in crate::themes) use crate::themes::format::files::{FONTS, child, has_ending, place_of};
pub use crate::themes::format::files::{PICTURES, is_picture};
use crate::themes::format::naming::title;
use crate::themes::format::text::Text;
use crate::ui::theme::fonts::Fonts;

pub const FILE: &str = "theme.toml";
pub(in crate::themes) const LONGEST_NAME: usize = 40;

#[derive(Debug, Clone, PartialEq)]
pub struct Theme {
    pub id: String,
    pub name: String,
    pub author: String,
    pub folder: Option<PathBuf>,
    pub dark: Option<Colors>,
    pub light: Option<Colors>,
    pub text: Text,
    pub background: Background,
    pub mascot: Option<Arc<OwnMascot>>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Written {
    name: Option<String>,
    #[serde(default)]
    author: String,
    dark: Option<colors::Written>,
    light: Option<colors::Written>,
    #[serde(default)]
    text: text::Written,
    #[serde(default)]
    background: background::Written,
    #[serde(default)]
    mascot: mascot::Written,
}

impl Theme {
    pub fn read(id: &str, text: &str, folder: Option<&Path>) -> Result<Self, String> {
        let written: Written = toml::from_str(text).map_err(|err| explained(text, &err))?;
        let name = written.name.or_else(|| title(id, LONGEST_NAME));
        let name = name.as_deref().unwrap_or(id).trim();
        if name.is_empty() || name.chars().count() > LONGEST_NAME {
            return Err(format!(
                "The theme needs a name of at most {LONGEST_NAME} letters."
            ));
        }
        let files = Files::new(folder);
        let read = |colors: Option<colors::Written>, part| {
            let colors = colors.map(|colors| Colors::read(colors, part));
            colors.transpose()
        };
        Ok(Self {
            id: id.to_owned(),
            name: name.to_owned(),
            author: written.author.trim().chars().take(LONGEST_NAME).collect(),
            folder: folder.map(Path::to_owned),
            dark: read(written.dark, "dark")?,
            light: read(written.light, "light")?,
            text: Text::read(written.text, &files)?,
            background: Background::read(written.background, &files)?,
            mascot: mascot::read(written.mascot, &files)?.map(Arc::new),
        })
    }

    pub(in crate::themes) fn has_files(&self) -> bool {
        let has_picture = [false, true].map(|light| self.background.picture(light).is_some());
        has_picture.contains(&true) || self.mascot.is_some() || self.text.fonts != Fonts::default()
    }

    pub fn only(&self) -> Option<bool> {
        match (&self.dark, &self.light) {
            (Some(_), None) => Some(false),
            (None, Some(_)) => Some(true),
            _ => None,
        }
    }
}

fn explained(text: &str, err: &toml::de::Error) -> String {
    let what = err.message().trim_end_matches('.');
    let line = err.span().map(|span| {
        let before = text.get(..span.start).unwrap_or_default();
        before.matches('\n').count() + 1
    });
    match line {
        Some(line) => format!("{FILE}, line {line}: {what}."),
        None => format!("{FILE}: {what}."),
    }
}
