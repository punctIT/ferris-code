use std::fs::DirBuilder;
use std::os::unix::fs::DirBuilderExt;
use std::path::PathBuf;
use std::{env, io};

use interprocess::local_socket::{GenericFilePath, Name, ToFsName};

use crate::data;

pub const STAYS_AFTER_A_CRASH: bool = true;

const ONLY_THE_USER: u32 = 0o700;

pub fn folder() -> Option<PathBuf> {
    let session = env::var_os("XDG_RUNTIME_DIR").map(PathBuf::from);
    let session = session.filter(|session| session.is_absolute());
    let session = session.map(|session| session.join("ferris-code"));
    session.or_else(|| data::folder().map(|data| data.join("run")))
}

pub fn full(name: &str) -> io::Result<Name<'_>> {
    let folder = folder().ok_or(io::ErrorKind::NotFound)?;
    let mut making = DirBuilder::new();
    making.recursive(true).mode(ONLY_THE_USER).create(&folder)?;
    let file = folder.join(format!("{name}.sock"));
    file.to_fs_name::<GenericFilePath>()
}
