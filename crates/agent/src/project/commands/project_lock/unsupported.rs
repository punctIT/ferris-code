use std::io;
use std::path::Path;
use std::process::{Child, Command};

use crate::project::commands::process::process_group::Family;

pub type Locked = Child;

pub fn is_ready(_: &Path) -> bool {
    true
}

pub fn start(_: &Command, _: &Path, _: &io::PipeWriter) -> io::Result<(Locked, Family)> {
    Err(io::ErrorKind::Unsupported.into())
}
