use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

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
    fn a_missing_folder_is_never_trusted() {
        let test = TestFolder::new("trust-missing");
        let later = test.path().join("later");
        let mut trust = Trust::load(None);
        trust.add(&later);
        fs::create_dir_all(&later).unwrap();
        assert_eq!(trust.trusted.access(&later), Untrusted);
    }
}
