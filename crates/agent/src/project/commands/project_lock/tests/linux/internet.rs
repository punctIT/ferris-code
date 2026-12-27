use std::net::{Ipv4Addr, TcpListener};

use crate::fake::TestFolder;
use crate::project::commands::project_lock::tests::linux::can_be_tried;
use crate::project::commands::project_lock::tests::{finish, run};
use crate::project::commands::{Reach, Running};

fn knock(address: &str, port: u16) -> String {
    format!("bash -c 'exec 3<>/dev/tcp/{address}/{port}'")
}

#[test]
fn only_a_yes_opens_the_internet() {
    if !can_be_tried() {
        return;
    }
    let test = TestFolder::new("room-internet");
    let (code, output) = run(&knock("192.0.2.1", 9), test.path());
    assert!(code != 0 && output.contains("unreachable"), "{output}");
    let (code, output) = run(
        "ls /sys/class/net; cat /proc/net/route | wc -l",
        test.path(),
    );
    assert!(code == 0 && output.ends_with('1'), "{output}");
}

#[test]
fn this_computer_is_reached_only_with_the_internet() {
    if !can_be_tried() {
        return;
    }
    let test = TestFolder::new("room-localhost");
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
    let text = knock("127.0.0.1", listener.local_addr().unwrap().port());
    assert_ne!(run(&text, test.path()).0, 0);
    let online = Running::start(&text, test.path(), Reach::Online).unwrap();
    let (code, output) = finish(&online);
    assert_eq!(code, 0, "{output}");
}

#[test]
fn a_server_inside_hears_what_runs_with_it() {
    if !can_be_tried() {
        return;
    }
    let test = TestFolder::new("room-server");
    let text = "python3 -c \"
import socket, threading
s = socket.create_server(('127.0.0.1', 0))
c = socket.create_connection(s.getsockname())
s.accept()[0].sendall(b'hello')
print(c.recv(5).decode())
\"";
    assert_eq!(run(text, test.path()), (0, "hello".to_owned()));
}

#[test]
fn a_server_nobody_could_open_is_noticed() {
    if !can_be_tried() {
        return;
    }
    let test = TestFolder::new("room-unseen");
    let text = "echo 'ready at http://localhost:3000/'; sleep 30";
    let running = Running::start(text, test.path(), Reach::Project).unwrap();
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap();
    let wish = runtime.block_on(running.wishes());
    assert_eq!(wish.needs, Reach::Online);
    running.stop();
}
