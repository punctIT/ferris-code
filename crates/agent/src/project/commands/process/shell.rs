use std::path::Path;
use std::process::Command;

use sandbox::set_apart;

use crate::project::commands::process::system;

const SETTINGS: [(&str, &str); 7] = [
    ("GIT_PAGER", "cat"),
    ("GIT_TERMINAL_PROMPT", "0"),
    ("NO_COLOR", "1"),
    ("PAGER", "cat"),
    ("PYTHONIOENCODING", "utf-8"),
    ("PYTHONUNBUFFERED", "1"),
    ("TERM", "dumb"),
];

pub fn command(text: &str, folder: &Path) -> Command {
    let mut command = system::shell(text);
    command.current_dir(folder).envs(SETTINGS);
    set_apart(&mut command);
    command
}

pub fn in_folder(folder: &str, text: &str) -> String {
    system::in_folder(folder, text)
}

pub fn quietly(program: &Path) -> Command {
    let mut command = Command::new(program);
    command.envs(SETTINGS);
    set_apart(&mut command);
    command
}
