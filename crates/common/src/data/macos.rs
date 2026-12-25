use std::env;
use std::path::PathBuf;

pub use crate::data::unix::keep_private;

pub fn for_the_user() -> Option<PathBuf> {
    env::home_dir().map(|home| home.join("Library/Application Support"))
}

pub fn for_this_computer() -> Option<PathBuf> {
    for_the_user()
}
