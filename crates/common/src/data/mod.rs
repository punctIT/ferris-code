#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "macos")]
mod macos;
#[cfg(any(target_os = "linux", target_os = "macos"))]
mod unix;
#[cfg(target_os = "windows")]
mod windows;

use std::path::{Path, PathBuf};
use std::{fs, io};

#[cfg(target_os = "linux")]
use linux as system;
#[cfg(target_os = "macos")]
use macos as system;
#[cfg(target_os = "windows")]
use windows as system;

const NAME: &str = "ferris-code";
pub const OLD_NAME: &str = "rust-code";
pub const PASTED: &str = "pasted";

pub fn folder() -> Option<PathBuf> {
    system::for_the_user().map(|base| ours_in(&base))
}

pub fn local_folder() -> Option<PathBuf> {
    system::for_this_computer().map(|base| ours_in(&base))
}

pub fn keep_private() -> io::Result<()> {
    let ours = [folder(), local_folder()];
    ours.iter()
        .flatten()
        .try_for_each(|f| system::keep_private(f))
}

pub fn pictures_in(data: &Path) -> PathBuf {
    data.join("pictures")
}

pub fn pasted_in(data: &Path) -> PathBuf {
    pictures_in(data).join(PASTED)
}

fn ours_in(base: &Path) -> PathBuf {
    let (now, before) = (base.join(NAME), base.join(OLD_NAME));
    if !now.exists() && before.is_dir() && fs::rename(&before, &now).is_err() && before.is_dir() {
        return before;
    }
    now
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_was_saved_under_the_old_name_is_kept() {
        let base = std::env::temp_dir().join(format!("ferris-code-data-{}", std::process::id()));
        let _ = fs::remove_dir_all(&base);
        assert_eq!(ours_in(&base), base.join(NAME));

        fs::create_dir_all(base.join(OLD_NAME)).unwrap();
        fs::write(base.join(OLD_NAME).join("settings.toml"), "theme").unwrap();
        assert_eq!(ours_in(&base), base.join(NAME));
        assert!(base.join(NAME).join("settings.toml").is_file());
        assert!(!base.join(OLD_NAME).exists());

        fs::create_dir_all(base.join(OLD_NAME)).unwrap();
        assert_eq!(ours_in(&base), base.join(NAME));
        assert!(base.join(OLD_NAME).exists());
        fs::remove_dir_all(&base).unwrap();
    }
}
