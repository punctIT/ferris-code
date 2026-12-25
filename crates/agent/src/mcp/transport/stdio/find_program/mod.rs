#[cfg(not(target_os = "windows"))]
mod unix;
#[cfg(target_os = "windows")]
mod windows;

use std::ffi::OsStr;
use std::path::{Path, PathBuf};

#[cfg(not(target_os = "windows"))]
use unix::with_ending;
#[cfg(target_os = "windows")]
use windows::with_ending;

pub fn find(command: &str, folder: Option<&Path>) -> Option<PathBuf> {
    let asked = Path::new(command);
    if asked.components().count() > 1 || asked.is_absolute() {
        let path = folder.map_or_else(|| asked.to_owned(), |folder| folder.join(asked));
        return with_ending(&path);
    }
    let folders = std::env::var_os("PATH")?;
    in_folders(asked, &folders)
}

fn in_folders(asked: &Path, folders: &OsStr) -> Option<PathBuf> {
    let mut folders = std::env::split_paths(folders);
    folders.find_map(|folder| with_ending(&folder.join(asked)))
}
