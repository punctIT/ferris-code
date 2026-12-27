use std::convert::Infallible;
use std::io;
use std::path::Path;
use std::process::Command;

use crate::project::commands::Reach;
use crate::project::commands::process::system::Family;
use crate::project::commands::project_lock::Wish;
use crate::project::commands::project_lock::needs::System;

pub const SIGNS: [&str; 0] = [];

pub const SYSTEM: System = System {
    never_inside: &[],
    online_only_outside: &[],
    servers_may_split: true,
    shares_localhost: true,
    shares_names: || true,
};

pub fn hides(_: &str, _: &Path, _: &str) -> bool {
    false
}

pub struct Locked(Infallible);

impl Locked {
    pub fn wait(&mut self) -> io::Result<i32> {
        match self.0 {}
    }
}

pub struct Room(Infallible);

impl Room {
    pub fn let_online(&self, _: &Family) -> bool {
        match self.0 {}
    }

    pub fn wish(&self, _: &Family) -> Option<Wish> {
        match self.0 {}
    }
}

pub fn is_possible() -> bool {
    false
}

pub fn is_ready(_: &Path) -> bool {
    true
}

pub fn start(
    _: Command,
    _: &Path,
    _: Reach,
    _: &io::PipeWriter,
) -> io::Result<(Locked, Family, Room)> {
    Err(io::ErrorKind::Unsupported.into())
}
