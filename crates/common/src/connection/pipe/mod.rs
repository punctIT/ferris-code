#[cfg(not(target_os = "windows"))]
mod unix;
#[cfg(target_os = "windows")]
mod windows;

use std::io;

pub use interprocess::TryClone;
pub use interprocess::local_socket::traits::{Listener as Accept, ListenerExt};
pub use interprocess::local_socket::{Listener, Stream};
use interprocess::local_socket::{ListenerOptions, prelude::*};

#[cfg(not(target_os = "windows"))]
use unix as system;
#[cfg(target_os = "windows")]
use windows as system;

#[cfg(target_os = "linux")]
pub use unix::folder;

const SERVICE: &str = "ferris-code-service";
const SERVICE_VARIABLE: &str = "FERRIS_CODE_PIPE";

pub fn service() -> String {
    std::env::var(SERVICE_VARIABLE)
        .ok()
        .filter(|name| !name.is_empty())
        .unwrap_or_else(|| SERVICE.to_owned())
}

pub fn is_usual() -> bool {
    service() == SERVICE
}

pub fn listen(name: &str) -> io::Result<Listener> {
    let left_behind = system::STAYS_AFTER_A_CRASH && connect(name).is_err();
    ListenerOptions::new()
        .name(system::full(name)?)
        .try_overwrite(left_behind)
        .create_sync()
}

pub fn connect(name: &str) -> io::Result<Stream> {
    Stream::connect(system::full(name)?)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{Read, Write};
    use std::sync::mpsc;
    use std::thread;
    use std::time::Duration;

    fn name(test: &str) -> String {
        format!("ferris-code-test-{}-{test}", std::process::id())
    }

    #[test]
    fn a_name_belongs_to_one_listener() {
        let name = name("taken");
        assert!(connect(&name).is_err());
        let first = listen(&name).unwrap();
        assert!(listen(&name).is_err());
        drop(first);
        assert!(listen(&name).is_ok());
    }

    #[test]
    fn writing_does_not_wait_for_a_silent_reader() {
        let name = name("both-ways");
        let listener = listen(&name).unwrap();
        let mut app = connect(&name).unwrap();
        let mut service = listener.accept().unwrap();
        let mut waiting = app.try_clone().unwrap();
        let (tell, heard) = mpsc::channel();
        thread::spawn(move || {
            let mut byte = [0];
            waiting.read_exact(&mut byte).unwrap();
            tell.send(byte[0]).unwrap();
        });
        thread::sleep(Duration::from_millis(100));
        let big = vec![7; 300_000];
        let sent = big.clone();
        thread::spawn(move || app.write_all(&sent).unwrap());
        let mut got = vec![0; big.len()];
        service.read_exact(&mut got).unwrap();
        assert!(got == big && heard.try_recv().is_err());
        service.write_all(&[9]).unwrap();
        assert_eq!(heard.recv_timeout(Duration::from_secs(5)), Ok(9));
    }
}
