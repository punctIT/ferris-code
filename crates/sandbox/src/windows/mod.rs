mod access;
mod folder;
mod given;
mod process;
mod readable;
mod registry;
mod room;

use std::ffi::OsString;
use std::io;
use std::os::windows::ffi::OsStringExt;
use std::path::{Path, PathBuf};
use std::process::Command;

use windows_sys::Win32::Storage::FileSystem::GetLongPathNameW;
use windows_sys::core::{PCWSTR, PWSTR};

use crate::family::Family;
use crate::needs::System;
use crate::reach::Reach;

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
    let folder = folder::prepare(&long(root), online)?;
    registry::hide_secrets(&folder.all_commands);
    let room = Room::new(&folder.all_commands, online)?;
    let token = access::token::locked_to(&folder.owner, &folder.all_commands)?;
    let (locked, family) = process::start(&command, folder, &room, output, &token)?;
    Ok((locked, family, room))
}

fn wide(text: impl AsRef<std::ffi::OsStr>) -> Vec<u16> {
    use std::os::windows::ffi::OsStrExt;

    text.as_ref().encode_wide().chain([0]).collect()
}

type OtherName = unsafe extern "system" fn(PCWSTR, PWSTR, u32) -> u32;

fn renamed(path: &Path, other_name: OtherName) -> PathBuf {
    const LONGEST: usize = 1 << 15;
    let known = wide(path);
    let mut name = vec![0; LONGEST];
    let size = unsafe { other_name(known.as_ptr(), name.as_mut_ptr(), LONGEST as u32) } as usize;
    match name.get(..size) {
        Some(name) if size > 0 => OsString::from_wide(name).into(),
        _ => path.to_owned(),
    }
}

fn long(path: &Path) -> PathBuf {
    renamed(path, GetLongPathNameW)
}

fn done(result: i32) -> io::Result<()> {
    if result == 0 {
        Err(io::Error::last_os_error())
    } else {
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::run;
    use common::fake::TestFolder;
    use windows_sys::Win32::Storage::FileSystem::GetShortPathNameW;

    #[test]
    fn a_folder_called_by_its_short_name_is_the_same_folder() {
        let test = TestFolder::new("called-by-its-short-name");
        test.write("a long project/a.txt", "here");
        let project = long(&test.path().join("a long project"));
        let short = renamed(&project, GetShortPathNameW);
        assert_eq!(long(&short), project);
        assert_eq!(run("Get-Content a.txt", &short), (0, "here".to_owned()));
        let gone = project.join("gone");
        assert_eq!(long(&gone), gone);
    }
}
