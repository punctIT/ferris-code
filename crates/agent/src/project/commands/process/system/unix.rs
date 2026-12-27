use std::io;
use std::os::unix::process::{CommandExt, ExitStatusExt};
use std::path::Path;
use std::process::{Child, Command, ExitStatus};

use rustix::process::{Pid, Signal, kill_process_group};

const BASH: &str = "/bin/bash";
const SH: &str = "/bin/sh";
const ENDED_BY_A_SIGNAL: i32 = 128;

pub struct Family {
    leader: Pid,
}

impl Family {
    pub fn of(child: &Child) -> io::Result<Self> {
        let leader = Pid::from_child(child);
        Ok(Self { leader })
    }
}

impl Drop for Family {
    fn drop(&mut self) {
        let _ = kill_process_group(self.leader, Signal::KILL);
    }
}

pub fn set_apart(command: &mut Command) {
    command.process_group(0);
}

fn has_bash() -> bool {
    Path::new(BASH).exists()
}

pub fn shell(text: &str) -> Command {
    let mut shell = Command::new(if has_bash() { BASH } else { SH });
    shell.args(["-c", text]);
    shell
}

pub fn in_folder(folder: &str, text: &str) -> String {
    let place = folder.replace('\'', r"'\''");
    let here = if place.starts_with('-') { "./" } else { "" };
    format!("cd '{here}{place}' && {text}")
}

pub fn about_shell() -> &'static str {
    if has_bash() { "with bash" } else { "with sh" }
}

pub fn without_shell_noise(lines: Vec<String>) -> Vec<String> {
    lines
}

pub fn code(status: ExitStatus) -> i32 {
    let signal = status
        .signal()
        .map_or(-1, |signal| ENDED_BY_A_SIGNAL + signal);
    status.code().unwrap_or(signal)
}
