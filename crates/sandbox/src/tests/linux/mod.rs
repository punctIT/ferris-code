mod escapes;
mod files;
mod internet;
mod kernel;

use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};
use std::{env, fs};

use crate::is_possible;

struct AtHome(PathBuf);

impl AtHome {
    fn new(name: &str) -> Self {
        let home = env::home_dir().unwrap();
        let folder = home.join(format!(".ferris-code-{name}-{}", std::process::id()));
        fs::create_dir_all(&folder).unwrap();
        Self(folder)
    }
}

impl Drop for AtHome {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

pub fn link(at: &Path, to: &Path) {
    symlink(to, at).unwrap();
}

fn can_be_tried() -> bool {
    if !is_possible() {
        eprintln!("commands can't be locked on this computer, so this wasn't tried");
    }
    is_possible()
}
