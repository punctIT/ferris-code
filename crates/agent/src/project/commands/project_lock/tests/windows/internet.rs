use std::io::Write;
use std::net::{Ipv4Addr, TcpListener};
use std::thread;
use std::time::Duration;

use tokio::runtime::Builder;
use tokio::time::timeout;

use crate::fake::TestFolder;
use crate::project::commands::project_lock::Wish;
use crate::project::commands::project_lock::tests::{PATIENCE, run};
use crate::project::commands::{Reach, Running};

const NOBODY_LIVES_THERE: &str = "192.0.2.1";

fn first_wish(running: &Running) -> Wish {
    let runtime = Builder::new_current_thread().enable_all().build().unwrap();
    let wish = runtime.block_on(async { timeout(PATIENCE, running.wishes()).await });
    wish.expect("it never asked for more")
}

fn connect_to(address: &str, port: u16) -> String {
    format!(
        "$c = New-Object Net.Sockets.TcpClient; $c.Connect('{address}', {port}); (New-Object IO.StreamReader $c.GetStream()).ReadLine()"
    )
}

#[test]
fn this_computer_is_reached_without_asking() {
    let test = TestFolder::new("room-localhost");
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
    let port = listener.local_addr().unwrap().port();
    let serving = thread::spawn(move || {
        let (mut caller, _) = listener.accept().unwrap();
        caller.write_all(b"hello\n").unwrap();
    });
    let (code, output) = run(&connect_to("127.0.0.1", port), test.path());
    assert_eq!((code, output.as_str()), (0, "hello"));
    serving.join().unwrap();
}

#[test]
fn reaching_for_the_internet_is_noticed_and_can_be_allowed_while_it_runs() {
    let test = TestFolder::new("room-internet");
    let text = connect_to(NOBODY_LIVES_THERE, 9);
    let running = Running::start(&text, test.path(), Reach::Project).unwrap();
    let wish = first_wish(&running);
    assert!(wish.tried.contains(NOBODY_LIVES_THERE), "{}", wish.tried);
    assert_eq!(wish.needs, Reach::Everything);
    assert!(running.let_online() && running.reach() == Reach::Online);
    thread::sleep(Duration::from_millis(100));
    assert_eq!(running.wish(), None);
    running.stop();
}

#[test]
fn a_window_nobody_could_see_is_noticed() {
    let test = TestFolder::new("room-window");
    let text = "Add-Type -TypeDefinition 'using System; using System.Runtime.InteropServices; public class W { [DllImport(\"user32\", CharSet = CharSet.Unicode)] public static extern int MessageBoxW(IntPtr o, string t, string c, uint k); }'; [W]::MessageBoxW([IntPtr]::Zero, 'is it seen?', 'A small window', 0)";
    let running = Running::start(text, test.path(), Reach::Project).unwrap();
    let wish = first_wish(&running);
    assert!(wish.tried.contains("A small window"), "{}", wish.tried);
    assert_eq!(wish.needs, Reach::Everything);
    running.stop();
}
