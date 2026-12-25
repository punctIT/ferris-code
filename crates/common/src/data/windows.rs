use std::path::{Path, PathBuf};
use std::{env, io};

fn named(variable: &str) -> Option<PathBuf> {
    env::var_os(variable).map(PathBuf::from)
}

pub fn for_the_user() -> Option<PathBuf> {
    named("APPDATA")
}

pub fn for_this_computer() -> Option<PathBuf> {
    named("LOCALAPPDATA")
}

pub fn keep_private(_: &Path) -> io::Result<()> {
    Ok(())
}
