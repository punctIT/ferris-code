use std::path::Path;
use std::process::Command;

const PROGRAM: &str = if cfg!(windows) {
    "explorer"
} else if cfg!(target_os = "macos") {
    "open"
} else {
    "xdg-open"
};

pub fn show(folder: &Path) -> bool {
    folder.is_absolute() && folder.is_dir() && Command::new(PROGRAM).arg(folder).spawn().is_ok()
}
