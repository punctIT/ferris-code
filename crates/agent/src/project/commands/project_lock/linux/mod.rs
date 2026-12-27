mod folder;
mod hidden;
mod seen;
#[allow(unsafe_code)]
mod walls;

use std::io;
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::sync::OnceLock;

use crate::project::commands::Reach;
use crate::project::commands::process::system::{self, Family};
use crate::project::commands::project_lock::Wish;
use crate::project::commands::project_lock::linux::folder::Folder;
use crate::project::commands::project_lock::linux::walls::Walls;
use crate::project::commands::project_lock::needs::System;
use crate::project::commands::project_lock::surroundings::harmless_variables;

pub use hidden::hides;

pub const SIGNS: [&str; 15] = [
    "read-only file system",
    "erofs",
    "errno 30",
    "os error 30",
    "denied",
    "eacces",
    "eperm",
    "errno 13",
    "not permitted",
    "cannot open display",
    "can't open display",
    "unable to open display",
    "could not connect to display",
    "nor display is set",
    "missing x server",
];

pub const SYSTEM: System = System {
    never_inside: &["docker", "docker-compose", "podman"],
    online_only_outside: &["gh", "ssh", "scp"],
    servers_may_split: true,
    shares_localhost: false,
    shares_names: || true,
};

const DOES_NOTHING: &str = ":";
const LEAD_TO_THE_SESSION: [&str; 8] = [
    "DBUS_SESSION_BUS_ADDRESS",
    "DISPLAY",
    "DOCKER_HOST",
    "FERRIS_CODE_PIPE",
    "WAYLAND_DISPLAY",
    "WSL_INTEROP",
    "XAUTHORITY",
    "XDG_RUNTIME_DIR",
];

pub struct Locked(Child);

impl Locked {
    pub fn wait(&mut self) -> io::Result<i32> {
        self.0.wait().map(system::code)
    }
}

pub struct Room;

impl Room {
    pub fn let_online(&self, _: &Family) -> bool {
        false
    }

    pub fn wish(&self, _: &Family) -> Option<Wish> {
        None
    }
}

pub fn is_possible() -> bool {
    static KNOWN: OnceLock<bool> = OnceLock::new();
    *KNOWN.get_or_init(|| is_allowed_here().unwrap_or(false))
}

fn is_allowed_here() -> io::Result<bool> {
    let nothing = folder::scratch_for(Path::new("nothing"))?;
    let mut command = system::shell(DOES_NOTHING);
    command.current_dir(&nothing.root);
    command.stdin(Stdio::null()).stdout(Stdio::null());
    command.stderr(Stdio::null());
    let folder = Folder::with(&nothing.root, nothing.scratch, false);
    put_inside(&mut command, &folder, Reach::Project)?;
    Ok(command.status()?.success())
}

pub fn is_ready(_: &Path) -> bool {
    true
}

fn put_inside(command: &mut Command, folder: &Folder, reach: Reach) -> io::Result<()> {
    let given = command.get_envs().filter_map(|(name, value)| {
        let value = value?.to_owned();
        Some((name.to_owned(), value))
    });
    let given: Vec<_> = given.collect();
    let kept = harmless_variables().filter(|(name, _)| {
        let mut others = LEAD_TO_THE_SESSION.iter();
        !others.any(|other| name == other)
    });
    command.env_clear().envs(kept).envs(given);
    command.envs(folder.variables());
    Walls::around(folder, reach == Reach::Online)?.put_around(command);
    Ok(())
}

pub fn start(
    mut command: Command,
    root: &Path,
    reach: Reach,
    output: &io::PipeWriter,
) -> io::Result<(Locked, Family, Room)> {
    let folder = folder::prepare(root, reach == Reach::Online)?;
    command
        .stdin(Stdio::null())
        .stdout(output.try_clone()?)
        .stderr(output.try_clone()?);
    put_inside(&mut command, &folder, reach)?;
    let mut child = command.spawn()?;
    let family = Family::of(&child).inspect_err(|_| {
        let _ = child.kill();
    })?;
    Ok((Locked(child), family, Room))
}
