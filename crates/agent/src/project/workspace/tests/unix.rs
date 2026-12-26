use std::os::unix::fs::symlink;

use super::setup;

#[test]
fn a_link_does_not_make_the_outside_inside() {
    let s = setup("boundary-link");
    symlink(s.full("app-two"), s.full("app/link")).unwrap();
    assert!(!s.inside("link/notes.txt"));
    assert!(!s.inside("link/not-yet.txt"));
    assert!(!s.inside("link/../app-two"));
    assert!(!s.inside("/etc/passwd"));
}
