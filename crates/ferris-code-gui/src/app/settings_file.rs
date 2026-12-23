use std::fs;
use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};
use std::time::Duration;

use crate::state::Saved;

const SETTLE: f64 = 0.8;

pub struct SettingsFile {
    path: Option<PathBuf>,
    on_disk: Saved,
    pending: Option<(Saved, f64)>,
}

impl SettingsFile {
    pub fn open(path: Option<PathBuf>) -> Self {
        let (path, on_disk) = match path.map(|p| (read(&p), p)) {
            Some((Ok(saved), path)) => (Some(path), saved),
            Some((Err(err), path)) => {
                eprintln!("ferris-code: cannot read {}: {err}", path.display());
                (None, Saved::default())
            }
            None => (None, Saved::default()),
        };
        Self {
            path,
            on_disk,
            pending: None,
        }
    }

    pub fn saved(&self) -> &Saved {
        &self.on_disk
    }

    pub fn keep(&mut self, current: Saved, now: f64) -> Option<Duration> {
        if current == self.on_disk {
            self.pending = None;
            return None;
        }
        let since = match &self.pending {
            Some((waiting, since)) if *waiting == current => *since,
            _ => now,
        };
        let left = since + SETTLE - now;
        if left > 0.0 {
            self.pending = Some((current, since));
            return Some(Duration::from_secs_f64(left));
        }
        self.write(current);
        None
    }

    pub fn write(&mut self, current: Saved) {
        self.pending = None;
        if current == self.on_disk {
            return;
        }
        if let Some(path) = &self.path
            && let Err(err) = replace(path, &current)
        {
            eprintln!("ferris-code: cannot write {}: {err}", path.display());
        }
        self.on_disk = current;
    }
}

fn read(path: &Path) -> io::Result<Saved> {
    let text = match fs::read_to_string(path) {
        Ok(text) => text,
        Err(err) if err.kind() == ErrorKind::NotFound => return Ok(Saved::default()),
        Err(err) if err.kind() == ErrorKind::InvalidData => String::from("\0"),
        Err(err) => return Err(err),
    };
    toml::from_str(&text).or_else(|err| {
        let aside = path.with_extension("broken.toml");
        eprintln!("ferris-code: {} moved aside: {err}", path.display());
        fs::rename(path, aside).map(|()| Saved::default())
    })
}

fn replace(path: &Path, saved: &Saved) -> io::Result<()> {
    let text = toml::to_string_pretty(saved).map_err(io::Error::other)?;
    if let Some(folder) = path.parent() {
        fs::create_dir_all(folder)?;
    }
    let fresh = path.with_extension("toml.new");
    fs::write(&fresh, text)?;
    fs::rename(fresh, path)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::{ThemeChoice, UiState};

    struct Folder(PathBuf);

    impl Folder {
        fn new(name: &str) -> Self {
            let id = std::process::id();
            let path = std::env::temp_dir().join(format!("ferris-code-settings-{id}-{name}"));
            fs::create_dir_all(&path).unwrap();
            Self(path)
        }

        fn file(&self) -> PathBuf {
            self.0.join("inner").join("settings.toml")
        }

        fn open(&self) -> SettingsFile {
            SettingsFile::open(Some(self.file()))
        }
    }

    impl Drop for Folder {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn with_width(width: f32) -> Saved {
        let mut state = UiState::default();
        state.prefs.theme = ThemeChoice::Light;
        state.sidebar.width = width;
        Saved::of(&state, 1.0)
    }

    #[test]
    fn a_change_is_written_once_it_settles() {
        let f = Folder::new("settles");
        let mut file = f.open();
        assert_eq!(*file.saved(), Saved::default());
        assert_eq!(file.keep(Saved::default(), 0.0), None);
        assert!(file.keep(with_width(300.0), 1.0).is_some());
        assert!(file.keep(with_width(310.0), 1.7).is_some());
        assert!(file.keep(with_width(310.0), 2.4).is_some());
        assert!(!f.file().exists());
        assert_eq!(file.keep(with_width(310.0), 2.6), None);
        assert_eq!(*f.open().saved(), with_width(310.0));
    }

    #[test]
    fn closing_writes_at_once_and_replaces_the_old_file() {
        let f = Folder::new("closing");
        f.open().write(with_width(300.0));
        f.open().write(with_width(320.0));
        assert_eq!(*f.open().saved(), with_width(320.0));
        assert_eq!(fs::read_dir(f.0.join("inner")).unwrap().count(), 1);
    }

    #[test]
    fn a_broken_file_is_set_aside_not_lost() {
        for (name, bytes) in [
            ("text", &b"theme = = 1"[..]),
            ("bytes", &[0xff, 0xfe, 0x00]),
        ] {
            let f = Folder::new(name);
            fs::create_dir_all(f.0.join("inner")).unwrap();
            fs::write(f.file(), bytes).unwrap();
            let mut file = f.open();
            assert_eq!(*file.saved(), Saved::default());
            let aside = f.file().with_extension("broken.toml");
            assert_eq!(fs::read(aside).unwrap(), bytes);
            file.write(with_width(300.0));
            assert_eq!(*f.open().saved(), with_width(300.0));
        }
    }

    #[test]
    fn a_file_that_cannot_be_read_is_never_overwritten() {
        let f = Folder::new("unreadable");
        fs::create_dir_all(f.file()).unwrap();
        f.open().write(with_width(300.0));
        assert!(f.file().is_dir());
    }
}
