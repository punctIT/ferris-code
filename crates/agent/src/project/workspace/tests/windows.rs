use std::fs;
use std::process::Command;

use super::setup;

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

#[test]
fn a_link_does_not_make_the_outside_inside() {
    let s = setup("boundary-link");
    let link = s.full("app/link");
    let windows = |path: String| path.replace('/', "\\");
    let link = windows(link);
    let made = Command::new("cmd")
        .args(["/c", "mklink", "/J", &link, &windows(s.full("app-two"))])
        .output()
        .unwrap();
    assert!(made.status.success());
    assert!(!s.inside("link/notes.txt"));
    assert!(!s.inside("link/not-yet.txt"));
    assert!(!s.inside("link"));
    fs::remove_dir(&link).unwrap();
}
