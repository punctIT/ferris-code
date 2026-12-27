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
    pub fn of(scratch: &Path, online: bool) -> Self {
        let home = scratch.join(HOME);
        let real_home = env::home_dir().filter(|home| home.is_dir());
        let found = real_home.as_deref().map(|real| {
            let path = env::var_os("PATH").unwrap_or_default();
            tools::found_in(real, &home, &path, online)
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

pub fn harmless_variables() -> impl Iterator<Item = (OsString, OsString)> {
    env::vars_os().filter(|(name, _)| !secrets::is_named_like_one(&name.to_string_lossy()))
}
