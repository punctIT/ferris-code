use std::fs::File;
use std::io;
use std::os::windows::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};
use std::{env, fs};

use windows_sys::Win32::Storage::FileSystem::{
    FILE_FLAG_BACKUP_SEMANTICS, FILE_SHARE_READ, FILE_SHARE_WRITE,
};

use crate::surroundings::Surroundings;
use crate::surroundings::fingerprint::fingerprint;
use crate::surroundings::kept::{GIT, kept_in};
use crate::windows::access::rights::{keep_from_changing, let_work, lets_work};
use crate::windows::access::sid::Sid;
use crate::windows::long;
use crate::windows::readable::{are_readable, let_reach, let_read_tools};

static PREPARING: Mutex<()> = Mutex::new(());

const OF_PROGRAMS: &str = "AppData\\Roaming";
const OF_THIS_COMPUTER: &str = "AppData\\Local";

pub struct Folder {
    pub owner: Sid,
    pub all_commands: Sid,
    pub git: Option<File>,
    pub online: bool,
    scratch: PathBuf,
    around: Surroundings,
}

impl Folder {
    pub fn variables(&self) -> Vec<(&'static str, PathBuf)> {
        let (home, scratch) = (&self.around.home, &self.scratch);
        let mut all = vec![
            ("TEMP", scratch.clone()),
            ("TMP", scratch.clone()),
            ("HOME", home.clone()),
            ("USERPROFILE", home.clone()),
            ("APPDATA", home.join(OF_PROGRAMS)),
            ("LOCALAPPDATA", home.join(OF_THIS_COMPUTER)),
        ];
        all.extend(self.around.variables.iter().cloned());
        all
    }
}

fn holds_too_much(root: &Path) -> bool {
    let places = ["USERPROFILE", "SystemRoot", "ProgramFiles"].map(env::var_os);
    let mut places = places.into_iter().flatten().map(PathBuf::from);
    root.parent().is_none() || places.any(|place| under(&place, root))
}

fn under(place: &Path, folder: &Path) -> bool {
    let name = |path: &Path| PathBuf::from(path.to_string_lossy().to_lowercase());
    name(place).starts_with(name(folder))
}

pub fn is_ready(root: &Path) -> bool {
    let root = &long(root);
    let works = Sid::of_folder(root).is_ok_and(|owner| lets_work(&owner, root).unwrap_or(false));
    let around = Surroundings::of(root, &scratch_for(root), false);
    let reads = Sid::of_all_commands().is_ok_and(|who| are_readable(&who, &around.tools));
    works && reads
}

fn scratch_for(root: &Path) -> PathBuf {
    let [a, b, ..] = fingerprint(&root.to_string_lossy().to_lowercase());
    let ours = long(&env::temp_dir()).join("ferris-code");
    ours.join(format!("{a:08x}{b:08x}"))
}

fn make_home(home: &Path) -> io::Result<()> {
    for part in [OF_PROGRAMS, OF_THIS_COMPUTER] {
        let folder = home.join(part);
        fs::create_dir_all(&folder)?;
        let mut way = folder
            .ancestors()
            .take_while(|above| above.starts_with(home));
        if way.any(|above| fs::symlink_metadata(above).is_ok_and(|known| known.is_symlink())) {
            return Err(io::Error::other("its own home leads somewhere else"));
        }
    }
    Ok(())
}

fn held(place: &Path) -> Option<File> {
    let share = FILE_SHARE_READ | FILE_SHARE_WRITE;
    let mut open = File::options();
    open.read(true)
        .share_mode(share)
        .custom_flags(FILE_FLAG_BACKUP_SEMANTICS);
    open.open(place).ok()
}

pub fn prepare(root: &Path, online: bool) -> io::Result<Folder> {
    if holds_too_much(root) {
        return Err(io::Error::other("it holds more than a project"));
    }
    let kept = kept_in(root)?;
    let _one_at_a_time = PREPARING.lock().unwrap_or_else(PoisonError::into_inner);
    let owner = Sid::of_folder(root)?;
    let all_commands = Sid::of_all_commands()?;
    let scratch = scratch_for(root);
    fs::create_dir_all(&scratch)?;
    let_work(&owner, &scratch)?;
    let around = Surroundings::of(root, &scratch, online);
    make_home(&around.home)?;
    let_read_tools(&all_commands, &around.tools);
    if let Some(home) = &around.real_home {
        let places = around.tools.iter().map(PathBuf::as_path);
        let_reach(&all_commands, home, places.chain([root, &scratch]));
    }
    for place in kept {
        keep_from_changing(&owner, &place)?;
    }
    let_work(&owner, root)?;
    Ok(Folder {
        owner,
        all_commands,
        git: held(&root.join(GIT)),
        online,
        scratch,
        around,
    })
}
