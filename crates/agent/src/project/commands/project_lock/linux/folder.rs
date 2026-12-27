use std::fs::{self, DirBuilder};
use std::os::unix::fs::{DirBuilderExt, MetadataExt, PermissionsExt};
use std::path::{Path, PathBuf};
use std::{env, io};

use rustix::process::getuid;

use crate::permission::FERRIS_FOLDER;
use crate::project::commands::project_lock::fingerprint::fingerprint;
use crate::project::commands::project_lock::surroundings::Surroundings;

const ONLY_THE_USER: u32 = 0o700;
const TEMPORARY: &str = "/tmp";
const OF_THE_SYSTEM: [&str; 8] = [
    "/bin", "/boot", "/etc", "/home", "/lib", "/tmp", "/usr", "/var",
];

pub struct Scratch {
    pub root: PathBuf,
    pub scratch: PathBuf,
}

pub struct Folder {
    pub root: PathBuf,
    pub kept: Vec<PathBuf>,
    pub around: Surroundings,
    pub temporary: PathBuf,
    pub new_root: PathBuf,
}

impl Folder {
    pub fn with(root: &Path, scratch: PathBuf, online: bool) -> Self {
        let kept = [".git", FERRIS_FOLDER].map(|name| root.join(name));
        Self {
            root: root.to_owned(),
            kept: kept.into_iter().filter(|place| place.exists()).collect(),
            around: Surroundings::of(&scratch, online),
            temporary: scratch.join("tmp"),
            new_root: scratch.join("root"),
        }
    }

    pub fn variables(&self) -> impl Iterator<Item = (&'static str, PathBuf)> {
        let temporary = ["TMPDIR", "TEMP", "TMP"];
        let temporary = temporary.map(|name| (name, PathBuf::from(TEMPORARY)));
        let (home, own) = (self.around.real_home.as_ref(), &self.around.home);
        let others = self.around.variables.iter().map(move |(name, place)| {
            let inside = place.strip_prefix(own).ok();
            let seen = inside.zip(home).map(|(inside, home)| home.join(inside));
            (*name, seen.unwrap_or_else(|| place.clone()))
        });
        temporary.into_iter().chain(others)
    }
}

fn holds_too_much(root: &Path) -> bool {
    let places = OF_THE_SYSTEM.into_iter().map(PathBuf::from);
    let mut places = places.chain(env::home_dir());
    places.any(|place| place.starts_with(root))
}

pub fn scratch_for(root: &Path) -> io::Result<Scratch> {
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
    let scratch = fs::canonicalize(&ours)?.join(format!("{a:08x}{b:08x}"));
    let nothing = scratch.join("nothing");
    for part in ["home", "tmp", "root", "nothing"] {
        making.create(scratch.join(part))?;
    }
    Ok(Scratch {
        root: nothing,
        scratch,
    })
}

pub fn prepare(root: &Path, online: bool) -> io::Result<Folder> {
    let root = fs::canonicalize(root)?;
    if holds_too_much(&root) {
        return Err(io::Error::other("it holds more than a project"));
    }
    let scratch = scratch_for(&root)?.scratch;
    Ok(Folder::with(&root, scratch, online))
}
