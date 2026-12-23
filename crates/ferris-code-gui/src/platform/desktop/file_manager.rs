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

pub fn open(file: &Path) -> bool {
    file.is_absolute() && file.is_file() && Command::new(PROGRAM).arg(file).spawn().is_ok()
}

pub fn show_file(file: &Path) -> bool {
    if !file.is_absolute() || !file.is_file() {
        return false;
    }
    let mut command = Command::new(PROGRAM);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        command.raw_arg(format!("/select,\"{}\"", file.display()));
    }
    #[cfg(target_os = "macos")]
    command.arg("-R").arg(file);
    #[cfg(not(any(windows, target_os = "macos")))]
    command.arg(file.parent().unwrap_or(file));
    command.spawn().is_ok()
}
