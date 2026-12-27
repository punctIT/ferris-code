use std::convert::Infallible;
use std::io;
use std::path::Path;
use std::process::Command;

use crate::project::commands::process::system::Family;

pub const SIGNS: [&str; 0] = [];

pub const WAY_OUT: &str = "";
pub const LIMITS: &str = "";

pub struct Locked(Infallible);

impl Locked {
    pub fn wait(&mut self) -> io::Result<i32> {
        match self.0 {}
    }
}

pub fn never_works_in_the_lock(_: &str) -> bool {
    false
}

pub fn is_possible() -> bool {
    false
}

pub fn is_ready(_: &Path) -> bool {
    true
}

pub fn start(_: Command, _: &Path, _: &io::PipeWriter) -> io::Result<(Locked, Family)> {
    Err(io::ErrorKind::Unsupported.into())
}
