use std::ffi::CStr;
use std::{io, ptr};

use libc::{AT_FDCWD, AT_RECURSIVE, MOUNT_ATTR_RDONLY, SYS_mount_setattr, mount_attr};
use rustix::fs::{CWD, Mode, OFlags, mkdir, open, rmdir, symlink};
use rustix::io::Errno;
use rustix::mount::{
    MountFlags, MountPropagationFlags, MoveMountFlags, OpenTreeFlags, UnmountFlags, mount,
    mount_change, move_mount, open_tree, unmount,
};
use rustix::process::{chdir, pivot_root};

use crate::linux::seen::Step;

const ROOT: &CStr = c"/";
const OLD_ROOT: &CStr = c"/.outside";
const IN_MEMORY: &CStr = c"tmpfs";
const PROCESSES: &CStr = c"proc";
const TERMINALS: &CStr = c"devpts";
const FOR_ANYBODY: &CStr = c"mode=1777";
const FOR_THE_ROOT: &CStr = c"mode=0755";
const OWN_TERMINALS: &CStr = c"newinstance,ptmxmode=0666,mode=0620";
const ITSELF: &CStr = c"";
const NO_WISH: Option<&CStr> = None;
const USUAL_FOLDER: Mode = Mode::from_raw_mode(0o755);
const USUAL_FILE: Mode = Mode::from_raw_mode(0o644);

pub fn move_in(new: &CStr, old: &CStr, steps: &[Step], inside: &CStr) -> io::Result<()> {
    let alone = MountPropagationFlags::PRIVATE | MountPropagationFlags::REC;
    mount_change(ROOT, alone)?;
    let safe = MountFlags::NOSUID | MountFlags::NODEV;
    mount(IN_MEMORY, new, IN_MEMORY, safe, FOR_THE_ROOT)?;
    mkdir(old, USUAL_FOLDER)?;
    pivot_root(new, old)?;
    chdir(ROOT)?;
    for step in steps {
        take(step, safe)?;
    }
    unmount(OLD_ROOT, UnmountFlags::DETACH)?;
    rmdir(OLD_ROOT)?;
    shut(ROOT, 0)?;
    Ok(chdir(inside)?)
}

fn take(step: &Step, safe: MountFlags) -> io::Result<()> {
    match step {
        Step::Folder(place) => is_there(mkdir(place, USUAL_FOLDER))?,
        Step::File(place) => {
            let making = OFlags::WRONLY | OFlags::CREATE | OFlags::EXCL | OFlags::CLOEXEC;
            is_there(open(place, making, USUAL_FILE).map(drop))?;
        }
        Step::Link { to, at } => is_there(symlink(to, at))?,
        Step::Show { from, at } => show(from, at)?,
        Step::Shut(place) => shut(place, AT_RECURSIVE)?,
        Step::Memory(place) => mount(IN_MEMORY, place, IN_MEMORY, safe, FOR_ANYBODY)?,
        Step::Processes(place) => {
            let nothing_runs = safe | MountFlags::NOEXEC;
            mount(PROCESSES, place, PROCESSES, nothing_runs, NO_WISH)?;
        }
        Step::Terminals(place) => {
            let flags = MountFlags::NOSUID | MountFlags::NOEXEC;
            mount(TERMINALS, place, TERMINALS, flags, OWN_TERMINALS)?;
        }
    }
    Ok(())
}

fn show(from: &CStr, at: &CStr) -> io::Result<()> {
    let never_through_a_link = OpenTreeFlags::OPEN_TREE_CLONE
        | OpenTreeFlags::OPEN_TREE_CLOEXEC
        | OpenTreeFlags::AT_RECURSIVE
        | OpenTreeFlags::AT_SYMLINK_NOFOLLOW;
    let shown = open_tree(CWD, from, never_through_a_link)?;
    let whole = MoveMountFlags::MOVE_MOUNT_F_EMPTY_PATH;
    Ok(move_mount(shown, ITSELF, CWD, at, whole)?)
}

fn is_there(made: rustix::io::Result<()>) -> rustix::io::Result<()> {
    match made {
        Err(Errno::EXIST | Errno::ROFS | Errno::ISDIR) => Ok(()),
        other => other,
    }
}

fn shut(place: &CStr, how: i32) -> io::Result<()> {
    let shut = mount_attr {
        attr_set: MOUNT_ATTR_RDONLY,
        attr_clr: 0,
        propagation: 0,
        userns_fd: 0,
    };
    let done = unsafe {
        libc::syscall(
            SYS_mount_setattr,
            AT_FDCWD,
            place.as_ptr(),
            how,
            ptr::from_ref(&shut),
            size_of::<mount_attr>(),
        )
    };
    if done == 0 {
        Ok(())
    } else {
        Err(io::Error::last_os_error())
    }
}
