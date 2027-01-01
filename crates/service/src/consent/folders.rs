use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

use agent::project::workspace::{self, plain};
use common::FolderAccess;
use serde::{Deserialize, Serialize};

use crate::storage::SavedFile;

const FILE: &str = "trusted.toml";

#[derive(Clone, Default, Serialize, Deserialize)]
pub struct TrustedFolders {
    folders: BTreeSet<PathBuf>,
}

impl TrustedFolders {
    pub fn access(&self, folder: &Path) -> FolderAccess {
        match real(folder) {
            Some(folder) if self.cover(&folder) => FolderAccess::Trusted,
            Some(_) => FolderAccess::Untrusted,
            None => FolderAccess::Missing,
        }
    }

    pub fn iter(&self) -> impl Iterator<Item = &Path> {
        self.folders.iter().map(PathBuf::as_path)
    }

    pub fn lists(&self, folder: &Path) -> bool {
        let folder = real_or_gone(folder);
        self.iter().any(|known| is_the_same(known, &folder))
    }

    fn cover(&self, folder: &Path) -> bool {
        folder.ancestors().any(|above| self.folders.contains(above))
    }
}

pub struct Trust {
    file: SavedFile<TrustedFolders>,
    pub trusted: TrustedFolders,
}

impl Trust {
    pub fn load(folder: Option<&Path>) -> Self {
        let file = SavedFile::new(folder, FILE);
        let trusted = file.read();
        Self { file, trusted }
    }

    pub fn add(&mut self, folder: &Path) {
        if let Some(folder) = real(folder)
            && !self.trusted.cover(&folder)
        {
            self.trusted.folders.insert(folder);
            self.file.write(&self.trusted);
        }
    }

    pub fn remove(&mut self, folder: &Path) {
        if self.trusted.lists(folder) {
            let folder = real_or_gone(folder);
            let folders = &mut self.trusted.folders;
            folders.retain(|known| !is_the_same(known, &folder));
            self.file.write(&self.trusted);
        }
    }
}

fn is_the_same(known: &Path, folder: &Path) -> bool {
    known == folder || plain(known) == folder
}

fn real_or_gone(folder: &Path) -> PathBuf {
    let known = real(folder).or_else(|| workspace::real(folder));
    known.unwrap_or_else(|| folder.to_owned())
}

fn real(folder: &Path) -> Option<PathBuf> {
    let folder = folder.is_absolute().then(|| fs::canonicalize(folder))?;
    folder.ok().filter(|folder| folder.is_dir())
}

#[cfg(test)]
mod tests {
    use super::*;
    use FolderAccess::{Missing, Trusted, Untrusted};
    use agent::fake::TestFolder;

    #[test]
    fn trust_covers_what_is_inside_and_nothing_else() {
        let test = TestFolder::new("trust");
        let inside = |name: &str| test.path().join(name);
        fs::create_dir_all(inside("work/app/src")).unwrap();
        fs::create_dir_all(inside("work/app-two")).unwrap();
        fs::write(inside("work/notes.txt"), "").unwrap();
        let data = inside("data");
        let mut trust = Trust::load(Some(&data));
        assert_eq!(trust.trusted.access(&inside("work/app")), Untrusted);

        trust.add(&inside("work/app/src/.."));
        let trust = Trust::load(Some(&data));
        let access = |name: &str| trust.trusted.access(&inside(name));
        assert_eq!(access("work/app"), Trusted);
        assert_eq!(access("work/app/src"), Trusted);
        assert_eq!(access("work/app/../app-two"), Untrusted);
        assert_eq!(access("work/app-two"), Untrusted);
        assert_eq!(access("work"), Untrusted);
        assert_eq!(access("work/gone"), Missing);
        assert_eq!(access("work/notes.txt"), Missing);
        assert_eq!(trust.trusted.access(Path::new("work/app")), Missing);
    }

    #[test]
    fn trust_can_be_taken_back_even_when_the_folder_is_gone() {
        let test = TestFolder::new("trust-back");
        let inside = |name: &str| test.path().join(name);
        let data = inside("data");
        let mut trust = Trust::load(Some(&data));
        for name in ["here", "gone"] {
            fs::create_dir_all(inside(name)).unwrap();
            trust.add(&inside(name));
        }
        fs::remove_dir(inside("gone")).unwrap();
        let shown: Vec<PathBuf> = trust.trusted.iter().map(plain).collect();
        assert_eq!(shown.len(), 2);
        assert!(trust.trusted.lists(&inside("here/../here")));
        for folder in shown {
            trust.remove(&folder);
        }
        let trust = Trust::load(Some(&data));
        assert_eq!(trust.trusted.iter().count(), 0);
        assert_eq!(trust.trusted.access(&inside("here")), Untrusted);
    }

    #[test]
    fn a_missing_folder_is_never_trusted() {
        let test = TestFolder::new("trust-missing");
        let later = test.path().join("later");
        let mut trust = Trust::load(None);
        trust.add(&later);
        fs::create_dir_all(&later).unwrap();
        assert_eq!(trust.trusted.access(&later), Untrusted);
    }
}
