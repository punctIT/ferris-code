pub mod adding;
pub mod built_in;
mod shelf;
pub mod starter;
#[cfg(test)]
mod tests;

use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use crate::themes::Theme;
use crate::themes::library::shelf::Shelf;

const FOLDER: &str = "themes";
const LOOKS_AGAIN: f64 = 1.0;

#[derive(Default)]
pub struct Library {
    folder: Option<PathBuf>,
    own: Vec<Shelf>,
    looked_at: f64,
}

pub enum Entry<'a> {
    Theme(&'a Arc<Theme>),
    Broken { id: &'a str, problem: &'a str },
}

impl Entry<'_> {
    pub fn id(&self) -> &str {
        match self {
            Self::Theme(theme) => &theme.id,
            Self::Broken { id, .. } => id,
        }
    }
}

impl Library {
    pub fn open(data: Option<&Path>) -> Self {
        let mut library = Self {
            folder: data.map(|data| data.join(FOLDER)),
            ..Self::default()
        };
        library.look_again();
        library
    }

    pub fn folder(&self) -> Option<&Path> {
        self.folder.as_deref()
    }

    pub fn folder_of(&self, id: &str) -> Option<&Path> {
        let shelf = self.own.iter().find(|shelf| shelf.id == id)?;
        Some(&shelf.folder)
    }

    pub fn entries(&self) -> impl Iterator<Item = Entry<'_>> {
        let own = self.own.iter().map(|shelf| match &shelf.theme {
            Ok(theme) => Entry::Theme(theme),
            Err(problem) => Entry::Broken {
                id: &shelf.id,
                problem,
            },
        });
        built_in::all().iter().map(Entry::Theme).chain(own)
    }

    pub fn find(&self, id: &str) -> Option<Arc<Theme>> {
        self.entries().find_map(|entry| match entry {
            Entry::Theme(theme) if theme.id == id => Some(theme.clone()),
            _ => None,
        })
    }

    pub fn keep_fresh(&mut self, now: f64) {
        if now - self.looked_at >= LOOKS_AGAIN {
            self.looked_at = now;
            self.look_again();
        }
    }

    pub fn look_again(&mut self) {
        let Some(folder) = &self.folder else {
            return;
        };
        let known = std::mem::take(&mut self.own);
        self.own = shelf::look_in(folder, known);
    }

    pub fn prepared_folder(&self) -> io::Result<&Path> {
        let folder = self.folder().ok_or(io::ErrorKind::NotFound)?;
        fs::create_dir_all(folder)?;
        Ok(folder)
    }

    pub fn remove(&mut self, id: &str) -> Result<(), String> {
        let folder = self.folder_of(id).map(Path::to_owned);
        let removed = folder.is_some_and(|folder| fs::remove_dir_all(folder).is_ok());
        self.look_again();
        match removed {
            true => Ok(()),
            false => Err("This theme can't be removed.".into()),
        }
    }
}
