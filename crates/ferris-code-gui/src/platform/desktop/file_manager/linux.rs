use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::thread;

use url::Url;
use zbus::blocking::Connection;

const PROGRAM: &str = "xdg-open";
const MANAGER: &str = "org.freedesktop.FileManager1";
const PLACE: &str = "/org/freedesktop/FileManager1";
const NOT_AT_START: &str = "";

pub fn open(path: &Path) -> bool {
    let mut command = Command::new(PROGRAM);
    command.arg(path).stdin(Stdio::null());
    command.stdout(Stdio::null()).stderr(Stdio::null());
    let Ok(mut child) = command.spawn() else {
        return false;
    };
    thread::spawn(move || child.wait());
    true
}

pub fn point_at(file: &Path) -> bool {
    let file = file.to_owned();
    thread::spawn(move || {
        if ask_the_manager(&file).is_none() {
            open(&folder_of(&file));
        }
    });
    true
}

fn folder_of(file: &Path) -> PathBuf {
    file.parent().unwrap_or(file).to_owned()
}

fn ask_the_manager(file: &Path) -> Option<()> {
    let address = Url::from_file_path(file).ok()?;
    let files = [address.as_str()];
    let bus = Connection::session().ok()?;
    let wish = (files.as_slice(), NOT_AT_START);
    bus.call_method(Some(MANAGER), PLACE, Some(MANAGER), "ShowItems", &wish)
        .ok()?;
    Some(())
}
