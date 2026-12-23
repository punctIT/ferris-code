use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};

use crate::project::files::Fingerprint;

#[derive(Debug, Default)]
pub struct Seen(Mutex<HashMap<PathBuf, Fingerprint>>);

impl Seen {
    pub fn saw(&self, path: &Path, what: Fingerprint) {
        let mut seen = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        seen.insert(path.to_owned(), what);
    }

    pub fn check(&self, path: &Path, now: Fingerprint) -> Result<(), String> {
        let seen = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        match seen.get(path) {
            Some(before) if *before == now => Ok(()),
            Some(_) => Err("This file has changed since you read it. Read it again.".into()),
            None => Err("Read this file before you change it.".into()),
        }
    }
}
