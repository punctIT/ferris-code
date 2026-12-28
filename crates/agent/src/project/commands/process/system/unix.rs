use std::path::Path;
use std::process::Command;

const BASH: &str = "/bin/bash";
const SH: &str = "/bin/sh";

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
