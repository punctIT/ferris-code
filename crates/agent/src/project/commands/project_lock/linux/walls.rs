use std::ffi::{CStr, CString};
use std::os::unix::ffi::OsStrExt;
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::{env, fs, io, ptr};

use common::connection::pipe;
use libc::{AT_FDCWD, AT_RECURSIVE, MOUNT_ATTR_RDONLY, SYS_mount_setattr, mount_attr};
use rustix::fs::{Mode, OFlags, open};
use rustix::io::write;
use rustix::mount::{MountFlags, MountPropagationFlags, mount, mount_bind_recursive, mount_change};
use rustix::process::{chdir, getgid, getuid};
use rustix::thread::{UnshareFlags, set_no_new_privs, unshare_unsafe};

use crate::project::commands::project_lock::linux::folder::Folder;

const EVERYWHERE: &CStr = c"/";
const NOTHING: &CStr = c"/dev/null";
const SHARED_MEMORY: &CStr = c"/dev/shm";
const IN_MEMORY: &CStr = c"tmpfs";
const TEMPORARY: &CStr = c"/tmp";
const NO_WISH: Option<&CStr> = None;
const SCREENS: &str = ".X11-unix";

struct Walls {
    identity: [(&'static CStr, String); 3],
    screens: Option<[CString; 2]>,
    scratch: Option<CString>,
    open: Vec<CString>,
    git: Option<CString>,
    emptied: Vec<CString>,
    silenced: Option<CString>,
    has_shared_memory: bool,
    inside: CString,
}

fn written(path: &Path) -> io::Result<CString> {
    CString::new(path.as_os_str().as_bytes()).map_err(io::Error::other)
}

fn can_reach_the_session() -> (Vec<PathBuf>, Option<PathBuf>) {
    let session = env::var_os("XDG_RUNTIME_DIR").map(PathBuf::from);
    let of_the_session = |name| session.as_ref().map(|session| session.join(name));
    let folders = [
        pipe::folder(),
        of_the_session("systemd"),
        of_the_session("keyring"),
    ];
    let folders = folders.into_iter().flatten().filter(|f| f.is_dir());
    let bus = of_the_session("bus").filter(|bus| bus.exists());
    (folders.collect(), bus)
}

fn screens_in(folder: &Folder) -> io::Result<Option<[CString; 2]>> {
    let (screens, seen) = (
        Path::new("/tmp").join(SCREENS),
        folder.scratch.join(SCREENS),
    );
    if !folder.has_its_own_tmp() || !screens.is_dir() {
        return Ok(None);
    }
    fs::create_dir_all(&seen)?;
    Ok(Some([written(&screens)?, written(&seen)?]))
}

impl Walls {
    fn around(folder: &Folder, inside: &Path) -> io::Result<Self> {
        let (user, group) = (getuid().as_raw(), getgid().as_raw());
        let mut open = vec![written(&folder.root)?];
        open.push(written(folder.for_temporary_files())?);
        let (emptied, silenced) = can_reach_the_session();
        let emptied = emptied.iter().map(|place| written(place));
        Ok(Self {
            identity: [
                (c"/proc/self/setgroups", "deny".into()),
                (c"/proc/self/uid_map", format!("{user} {user} 1")),
                (c"/proc/self/gid_map", format!("{group} {group} 1")),
            ],
            screens: screens_in(folder)?,
            scratch: folder
                .has_its_own_tmp()
                .then_some(written(&folder.scratch)?),
            open,
            git: folder.git.as_deref().map(written).transpose()?,
            emptied: emptied.collect::<io::Result<_>>()?,
            silenced: silenced.as_deref().map(written).transpose()?,
            has_shared_memory: Path::new("/dev/shm").is_dir(),
            inside: written(inside)?,
        })
    }

    fn raise(&self) -> io::Result<()> {
        unsafe { unshare_unsafe(UnshareFlags::NEWUSER | UnshareFlags::NEWNS)? };
        for (file, text) in &self.identity {
            let file = open(*file, OFlags::WRONLY | OFlags::CLOEXEC, Mode::empty())?;
            write(file, text.as_bytes())?;
        }
        let alone = MountPropagationFlags::PRIVATE | MountPropagationFlags::REC;
        mount_change(EVERYWHERE, alone)?;
        self.shape()?;
        chdir(&self.inside)?;
        set_no_new_privs(true)?;
        Ok(())
    }

    fn shape(&self) -> io::Result<()> {
        if let Some([screens, seen]) = &self.screens {
            mount_bind_recursive(screens, seen)?;
        }
        if let Some(scratch) = &self.scratch {
            mount_bind_recursive(scratch, TEMPORARY)?;
        }
        for place in self.open.iter().chain(&self.git) {
            mount_bind_recursive(place, place)?;
        }
        let shut = mount_attr {
            attr_set: MOUNT_ATTR_RDONLY,
            attr_clr: 0,
            propagation: 0,
            userns_fd: 0,
        };
        change(EVERYWHERE, AT_RECURSIVE, shut)?;
        let opened = mount_attr {
            attr_set: 0,
            attr_clr: MOUNT_ATTR_RDONLY,
            ..shut
        };
        for place in &self.open {
            change(place, 0, opened)?;
        }
        let safe = MountFlags::NOSUID | MountFlags::NODEV;
        for place in &self.emptied {
            mount(
                IN_MEMORY,
                place,
                IN_MEMORY,
                safe | MountFlags::RDONLY,
                NO_WISH,
            )?;
        }
        if let Some(silenced) = &self.silenced {
            mount_bind_recursive(NOTHING, silenced)?;
        }
        if self.has_shared_memory {
            mount(IN_MEMORY, SHARED_MEMORY, IN_MEMORY, safe, c"mode=1777")?;
        }
        Ok(())
    }
}

fn change(place: &CStr, how: i32, attributes: mount_attr) -> io::Result<()> {
    let done = unsafe {
        libc::syscall(
            SYS_mount_setattr,
            AT_FDCWD,
            place.as_ptr(),
            how,
            ptr::from_ref(&attributes),
            size_of::<mount_attr>(),
        )
    };
    if done == 0 {
        Ok(())
    } else {
        Err(io::Error::last_os_error())
    }
}

pub fn put_around(command: &mut Command, folder: Folder) -> io::Result<()> {
    if getuid().is_root() {
        return Err(io::Error::other("the administrator can't be kept inside"));
    }
    let inside = command.get_current_dir().unwrap_or(&folder.root);
    let walls = Walls::around(&folder, inside)?;
    unsafe { command.pre_exec(move || walls.raise()) };
    Ok(())
}
