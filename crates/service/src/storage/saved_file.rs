use std::marker::PhantomData;
use std::path::{Path, PathBuf};
use std::{fs, io};

use serde::Serialize;
use serde::de::DeserializeOwned;

use crate::storage::log;

pub struct SavedFile<T> {
    path: Option<PathBuf>,
    content: PhantomData<T>,
}

impl<T: Default + Serialize + DeserializeOwned> SavedFile<T> {
    pub fn new(folder: Option<&Path>, name: &str) -> Self {
        Self {
            path: folder.map(|folder| folder.join(name)),
            content: PhantomData,
        }
    }

    pub fn read(&self) -> T {
        let Some(path) = &self.path else {
            return T::default();
        };
        let Ok(text) = fs::read_to_string(path) else {
            return T::default();
        };
        toml::from_str(&text).unwrap_or_else(|err| {
            log::line(&format!("{} moved aside: {err}", path.display()));
            let _ = fs::rename(path, path.with_extension("broken.toml"));
            T::default()
        })
    }

    pub fn remove(&self) {
        if let Some(path) = &self.path {
            let _ = fs::remove_file(path);
        }
    }

    pub fn write(&self, content: &T) {
        if let Some(path) = &self.path
            && let Err(err) = replace(path, content)
        {
            log::line(&format!("Can't write {}: {err}", path.display()));
        }
    }
}

fn replace(path: &Path, content: &impl Serialize) -> io::Result<()> {
    let text = toml::to_string_pretty(content).map_err(io::Error::other)?;
    if let Some(folder) = path.parent() {
        fs::create_dir_all(folder)?;
    }
    let fresh = path.with_extension("toml.new");
    fs::write(&fresh, text)?;
    fs::rename(fresh, path)
}
