use std::collections::BTreeMap;
use std::ffi::{OsStr, OsString};
use std::os::windows::ffi::OsStrExt;
use std::process::Command;

use crate::project::commands::project_lock::surroundings::harmless_variables;
use crate::project::commands::project_lock::windows::folder::Folder;

pub fn line(command: &Command) -> Vec<u16> {
    let mut line = Vec::new();
    add(&mut line, command.get_program(), true);
    for part in command.get_args() {
        line.push(u16::from(b' '));
        add(&mut line, part, false);
    }
    line.push(0);
    line
}

fn add(line: &mut Vec<u16>, part: &OsStr, always_quoted: bool) {
    const SPACE: u16 = b' ' as u16;
    const TAB: u16 = b'\t' as u16;
    const QUOTE: u16 = b'"' as u16;
    const SLASH: u16 = b'\\' as u16;
    let part: Vec<u16> = part.encode_wide().collect();
    let has_space = part.iter().any(|&c| c == SPACE || c == TAB);
    let quoted = always_quoted || part.is_empty() || has_space;
    if quoted {
        line.push(QUOTE);
    }
    let mut slashes = 0;
    for c in part {
        if c == SLASH {
            slashes += 1;
        } else {
            if c == QUOTE {
                line.extend(std::iter::repeat_n(SLASH, slashes + 1));
            }
            slashes = 0;
        }
        line.push(c);
    }
    if quoted {
        line.extend(std::iter::repeat_n(SLASH, slashes));
        line.push(QUOTE);
    }
}

pub fn environment(command: &Command, folder: &Folder) -> Vec<u16> {
    let mut all: BTreeMap<OsString, (OsString, OsString)> = BTreeMap::new();
    let mut set = |name: OsString, value: OsString| {
        all.insert(name.to_ascii_uppercase(), (name, value));
    };
    for (name, value) in harmless_variables() {
        set(name, value);
    }
    for (name, value) in command.get_envs() {
        if let Some(value) = value {
            set(name.into(), value.into());
        }
    }
    for (name, value) in folder.variables() {
        set(name.into(), value.into());
    }
    let mut block = Vec::new();
    for (name, value) in all.into_values() {
        block.extend(name.encode_wide());
        block.push(u16::from(b'='));
        block.extend(value.encode_wide());
        block.push(0);
    }
    block.push(0);
    block
}
