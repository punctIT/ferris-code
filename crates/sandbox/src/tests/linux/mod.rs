mod escapes;
mod files;
mod internet;
mod kernel;

use std::os::unix::fs::symlink;
use std::path::Path;

use crate::is_possible;

pub fn link(at: &Path, to: &Path) {
    symlink(to, at).unwrap();
}

fn can_be_tried() -> bool {
    if !is_possible() {
        eprintln!("commands can't be locked on this computer, so this wasn't tried");
    }
    is_possible()
}
