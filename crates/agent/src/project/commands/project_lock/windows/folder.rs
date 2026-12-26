use std::fs::File;
use std::io;
use std::os::windows::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};
use std::{env, fs};

use windows_sys::Win32::Storage::FileSystem::{
    FILE_FLAG_BACKUP_SEMANTICS, FILE_SHARE_READ, FILE_SHARE_WRITE,
};

use crate::project::commands::project_lock::fingerprint::fingerprint;
use crate::project::commands::project_lock::windows::rights::{
    keep_from_changing, let_work, lets_work,
};
use crate::project::commands::project_lock::windows::sid::Sid;

static PREPARING: Mutex<()> = Mutex::new(());

pub struct Folder {
    pub owner: Sid,
    pub scratch: PathBuf,
    pub git: Option<File>,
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
    Sid::of_folder(root).is_ok_and(|owner| lets_work(&owner, root).unwrap_or(false))
}

fn held(place: &Path) -> Option<File> {
    let share = FILE_SHARE_READ | FILE_SHARE_WRITE;
    let mut open = File::options();
    open.read(true)
        .share_mode(share)
        .custom_flags(FILE_FLAG_BACKUP_SEMANTICS);
    open.open(place).ok()
}

pub fn prepare(root: &Path) -> io::Result<Folder> {
    if holds_too_much(root) {
        return Err(io::Error::other("it holds more than a project"));
    }
    let _one_at_a_time = PREPARING.lock().unwrap_or_else(PoisonError::into_inner);
    let owner = Sid::of_folder(root)?;
    let [a, b, ..] = fingerprint(&root.to_string_lossy().to_lowercase());
    let scratch = env::temp_dir()
        .join("ferris-code")
        .join(format!("{a:08x}{b:08x}"));
    fs::create_dir_all(&scratch)?;
    let_work(&owner, &scratch)?;
    let git = root.join(".git");
    if git.exists() {
        keep_from_changing(&owner, &git)?;
    }
    let_work(&owner, root)?;
    Ok(Folder {
        owner,
        scratch,
        git: held(&git),
    })
}
