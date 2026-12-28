pub mod fingerprint;
pub mod kept;
mod secrets;
mod tools;

use std::env;
use std::ffi::OsString;
use std::path::{Path, PathBuf};

const HOME: &str = "home";

pub struct Surroundings {
    pub home: PathBuf,
    pub real_home: Option<PathBuf>,
    pub tools: Vec<PathBuf>,
    pub variables: Vec<(&'static str, PathBuf)>,
}

impl Surroundings {
    pub fn of(root: &Path, scratch: &Path, online: bool) -> Self {
        let home = scratch.join(HOME);
        let real_home = env::home_dir().filter(|home| home.is_dir());
        let found = real_home.as_deref().map(|real| {
            let path = env::var_os("PATH").unwrap_or_default();
            tools::found_in(real, root, &home, &path, online)
        });
        let (tools, variables) = found.unwrap_or_default();
        Self {
            home,
            real_home,
            tools,
            variables,
        }
    }
}

pub fn harmless_variables(online: bool) -> impl Iterator<Item = (OsString, OsString)> {
    env::vars_os().filter(move |(name, value)| {
        let (name, value) = (name.to_string_lossy(), value.to_string_lossy());
        !secrets::is_one(&name, &value, online)
    })
}
