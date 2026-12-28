mod escapes;
mod files;
mod internet;
mod names;

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use crate::set_apart;

pub fn link(at: &Path, to: &Path) {
    let [at, to] = [at, to].map(|path| path.components().collect::<PathBuf>());
    let mut making = Command::new("cmd");
    making.args(["/c", "mklink", "/J"]).arg(at).arg(to);
    making.stdin(Stdio::null()).stdout(Stdio::null());
    set_apart(&mut making);
    assert!(making.status().unwrap().success());
}
