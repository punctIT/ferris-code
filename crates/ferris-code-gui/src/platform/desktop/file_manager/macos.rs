use std::path::Path;
use std::process::Command;

const PROGRAM: &str = "open";

pub fn open(path: &Path) -> bool {
    Command::new(PROGRAM).arg(path).spawn().is_ok()
}

pub fn point_at(file: &Path) -> bool {
    Command::new(PROGRAM).arg("-R").arg(file).spawn().is_ok()
}
