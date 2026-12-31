use std::fs;
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::windows::package::database::Database;
use crate::windows::package::{Contents, make, read};
use crate::{Product, Version};

const NO_WINDOW: u32 = 0x0800_0000;

struct Work(PathBuf);

impl Work {
    fn new(name: &str) -> Self {
        let folder = format!("ferris-code-installer-{name}-{}", std::process::id());
        let folder = std::env::temp_dir().join(folder);
        fs::create_dir_all(&folder).unwrap();
        Self(folder)
    }

    fn package(&self) -> PathBuf {
        let write = |name: &str, text: &str| {
            let path = self.0.join(name);
            fs::write(&path, text).unwrap();
            path
        };
        let app = write("some.exe", "not really a program");
        let terminal = write("other.exe", "not really one either");
        let license = write("LICENSE", "MIT");
        let icon = write("some.ico", "not really an icon");
        let contents = Contents {
            app: &app,
            terminal: &terminal,
            license: &license,
            icon: &icon,
        };
        let package = self.0.join("some.msi");
        make(&Product::ferris_code(), &contents, &self.0, &package).unwrap();
        package
    }
}

impl Drop for Work {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn a_package_says_what_it_is() {
    let work = Work::new("says");
    let package = work.package();
    assert_eq!(read(&package).unwrap(), Product::ferris_code());
    let database = Database::open(&package).unwrap();
    let first = |query: &str| database.first(query).unwrap();
    let folder = "SELECT `DefaultDir` FROM `Directory` WHERE `Directory` = 'INSTALLDIR'";
    assert_eq!(first(folder).unwrap(), "FERRIS~1|ferris-code");
    let name = "SELECT `FileName` FROM `File` WHERE `File` = 'app'";
    assert_eq!(first(name).unwrap(), "FERRIS~1.EXE|ferris-code.exe");
    let name = "SELECT `FileName` FROM `File` WHERE `File` = 'terminal'";
    assert_eq!(first(name).unwrap(), "FERRIS~2.EXE|ferris-code-cui.exe");
    let path = "SELECT `Value` FROM `Environment` WHERE `Name` = '=-Path'";
    assert_eq!(first(path).unwrap(), "[~];[INSTALLDIR]");
    let nothing = "SELECT `FileName` FROM `File` WHERE `File` = 'other'";
    assert_eq!(first(nothing), None);
}

#[test]
fn windows_takes_the_files_out_again() {
    let work = Work::new("files");
    let package = work.package();
    let to = work.0.join("out");
    let mut msiexec = Command::new("msiexec.exe");
    msiexec.arg("/a").arg(&package).arg("/qn");
    msiexec.arg(format!("TARGETDIR={}", to.display()));
    let ended = msiexec.creation_flags(NO_WINDOW).status().unwrap();
    assert!(ended.success(), "{ended}");
    let folder = to.join("LocalAppData/Programs/ferris-code");
    let folder = if folder.exists() {
        folder
    } else {
        find(&to, "ferris-code.exe").unwrap()
    };
    let text = |name: &str| fs::read_to_string(folder.join(name)).unwrap();
    assert_eq!(text("ferris-code.exe"), "not really a program");
    assert_eq!(text("ferris-code-cui.exe"), "not really one either");
    assert_eq!(text("LICENSE.txt"), "MIT");
}

fn find(folder: &Path, name: &str) -> Option<PathBuf> {
    let inside = fs::read_dir(folder)
        .ok()?
        .flatten()
        .map(|entry| entry.path());
    let inside: Vec<_> = inside.collect();
    if inside.iter().any(|path| path.ends_with(name)) {
        return Some(folder.to_owned());
    }
    inside.iter().find_map(|path| find(path, name))
}

#[test]
fn a_wrong_file_is_no_package() {
    let work = Work::new("wrong");
    let file = work.0.join("some.msi");
    fs::write(&file, "text").unwrap();
    assert!(read(&file).is_err());
    assert!(Version::read("").is_none());
}
