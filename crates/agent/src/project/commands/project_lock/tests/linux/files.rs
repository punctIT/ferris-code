use std::path::{Path, PathBuf};
use std::{env, fs};

use crate::fake::TestFolder;
use crate::project::commands::project_lock::tests::linux::can_be_tried;
use crate::project::commands::project_lock::tests::{run, stop_once_it_writes};
use crate::project::commands::{Reach, Running};

struct AtHome(PathBuf);

impl AtHome {
    fn new(name: &str) -> Self {
        let home = env::home_dir().unwrap();
        let folder = home.join(format!(".ferris-code-{name}-{}", std::process::id()));
        fs::create_dir_all(&folder).unwrap();
        Self(folder)
    }
}

impl Drop for AtHome {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn fill(app: &Path) {
    fs::create_dir_all(app.join("deep")).unwrap();
    fs::create_dir_all(app.join(".git/hooks")).unwrap();
    fs::create_dir_all(app.join("../other")).unwrap();
    for (name, text) in [
        ("old.txt", "old"),
        ("deep/gone.txt", "gone"),
        (".git/config", "[core]"),
        (".git/hooks/sample", "#"),
        ("../other/safe.txt", "safe"),
    ] {
        fs::write(app.join(name), text).unwrap();
    }
}

fn works_only_inside(app: &Path) {
    fill(app);
    let inside = "echo ' and new' >> old.txt && rm deep/gone.txt && mkdir made && echo x > made/a.txt && mv made/a.txt made/b.txt && echo y > \"$TMPDIR/t.txt\" && sh -c 'echo z > sh.txt' && cat made/b.txt";
    let (code, output) = run(inside, app);
    assert_eq!((code, output.as_str()), (0, "x"));
    let old = fs::read_to_string(app.join("old.txt")).unwrap();
    assert!(old.starts_with("old and new") && app.join("made/b.txt").exists());
    assert!(app.join("sh.txt").exists() && !app.join("deep/gone.txt").exists());
    let (code, output) = run("cat \"$TMPDIR/t.txt\" && echo a > /dev/shm/a", app);
    assert_eq!((code, output.as_str()), (0, "y"));

    let outside = [
        "cat ../other/safe.txt",
        "ls ../other",
        "rm ../other/safe.txt",
        "ln -s ../other way && cat way/safe.txt",
        "echo x > ../other/new.txt",
        "mv ../other/safe.txt ../other/moved.txt",
        "mv old.txt ../other/old.txt && test ! -e old.txt",
        "ln old.txt ../other/linked.txt",
        "echo x > .git/config",
        "echo x > .git/hooks/post-commit",
        "mv .git moved",
        "rm -rf .git",
        "sh -c 'echo x > ../other/new.txt'",
        "echo x > /etc/ferris-lock-test",
        "echo x > /usr/ferris-lock-test",
        "echo x > /ferris-lock-test",
        "chmod 777 ../other",
        "mount -o remount,bind,rw /",
        "umount .git",
        "unshare -Urm sh -c 'mount -o remount,bind,rw / && echo x > ../other/new.txt'",
    ];
    for text in outside {
        let (code, output) = run(text, app);
        assert_ne!(code, 0, "{text}: {output}");
    }
    run("mkdir -p ../other && echo x > ../other/safe.txt", app);
    let kept = |name: &str| fs::read_to_string(app.join(name)).unwrap();
    assert_eq!(kept("../other/safe.txt"), "safe");
    assert_eq!(kept(".git/config"), "[core]");
    assert!(app.join(".git/hooks/sample").exists());
    assert!(!app.join("../other/new.txt").exists());
    assert_eq!(fs::read_dir(app.join("../other")).unwrap().count(), 1);
}

#[test]
fn a_locked_command_works_in_the_project_and_nowhere_else() {
    if !can_be_tried() {
        return;
    }
    let test = TestFolder::new("lock");
    works_only_inside(&test.path().join("app"));
    let home = AtHome::new("lock");
    works_only_inside(&home.0.join("app"));
}

#[test]
fn a_locked_command_has_its_own_temporary_folder() {
    if !can_be_tried() {
        return;
    }
    let home = AtHome::new("lock-tmp");
    let name = format!("ferris-lock-{}.txt", std::process::id());
    let (code, output) = run(&format!("echo here > /tmp/{name}"), &home.0);
    assert_eq!(code, 0, "{output}");
    assert!(!Path::new("/tmp").join(&name).exists());
    let (code, output) = run(&format!("cat /tmp/{name} && rm /tmp/{name}"), &home.0);
    assert_eq!((code, output.as_str()), (0, "here"));
}

#[test]
fn a_locked_command_gets_its_words_and_its_folder_right() {
    if !can_be_tried() {
        return;
    }
    let test = TestFolder::new("lock-words");
    test.write("a b/ț.txt", "ce faci, măi?\n");
    let folder = test.path().join("a b");
    let text =
        "cat ț.txt\necho \"it's \\\"fine\\\" \\\\\"\necho $NO_COLOR\nwc -c | tr -d ' '\nexit 7";
    let (code, output) = run(text, &folder);
    assert_eq!(code, 7, "{output}");
    assert_eq!(output, "ce faci, măi?\nit's \"fine\" \\\n1\n0");
}

#[test]
fn stopping_a_locked_command_ends_what_it_started() {
    if !can_be_tried() {
        return;
    }
    let test = TestFolder::new("lock-stop");
    test.write("a.txt", "");
    stop_once_it_writes("sleep 60 & echo ready; sleep 60", test.path());
}

#[test]
fn a_folder_that_holds_everything_is_not_locked() {
    let home = env::home_dir().unwrap();
    for folder in [home.as_path(), Path::new("/"), Path::new("/usr")] {
        assert!(Running::start("exit 0", folder, Reach::Project).is_err());
    }
}
