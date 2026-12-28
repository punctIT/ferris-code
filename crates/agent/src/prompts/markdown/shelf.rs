use std::fs::{self, File};
use std::io::Read;
use std::path::{Path, PathBuf};

use common::Origin;

use crate::project::workspace::Boundary;

const BIGGEST_FILE: u64 = 256 * 1024;
const MOST_NAMES: usize = 400;

#[derive(Clone, Copy)]
pub enum Shelf<'a> {
    Project(&'a Boundary),
    Personal(&'a Path),
}

impl Shelf<'_> {
    pub fn origin(self) -> Origin {
        match self {
            Self::Project(_) => Origin::Project,
            Self::Personal(_) => Origin::Personal,
        }
    }

    pub fn place(self, path: &str) -> Option<PathBuf> {
        match self {
            Self::Project(boundary) => {
                let place = boundary.locate(path).ok()?;
                place.inside.then_some(place.path)
            }
            Self::Personal(home) => Some(home.join(path)),
        }
    }

    pub fn read(self, path: &str) -> Option<(PathBuf, String)> {
        let file = self.place(path)?;
        let text = read(&file)?;
        Some((file, text))
    }

    pub fn names(self, folder: &str) -> Vec<String> {
        let folder = self.place(folder).and_then(|path| fs::read_dir(path).ok());
        let entries = folder.into_iter().flatten().flatten().take(MOST_NAMES);
        let names = entries.filter_map(|entry| entry.file_name().into_string().ok());
        let mut names: Vec<String> = names.filter(|name| !name.starts_with('.')).collect();
        names.sort();
        names
    }

    pub fn pages(self, folder: &str, depth: usize, most: usize) -> Vec<String> {
        let mut found = Vec::new();
        for name in self.names(folder) {
            let path = format!("{folder}/{name}");
            if name.ends_with(".md") {
                found.push(path);
            } else if depth > 1 {
                found.extend(self.pages(&path, depth - 1, most));
            }
        }
        found.truncate(most);
        found
    }
}

pub fn read(file: &Path) -> Option<String> {
    if !fs::metadata(file).ok()?.is_file() {
        return None;
    }
    let mut bytes = Vec::new();
    let file = File::open(file).ok()?;
    file.take(BIGGEST_FILE + 1).read_to_end(&mut bytes).ok()?;
    let small = bytes.len() as u64 <= BIGGEST_FILE;
    String::from_utf8(bytes).ok().filter(|_| small)
}
