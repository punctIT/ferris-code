use std::io;

pub use interprocess::TryClone;
pub use interprocess::local_socket::traits::{Listener as Accept, ListenerExt};
use interprocess::local_socket::{GenericNamespaced, ListenerOptions, Name, prelude::*};
pub use interprocess::local_socket::{Listener, Stream};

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
    let left_behind = cfg!(unix) && connect(name).is_err();
    ListenerOptions::new()
        .name(full(name)?)
        .try_overwrite(left_behind)
        .create_sync()
}

pub fn connect(name: &str) -> io::Result<Stream> {
    Stream::connect(full(name)?)
}

fn full(name: &str) -> io::Result<Name<'_>> {
    name.to_ns_name::<GenericNamespaced>()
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
