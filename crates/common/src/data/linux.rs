use std::env;
use std::path::PathBuf;

pub use crate::data::unix::keep_private;

fn named(variable: &str) -> Option<PathBuf> {
    let folder = env::var_os(variable).map(PathBuf::from)?;
    folder.is_absolute().then_some(folder)
}

fn at_home(folder: &str) -> Option<PathBuf> {
    env::home_dir().map(|home| home.join(folder))
}

pub fn for_the_user() -> Option<PathBuf> {
    named("XDG_CONFIG_HOME").or_else(|| at_home(".config"))
}

pub fn for_this_computer() -> Option<PathBuf> {
    named("XDG_DATA_HOME").or_else(|| at_home(".local/share"))
}
