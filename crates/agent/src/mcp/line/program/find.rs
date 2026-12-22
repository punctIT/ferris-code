use std::ffi::OsStr;
use std::path::{Path, PathBuf};

pub fn find(command: &str, folder: Option<&Path>) -> Option<PathBuf> {
    let asked = Path::new(command);
    if asked.components().count() > 1 || asked.is_absolute() {
        let path = folder.map_or_else(|| asked.to_owned(), |folder| folder.join(asked));
        return with_ending(&path);
    }
    let folders = std::env::var_os("PATH")?;
    in_folders(asked, &folders)
}

fn in_folders(asked: &Path, folders: &OsStr) -> Option<PathBuf> {
    let mut folders = std::env::split_paths(folders);
    folders.find_map(|folder| with_ending(&folder.join(asked)))
}

#[cfg(windows)]
fn with_ending(path: &Path) -> Option<PathBuf> {
    const ENDINGS: [&str; 4] = ["exe", "cmd", "bat", "com"];

    let known = path.extension().is_some_and(|ending| {
        let ending = ending.to_string_lossy();
        ENDINGS
            .iter()
            .any(|known| ending.eq_ignore_ascii_case(known))
    });
    if known {
        return path.is_file().then(|| path.to_owned());
    }
    let mut paths = ENDINGS.iter().map(|ending| {
        let mut path = path.as_os_str().to_owned();
        path.push(".");
        path.push(ending);
        PathBuf::from(path)
    });
    paths.find(|path| path.is_file())
}

#[cfg(unix)]
fn with_ending(path: &Path) -> Option<PathBuf> {
    use std::os::unix::fs::PermissionsExt;

    let file = path.metadata().ok().filter(std::fs::Metadata::is_file)?;
    (file.permissions().mode() & 0o111 != 0).then(|| path.to_owned())
}

#[cfg(all(test, windows))]
mod tests {
    use super::*;
    use crate::fake::TestFolder;

    #[test]
    fn a_program_is_found_with_its_ending() {
        let test = TestFolder::new("mcp-find");
        for name in ["one/npx", "one/npx.cmd", "two/npx.exe", "app/run.v2.bat"] {
            test.write(name, "");
        }
        let inside = |name: &str| test.path().join(name);
        let folders = std::env::join_paths([inside("one"), inside("two")]).unwrap();
        let npx = |name: &str| in_folders(Path::new(name), &folders);
        assert_eq!(npx("npx"), Some(inside("one").join("npx.cmd")));
        assert_eq!(npx("npx.exe"), Some(inside("two").join("npx.exe")));
        assert_eq!(npx("node"), None);
        let app = inside("app");
        let near = |name: &str| find(name, Some(&app)).is_some();
        assert!(near("./run.v2") && near("./run.v2.bat"));
        assert!(!near("./run") && !near("../one/node"));
        assert!(!find("run.v2.bat", Some(&app)).is_some_and(|path| path.starts_with(&app)));
    }
}
