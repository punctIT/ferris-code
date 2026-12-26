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

pub const WAY_OUT: &str = "Needed to write outside the project or in .git, like installing or git commit, and for Node tools like npm";
pub const LIMITS: &str = "[Here a command can't write outside the project or in .git, and Node can't start other programs. If that is the reason, run it again with outside.]";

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
