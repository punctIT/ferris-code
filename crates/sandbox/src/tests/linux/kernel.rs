use std::process::Command;
use std::thread::scope;

use common::fake::TestFolder;

use crate::tests::linux::can_be_tried;
use crate::tests::run;

const NOT_PERMITTED: i32 = 1;
const NOT_KNOWN: i32 = 38;
const NO_SUCH_KIND: i32 = 97;
const NO_SUCH_TOPIC: i32 = 93;
const FROM_LATER: i64 = 467;
const NO_KIND: i32 = 0;
const DATAGRAMS: i32 = 2;
const RAW: i32 = 3;
const ENCRYPTION: i32 = 38;
const VIRTUAL: i32 = 40;
const PACKETS: i32 = 17;
const FIREWALL: i32 = 12;

fn call(number: i64) -> String {
    format!("perl -e 'exit(syscall({number}, -1, -1, -1) == -1 ? $! + 0 : 0)'")
}

fn socket(kind: i32, how: i32, topic: i32) -> String {
    format!("perl -e 'exit(socket(my $s, {kind}, {how}, {topic}) ? 0 : $! + 0)'")
}

#[test]
fn doors_of_the_kernel_are_shut() {
    let has_perl = Command::new("perl").args(["-e", "1"]).status().is_ok();
    if !can_be_tried() || !has_perl {
        return;
    }
    let test = TestFolder::new("room-kernel");
    let asked = [
        (call(libc::SYS_getppid), 0),
        (call(libc::SYS_bpf), NOT_PERMITTED),
        (call(libc::SYS_kexec_file_load), NOT_PERMITTED),
        (call(libc::SYS_settimeofday), NOT_PERMITTED),
        (call(libc::SYS_syslog), NOT_PERMITTED),
        (call(libc::SYS_io_uring_setup), NOT_KNOWN),
        (call(FROM_LATER), NOT_KNOWN),
        (call(FROM_LATER + 500), NOT_KNOWN),
        (socket(libc::AF_INET, DATAGRAMS, 0), 0),
        (socket(libc::AF_UNIX, DATAGRAMS, 0), 0),
        (socket(libc::AF_NETLINK, RAW, 0), 0),
        (socket(libc::AF_NETLINK, RAW, FIREWALL), NO_SUCH_TOPIC),
        (socket(ENCRYPTION, DATAGRAMS, 0), NO_SUCH_KIND),
        (socket(VIRTUAL, DATAGRAMS, 0), NO_SUCH_KIND),
        (socket(PACKETS, RAW, 0), NO_SUCH_KIND),
        (socket(NO_KIND, RAW, 0), NO_SUCH_KIND),
    ];
    scope(|scope| {
        for (text, expected) in &asked {
            let folder = test.path();
            scope.spawn(move || {
                let (code, output) = run(text, folder);
                assert_eq!(code, *expected, "{text}: {output}");
            });
        }
    });
}

#[test]
fn it_can_never_fill_the_computer_with_programs() {
    if !can_be_tried() {
        return;
    }
    let test = TestFolder::new("room-many");
    let (code, output) = run("ulimit -u; ulimit -u 100000 || echo kept", test.path());
    assert!(code == 0 && output.starts_with("4096\n"), "{output}");
    assert!(output.ends_with("kept"), "{output}");
}

#[test]
fn records_of_the_system_are_hidden() {
    if !can_be_tried() {
        return;
    }
    let test = TestFolder::new("room-records");
    let (code, output) = run("ls /var", test.path());
    let hidden = ["log", "mail", "spool", "backups", "crash", "run"];
    let seen = output.lines().find(|line| hidden.contains(line));
    assert!(code == 0 && output.contains("lib"), "{output}");
    assert_eq!(seen, None);
}
