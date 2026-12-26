use std::os::windows::process::CommandExt;
use std::path::Path;
use std::process::Command;

const PROGRAM: &str = "explorer";

pub fn open(path: &Path) -> bool {
    Command::new(PROGRAM).arg(path).spawn().is_ok()
}

pub fn point_at(file: &Path) -> bool {
    let mut command = Command::new(PROGRAM);
    command.raw_arg(format!("/select,\"{}\"", file.display()));
    command.spawn().is_ok()
}
