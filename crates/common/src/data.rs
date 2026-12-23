use std::fs;
use std::path::{Path, PathBuf};

const NAME: &str = "ferris-code";
pub const OLD_NAME: &str = "rust-code";
pub const PASTED: &str = "pasted";

pub fn folder() -> Option<PathBuf> {
    let named = |name| std::env::var_os(name).map(PathBuf::from);
    let base = if cfg!(windows) {
        named("APPDATA")
    } else if cfg!(target_os = "macos") {
        std::env::home_dir().map(|home| home.join("Library/Application Support"))
    } else {
        named("XDG_CONFIG_HOME")
            .filter(|path| path.is_absolute())
            .or_else(|| std::env::home_dir().map(|home| home.join(".config")))
    };
    Some(ours_in(&base?))
}

pub fn local_folder() -> Option<PathBuf> {
    if cfg!(windows) {
        let local = std::env::var_os("LOCALAPPDATA")?;
        Some(ours_in(Path::new(&local)))
    } else {
        folder()
    }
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
