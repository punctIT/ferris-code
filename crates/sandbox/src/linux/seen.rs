use std::collections::BTreeSet;
use std::ffi::CString;
use std::os::unix::ffi::OsStrExt;
use std::path::{Component, Path, PathBuf};
use std::{fs, io};

use crate::linux::folder::Folder;

pub const OUTSIDE: &str = "/.outside";

const OF_THE_SYSTEM: [&str; 13] = [
    "bin", "etc", "gnu", "lib", "lib32", "lib64", "libx32", "nix", "opt", "sbin", "snap", "sys",
    "usr",
];
const OWN_INSIDE: [&str; 2] = ["dev", "proc"];
const VARIABLE: &str = "/var";
const PARTS_OF_VARIABLE: [&str; 5] = [
    "/var/cache",
    "/var/lib",
    "/var/opt",
    "/var/tmp",
    "/var/usrlocal",
];
const DEVICES: [&str; 6] = ["full", "null", "random", "tty", "urandom", "zero"];
const LINKS: [(&str, &str); 5] = [
    ("/proc/self/fd", "/dev/fd"),
    ("/proc/self/fd/0", "/dev/stdin"),
    ("/proc/self/fd/1", "/dev/stdout"),
    ("/proc/self/fd/2", "/dev/stderr"),
    ("pts/ptmx", "/dev/ptmx"),
];
const NAMES_OF_COMPUTERS: &str = "/etc/resolv.conf";

pub fn is_of_the_system(place: &Path) -> bool {
    let of_the_system = |part: &str| OF_THE_SYSTEM.contains(&part) || OWN_INSIDE.contains(&part);
    let first = place.components().nth(1);
    first.is_some_and(|first| first.as_os_str().to_str().is_some_and(of_the_system))
        || PARTS_OF_VARIABLE.iter().any(|part| place.starts_with(part))
}

pub enum Step {
    Folder(CString),
    File(CString),
    Link { to: CString, at: CString },
    Show { from: CString, at: CString },
    Shut(CString),
    Memory(CString),
    Processes(CString),
    Terminals(CString),
}

#[derive(Default)]
pub struct Seen {
    steps: Vec<Step>,
    made: BTreeSet<PathBuf>,
}

pub fn text(path: impl AsRef<Path>) -> io::Result<CString> {
    CString::new(path.as_ref().as_os_str().as_bytes()).map_err(io::Error::other)
}

pub fn by_a_command_in(folder: &Folder) -> io::Result<Vec<Step>> {
    let mut seen = Seen::default();
    for name in OF_THE_SYSTEM {
        seen.part_of_the_system(&Path::new("/").join(name))?;
    }
    if fs::symlink_metadata(VARIABLE).is_ok_and(|known| known.is_symlink()) {
        seen.part_of_the_system(Path::new(VARIABLE))?;
    } else {
        for part in PARTS_OF_VARIABLE {
            seen.part_of_the_system(Path::new(part))?;
        }
    }
    seen.devices()?;
    seen.folder(Path::new("/proc"))?;
    seen.steps.push(Step::Processes(text("/proc")?));
    for place in ["/tmp", "/var/tmp"] {
        seen.show(&folder.temporary, Path::new(place), true)?;
    }
    if let Ok(names) = fs::canonicalize(NAMES_OF_COMPUTERS) {
        seen.show(&names, &names, false)?;
    }
    if let Some(home) = &folder.around.real_home {
        seen.show(&folder.around.home, &fs::canonicalize(home)?, true)?;
    }
    for tool in &folder.around.tools {
        if let Ok(real) = fs::canonicalize(tool) {
            seen.show(&real, tool, false)?;
        }
    }
    seen.show(&folder.root, &folder.root, true)?;
    for kept in &folder.kept {
        seen.show(kept, kept, false)?;
    }
    Ok(seen.steps)
}

impl Seen {
    fn folder(&mut self, place: &Path) -> io::Result<()> {
        let above: Vec<&Path> = place.ancestors().collect();
        for folder in above.into_iter().rev().skip(1) {
            if self.made.insert(folder.to_owned()) {
                self.steps.push(Step::Folder(text(folder)?));
            }
        }
        Ok(())
    }

    fn show(&mut self, from: &Path, at: &Path, can_change: bool) -> io::Result<()> {
        if at.components().any(|part| part == Component::ParentDir) {
            return Ok(());
        }
        if from.is_dir() {
            self.folder(at)?;
        } else {
            self.folder(at.parent().unwrap_or(Path::new("/")))?;
            self.steps.push(Step::File(text(at)?));
        }
        let from = from.strip_prefix("/").unwrap_or(from);
        let from = text(Path::new(OUTSIDE).join(from))?;
        let at = text(at)?;
        self.steps.push(Step::Show {
            from,
            at: at.clone(),
        });
        if !can_change {
            self.steps.push(Step::Shut(at));
        }
        Ok(())
    }

    fn part_of_the_system(&mut self, place: &Path) -> io::Result<()> {
        let Ok(known) = fs::symlink_metadata(place) else {
            return Ok(());
        };
        if known.is_symlink() {
            let (to, at) = (text(fs::read_link(place)?)?, text(place)?);
            self.steps.push(Step::Link { to, at });
            return Ok(());
        }
        self.show(place, place, false)
    }

    fn devices(&mut self) -> io::Result<()> {
        self.folder(Path::new("/dev"))?;
        for name in DEVICES {
            let device = Path::new("/dev").join(name);
            if device.exists() {
                self.show(&device, &device, true)?;
            }
        }
        self.folder(Path::new("/dev/shm"))?;
        self.steps.push(Step::Memory(text("/dev/shm")?));
        self.folder(Path::new("/dev/pts"))?;
        self.steps.push(Step::Terminals(text("/dev/pts")?));
        for (to, at) in LINKS {
            let (to, at) = (text(to)?, text(at)?);
            self.steps.push(Step::Link { to, at });
        }
        Ok(())
    }
}
