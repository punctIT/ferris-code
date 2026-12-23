use std::fs;

use crate::fake::TestFolder;
use crate::project::workspace::*;

struct Setup {
    folder: TestFolder,
    boundary: Boundary,
}

fn setup(name: &str) -> Setup {
    let folder = TestFolder::new(name);
    fs::create_dir_all(folder.path().join("app/src")).unwrap();
    fs::create_dir_all(folder.path().join("app-two")).unwrap();
    fs::write(folder.path().join("app/src/main.rs"), "").unwrap();
    fs::write(folder.path().join("app-two/notes.txt"), "").unwrap();
    let boundary = Boundary::new(&folder.path().join("app")).unwrap();
    Setup { folder, boundary }
}

impl Setup {
    fn inside(&self, asked: &str) -> bool {
        self.boundary.locate(asked).unwrap().inside
    }

    fn full(&self, name: &str) -> String {
        self.folder.path().join(name).display().to_string()
    }
}

#[test]
fn what_is_in_the_folder_is_inside() {
    let s = setup("boundary-inside");
    for asked in [
        "",
        ".",
        "src",
        "src/main.rs",
        "./src/../src/main.rs",
        "src/not/yet.rs",
    ] {
        assert!(s.inside(asked), "{asked}");
    }
    assert!(s.inside(&s.full("app/src/main.rs")));
    let place = s.boundary.locate("src/main.rs").unwrap();
    assert_eq!(s.boundary.show(&place.path), "src/main.rs");
    assert_eq!(s.boundary.show(s.boundary.root()), ".");
}

#[test]
fn nothing_leads_out_unnoticed() {
    let s = setup("boundary-outside");
    for asked in [
        "..",
        "../app-two/notes.txt",
        "src/../../app-two",
        "src/../../app-two/not-yet.txt",
        "../app/../app-two",
    ] {
        assert!(!s.inside(asked), "{asked}");
    }
    assert!(!s.inside(&s.full("app-two/notes.txt")));
    assert!(!s.inside(&s.full("app-two")));
    let shown = s.boundary.locate("../app-two").unwrap().path;
    assert!(!s.boundary.show(&shown).contains('?'));
}

#[cfg(windows)]
#[test]
fn windows_has_more_ways_to_write_a_path() {
    let s = setup("boundary-windows");
    assert!(s.inside(r"SRC\MAIN.RS"));
    assert!(s.inside(&s.full("app").to_uppercase()));
    for asked in [
        r"\\server\share\file.txt",
        r"\\?\C:\Windows\win.ini",
        r"\\.\COM1",
        r"\Windows\win.ini",
        r"C:\Windows\win.ini",
    ] {
        assert!(!s.inside(asked), "{asked}");
    }
    for asked in ["src/main.rs:hidden", "C:main.rs", "src/main.rs::$DATA"] {
        assert!(s.boundary.locate(asked).is_err(), "{asked}");
    }
}

#[cfg(windows)]
#[test]
fn a_link_does_not_make_the_outside_inside() {
    let s = setup("boundary-link");
    let link = s.full("app/link");
    let windows = |path: String| path.replace('/', "\\");
    let link = windows(link);
    let made = std::process::Command::new("cmd")
        .args(["/c", "mklink", "/J", &link, &windows(s.full("app-two"))])
        .output()
        .unwrap();
    assert!(made.status.success());
    assert!(!s.inside("link/notes.txt"));
    assert!(!s.inside("link/not-yet.txt"));
    assert!(!s.inside("link"));
    fs::remove_dir(&link).unwrap();
}

#[cfg(unix)]
#[test]
fn a_link_does_not_make_the_outside_inside() {
    let s = setup("boundary-link");
    std::os::unix::fs::symlink(s.full("app-two"), s.full("app/link")).unwrap();
    assert!(!s.inside("link/notes.txt"));
    assert!(!s.inside("link/not-yet.txt"));
    assert!(!s.inside("link/../app-two"));
    assert!(!s.inside("/etc/passwd"));
}

#[test]
fn only_a_folder_that_exists_has_a_boundary() {
    let s = setup("boundary-missing");
    assert!(Boundary::new(&s.folder.path().join("gone")).is_err());
    assert!(Boundary::new(&s.folder.path().join("app/src/main.rs")).is_err());
}
