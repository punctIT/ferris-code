use std::fs;

use common::fake::TestFolder;

use crate::tests::link;
use crate::tests::running::Running;
use crate::{FERRIS_FOLDER, Reach, is_possible};

#[test]
fn a_link_in_place_of_a_kept_folder_starts_nothing() {
    if !is_possible() {
        return;
    }
    for name in [".git", FERRIS_FOLDER] {
        let test = TestFolder::new(&format!("links{name}"));
        test.write("app/a.txt", "");
        test.write("other/safe.txt", "safe");
        let app = test.path().join("app");
        link(&app.join(name), &test.path().join("other"));
        let started = Running::start("exit 0", &app, Reach::Project);
        let why = started.err().map(|err| err.to_string()).unwrap_or_default();
        assert!(why.contains(name), "{why}");
        fs::remove_dir(app.join(name))
            .or_else(|_| fs::remove_file(app.join(name)))
            .unwrap();
    }
}
