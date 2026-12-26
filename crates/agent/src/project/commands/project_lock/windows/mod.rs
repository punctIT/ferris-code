mod folder;
mod process;
mod rights;
mod sid;
mod token;

use std::io;
use std::path::Path;
use std::process::Command;

use crate::project::commands::process::system::Family;

pub use folder::is_ready;
pub use process::Locked;

pub const SIGNS: [&str; 9] = [
    "denied",
    "eacces",
    "eperm",
    "errno 13",
    "os error 5",
    "unauthorizedaccess",
    "win32 error 5",
    "winerror 5",
    "not permitted",
];

pub fn is_possible() -> bool {
    true
}

pub fn start(
    command: Command,
    root: &Path,
    output: &io::PipeWriter,
) -> io::Result<(Locked, Family)> {
    let folder = folder::prepare(root)?;
    let token = token::locked_to(&folder.owner)?;
    process::start(&command, folder, output, &token)
}

fn wide(text: impl AsRef<std::ffi::OsStr>) -> Vec<u16> {
    use std::os::windows::ffi::OsStrExt;

    text.as_ref().encode_wide().chain([0]).collect()
}

fn done(result: i32) -> io::Result<()> {
    if result == 0 {
        Err(io::Error::last_os_error())
    } else {
        Ok(())
    }
}
