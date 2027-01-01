use std::process::{Command, Stdio};
use std::thread;

const PROGRAM: &str = "xdg-open";

pub fn open(link: &str) -> bool {
    let mut command = Command::new(PROGRAM);
    command.arg(link).stdin(Stdio::null());
    command.stdout(Stdio::null()).stderr(Stdio::null());
    let Ok(mut child) = command.spawn() else {
        return false;
    };
    thread::spawn(move || child.wait());
    true
}
