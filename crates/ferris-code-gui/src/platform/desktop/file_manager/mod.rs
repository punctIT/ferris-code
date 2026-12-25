#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "macos")]
mod macos;
#[cfg(target_os = "windows")]
mod windows;

use std::path::Path;

#[cfg(target_os = "linux")]
use linux as system;
#[cfg(target_os = "macos")]
use macos as system;
#[cfg(target_os = "windows")]
use windows as system;

pub fn show(folder: &Path) -> bool {
    folder.is_absolute() && folder.is_dir() && system::open(folder)
}

pub fn open(file: &Path) -> bool {
    file.is_absolute() && file.is_file() && system::open(file)
}

pub fn show_file(file: &Path) -> bool {
    file.is_absolute() && file.is_file() && system::point_at(file)
}
