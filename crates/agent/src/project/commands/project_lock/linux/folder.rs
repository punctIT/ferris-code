use std::fs::{self, DirBuilder};
use std::os::unix::fs::{DirBuilderExt, MetadataExt, PermissionsExt};
use std::path::{Path, PathBuf};
use std::{env, io};

use rustix::process::getuid;

use crate::project::commands::project_lock::fingerprint::fingerprint;

const TEMPORARY: &str = "/tmp";
const ONLY_THE_USER: u32 = 0o700;
const OF_THE_SYSTEM: [&str; 8] = [
    "/bin", "/boot", "/etc", "/home", "/lib", "/tmp", "/usr", "/var",
];

pub struct Folder {
    pub root: PathBuf,
    pub scratch: PathBuf,
    pub git: Option<PathBuf>,
}

impl Folder {
    pub fn with(root: &Path, scratch: PathBuf) -> Self {
        let git = root.join(".git");
        Self {
            root: root.to_owned(),
            scratch,
            git: git.exists().then_some(git),
        }
    }

    pub fn has_its_own_tmp(&self) -> bool {
        !self.root.starts_with(TEMPORARY)
    }

    pub fn for_temporary_files(&self) -> &Path {
        if self.has_its_own_tmp() {
            Path::new(TEMPORARY)
        } else {
            &self.scratch
        }
    }
}

fn holds_too_much(root: &Path) -> bool {
    let places = OF_THE_SYSTEM.into_iter().map(PathBuf::from);
    let mut places = places.chain(env::home_dir());
    places.any(|place| place.starts_with(root))
}

pub fn scratch_for(root: &Path) -> io::Result<PathBuf> {
    let user = getuid().as_raw();
    let ours = env::temp_dir().join(format!("ferris-code-{user}"));
    let mut making = DirBuilder::new();
    making.recursive(true).mode(ONLY_THE_USER).create(&ours)?;
    let known = fs::symlink_metadata(&ours)?;
    let is_private = known.permissions().mode() & 0o077 == 0;
    if !known.is_dir() || known.uid() != user || !is_private {
        return Err(io::Error::other("somebody else has the temporary folder"));
    }
    let [a, b, ..] = fingerprint(&root.to_string_lossy());
    let scratch = ours.join(format!("{a:08x}{b:08x}"));
    making.create(&scratch)?;
    Ok(scratch)
}

pub fn prepare(root: &Path) -> io::Result<Folder> {
    let root = fs::canonicalize(root)?;
    if holds_too_much(&root) {
        return Err(io::Error::other("it holds more than a project"));
    }
    let scratch = scratch_for(&root)?;
    Ok(Folder::with(&root, scratch))
}
