use std::env;
use std::fs;
use std::os::unix::net::UnixListener;
use std::thread::{scope, sleep};
use std::time::Duration;

use common::fake::TestFolder;

use crate::Reach;
use crate::tests::linux::{AtHome, can_be_tried};
use crate::tests::run;
use crate::tests::running::Running;

const KNOWN_AT_HOME: [&str; 6] = [
    ".cache",
    ".cargo",
    ".config",
    ".gitconfig",
    ".local",
    ".rustup",
];

#[test]
fn nothing_of_the_session_is_there() {
    if !can_be_tried() {
        return;
    }
    let test = TestFolder::new("room-session");
    let here = std::process::id();
    let outside = [
        "test -e /run/docker.sock || test -e /var/run/docker.sock".to_owned(),
        "ls /run/user /run/WSL /mnt/c /media".to_owned(),
        "ls /tmp/.X11-unix".to_owned(),
        "ls /dev/sda /dev/kvm /dev/vsock /dev/mem".to_owned(),
        "test -n \"$DISPLAY$WAYLAND_DISPLAY$DBUS_SESSION_BUS_ADDRESS$XDG_RUNTIME_DIR\"".to_owned(),
        format!("kill -0 {here}"),
        format!("cat /proc/{here}/environ"),
        "test \"$(ls -d /proc/[0-9]* | wc -l)\" -gt 12".to_owned(),
        "ls /.outside".to_owned(),
        "cat /proc/1/environ".to_owned(),
        "head -c 1 /proc/1/mem".to_owned(),
        "ls /proc/1/fd".to_owned(),
        "ls /proc/1/root/home".to_owned(),
        "unshare -Ur true".to_owned(),
        "unshare -m true".to_owned(),
        "mount -t tmpfs none /mnt".to_owned(),
        "cat /etc/shadow".to_owned(),
        "sudo -n true".to_owned(),
    ];
    scope(|scope| {
        for text in &outside {
            let folder = test.path();
            scope.spawn(move || {
                let (code, output) = run(text, folder);
                assert_ne!(code, 0, "{text}: {output}");
            });
        }
    });
}

#[test]
fn of_the_real_home_only_programs_are_seen() {
    if !can_be_tried() {
        return;
    }
    let private = AtHome::new("private");
    let secret = private.0.join("key.txt");
    fs::write(&secret, "secret").unwrap();
    let test = TestFolder::new("room-real-home");
    let (code, output) = run(&format!("cat '{}'", secret.display()), test.path());
    assert!(code != 0 && !output.contains("secret"), "{output}");

    let home = env::home_dir().unwrap();
    let path = env::var_os("PATH").unwrap_or_default();
    let programs = env::split_paths(&path).filter_map(|folder| {
        let first = folder.strip_prefix(&home).ok()?.components().next()?;
        Some(first.as_os_str().to_string_lossy().into_owned())
    });
    let expected: Vec<String> = programs.chain(KNOWN_AT_HOME.map(str::to_owned)).collect();
    let (code, output) = run("ls -A ~", test.path());
    assert_eq!(code, 0, "{output}");
    let is_private = |name: &&str| !expected.iter().any(|known| known == name);
    let private: Vec<&str> = output.lines().filter(is_private).collect();
    assert!(private.is_empty(), "{private:?}");
}

#[test]
fn a_door_left_open_by_another_program_is_not_seen() {
    if !can_be_tried() {
        return;
    }
    let test = TestFolder::new("room-door");
    let app = test.path().join("app");
    fs::create_dir_all(&app).unwrap();
    let door = test.path().join("door.sock");
    let listener = UnixListener::bind(&door).unwrap();
    let text = format!("test -S '{}'", door.display());
    assert_ne!(run(&text, &app).0, 0);
    drop(listener);
}

#[test]
fn its_home_is_its_own_and_lasts() {
    if !can_be_tried() {
        return;
    }
    let test = TestFolder::new("room-home");
    let name = format!("ferris-lock-{}", std::process::id());
    let (code, output) = run(&format!("mkdir ~/{name} && echo $HOME"), test.path());
    let home = env::home_dir().unwrap();
    assert_eq!((code, output.as_str()), (0, &*home.to_string_lossy()));
    assert!(!home.join(&name).exists());
    assert_eq!(run(&format!("rmdir ~/{name}"), test.path()).0, 0);
}

#[test]
fn what_leaves_its_group_ends_too() {
    if !can_be_tried() {
        return;
    }
    let test = TestFolder::new("room-group");
    let text = "setsid sh -c 'while true; do echo x >> beat.txt; sleep 0.05; done' & sleep 0.5; echo done; sleep 60";
    let running = Running::start(text, test.path(), Reach::Project).unwrap();
    running.until_it_writes();
    running.stop();
    sleep(Duration::from_millis(300));
    let beats = || {
        fs::read_to_string(test.path().join("beat.txt"))
            .unwrap()
            .len()
    };
    let before = beats();
    sleep(Duration::from_millis(400));
    assert!(before > 0 && before == beats());
}

#[test]
fn how_it_ended_is_told_right() {
    if !can_be_tried() {
        return;
    }
    let test = TestFolder::new("room-end");
    assert_eq!(run("exit 7", test.path()).0, 7);
    assert_eq!(run("kill -9 $$", test.path()).0, 137);
    assert_eq!(run("sleep 30 & echo x > /dev/null", test.path()).0, 0);
}
