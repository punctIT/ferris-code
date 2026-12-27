mod folder;
#[allow(unsafe_code)]
mod walls;

use std::io;
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::sync::OnceLock;

use crate::project::commands::process::system::{self, Family};
use crate::project::commands::project_lock::linux::folder::Folder;

pub const SIGNS: [&str; 9] = [
    "read-only file system",
    "erofs",
    "errno 30",
    "os error 30",
    "denied",
    "eacces",
    "eperm",
    "errno 13",
    "not permitted",
];

pub const WAY_OUT: &str =
    "Needed to write outside the project or in .git, like installing or git commit";
pub const LIMITS: &str = "[This ran with a limit: it can't write outside the project or in .git. If that is why it failed, the command is fine: run the same one again with outside.]";

const DOES_NOTHING: &str = ":";

pub struct Locked(Child);

impl Locked {
    pub fn wait(&mut self) -> io::Result<i32> {
        self.0.wait().map(system::code)
    }
}

pub fn never_works_in_the_lock(_: &str) -> bool {
    false
}

pub fn is_possible() -> bool {
    static KNOWN: OnceLock<bool> = OnceLock::new();
    *KNOWN.get_or_init(|| is_allowed_here().unwrap_or(false))
}

fn is_allowed_here() -> io::Result<bool> {
    let scratch = folder::scratch_for(Path::new("nothing"))?;
    let mut command = system::shell(DOES_NOTHING);
    command.current_dir(&scratch);
    command.stdin(Stdio::null()).stdout(Stdio::null());
    command.stderr(Stdio::null());
    walls::put_around(&mut command, Folder::with(&scratch, scratch.clone()))?;
    Ok(command.status()?.success())
}

pub fn is_ready(_: &Path) -> bool {
    true
}

pub fn start(
    mut command: Command,
    root: &Path,
    output: &io::PipeWriter,
) -> io::Result<(Locked, Family)> {
    let folder = folder::prepare(root)?;
    command
        .stdin(Stdio::null())
        .stdout(output.try_clone()?)
        .stderr(output.try_clone()?);
    for name in ["TMPDIR", "TEMP", "TMP"] {
        command.env(name, folder.for_temporary_files());
    }
    walls::put_around(&mut command, folder)?;
    let mut child = command.spawn()?;
    let family = Family::of(&child).inspect_err(|_| {
        let _ = child.kill();
    })?;
    Ok((Locked(child), family))
}
