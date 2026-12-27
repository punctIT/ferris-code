mod access;
mod folder;
mod given;
mod process;
mod readable;
mod room;

use std::io;
use std::path::Path;
use std::process::Command;

use crate::project::commands::Reach;
use crate::project::commands::process::system::Family;
use crate::project::commands::project_lock::needs::System;

pub use folder::is_ready;
pub use process::Locked;
pub use room::Room;

pub const SIGNS: [&str; 13] = [
    "denied",
    "eacces",
    "eperm",
    "errno 13",
    "os error 5",
    "unauthorizedaccess",
    "win32 error 5",
    "winerror 5",
    "not permitted",
    "sec_e_no_credentials",
    "0x8009030e",
    "secure channel",
    "userinteractive",
];

pub fn hides(_: &str, _: &Path, _: &str) -> bool {
    false
}

pub const SYSTEM: System = System {
    never_inside: &[
        "docker",
        "docker-compose",
        "podman",
        "npm",
        "npx",
        "pnpm",
        "pnpx",
        "yarn",
        "corepack",
        "bun",
        "bunx",
        "bash",
        "sh",
        "fastapi",
    ],
    online_only_outside: &[
        "cargo",
        "choco",
        "curl",
        "dotnet",
        "gh",
        "invoke-restmethod",
        "invoke-webrequest",
        "irm",
        "iwr",
        "scoop",
        "ssh",
        "scp",
        "wget",
        "winget",
    ],
    servers_may_split: false,
    shares_localhost: true,
    shares_names: room::names::are_shared,
};

pub fn is_possible() -> bool {
    true
}

pub fn start(
    command: Command,
    root: &Path,
    reach: Reach,
    output: &io::PipeWriter,
) -> io::Result<(Locked, Family, Room)> {
    let online = reach != Reach::Project;
    let folder = folder::prepare(root, online)?;
    let room = Room::new(&folder.all_commands, online)?;
    let token = access::token::locked_to(&folder.owner, &folder.all_commands)?;
    let (locked, family) = process::start(&command, folder, &room, output, &token)?;
    Ok((locked, family, room))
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
