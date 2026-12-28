mod calls;
mod localhost;
mod mounts;
mod processes;

use std::ffi::{CStr, CString};
use std::io;
use std::os::unix::process::CommandExt;
use std::process::Command;

use libc::sock_filter;
use rustix::fs::{Mode, OFlags, open};
use rustix::io::write;
use rustix::process::{getgid, getuid};
use rustix::thread::{
    CapabilitySet, CapabilitySets, UnshareFlags, set_capabilities, set_no_new_privs, unshare_unsafe,
};

use crate::linux::folder::Folder;
use crate::linux::seen::{self, OUTSIDE, Step, text};

pub struct Walls {
    identity: [(&'static CStr, String); 3],
    apart: UnshareFlags,
    new_root: CString,
    old_root: CString,
    steps: Vec<Step>,
    inside: CString,
    online: bool,
    calls: Box<[sock_filter]>,
}

impl Walls {
    pub fn around(folder: &Folder, online: bool) -> io::Result<Self> {
        if getuid().is_root() {
            return Err(io::Error::other("the administrator can't be kept inside"));
        }
        let (user, group) = (getuid().as_raw(), getgid().as_raw());
        let mut apart = UnshareFlags::NEWUSER
            | UnshareFlags::NEWNS
            | UnshareFlags::NEWPID
            | UnshareFlags::NEWIPC
            | UnshareFlags::NEWUTS;
        apart.set(UnshareFlags::NEWNET, !online);
        let old_root = OUTSIDE.trim_start_matches('/');
        Ok(Self {
            identity: [
                (c"/proc/self/setgroups", "deny".into()),
                (c"/proc/self/uid_map", format!("{user} {user} 1")),
                (c"/proc/self/gid_map", format!("{group} {group} 1")),
            ],
            apart,
            old_root: text(folder.new_root.join(old_root))?,
            new_root: text(&folder.new_root)?,
            steps: seen::by_a_command_in(folder)?,
            inside: text(&folder.root)?,
            online,
            calls: calls::allowed(online),
        })
    }

    pub fn put_around(self, command: &mut Command) {
        unsafe { command.pre_exec(move || self.raise()) };
    }

    fn raise(&self) -> io::Result<()> {
        unsafe { unshare_unsafe(self.apart)? };
        for (file, text) in &self.identity {
            let file = open(*file, OFlags::WRONLY | OFlags::CLOEXEC, Mode::empty())?;
            write(file, text.as_bytes())?;
        }
        processes::limit_how_many()?;
        processes::go_on_in_a_child()?;
        mounts::move_in(&self.new_root, &self.old_root, &self.steps, &self.inside)?;
        if !self.online {
            localhost::wake()?;
        }
        set_no_new_privs(true)?;
        let none = CapabilitySet::empty();
        let nothing = CapabilitySets {
            effective: none,
            permitted: none,
            inheritable: none,
        };
        set_capabilities(None, nothing)?;
        processes::hide_what_it_knows()?;
        processes::pass_on_nothing_open()?;
        calls::allow_only(&self.calls)?;
        processes::go_on_in_a_child()
    }
}
