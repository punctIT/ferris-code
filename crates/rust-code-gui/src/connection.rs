use std::io::ErrorKind;
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread;
use std::time::Duration;

use common::pipe::{self, Stream, TryClone};
use common::wire::{self, Lines};
use common::{ClientRequest, ServerEvent};

const PAUSE: Duration = Duration::from_millis(600);

pub type Waker = Box<dyn Fn() + Send>;

#[derive(Debug)]
pub enum Update {
    Event(ServerEvent),
    Lost,
    Incompatible,
}

type Outbox = Arc<Mutex<Option<Sender<ClientRequest>>>>;

pub struct Connection {
    outbox: Outbox,
    updates: Receiver<Update>,
}

impl Connection {
    pub fn open(pipe: String, wake: Waker) -> Self {
        let outbox = Outbox::default();
        let (tell, updates) = mpsc::channel();
        let link = Link {
            pipe,
            outbox: outbox.clone(),
            tell,
            wake,
        };
        thread::Builder::new()
            .name("rust-code service link".into())
            .spawn(move || link.keep_alive())
            .expect("failed to start the service link");
        Self { outbox, updates }
    }

    pub fn send(&self, request: ClientRequest) {
        if let Some(outbox) = &*self.outbox.lock().unwrap_or_else(PoisonError::into_inner) {
            let _ = outbox.send(request);
        }
    }

    pub fn try_recv(&self) -> Option<Update> {
        self.updates.try_recv().ok()
    }
}

struct Closed;

struct Link {
    pipe: String,
    outbox: Outbox,
    tell: Sender<Update>,
    wake: Waker,
}

impl Link {
    fn keep_alive(&self) {
        while self.attempt().is_ok() {
            thread::sleep(PAUSE);
        }
    }

    fn attempt(&self) -> Result<(), Closed> {
        let Ok(stream) = pipe::connect(&self.pipe) else {
            return Ok(());
        };
        let lines = match wire::open(&stream) {
            Ok(lines) => lines,
            Err(err) if err.kind() == ErrorKind::Unsupported => {
                return self.tell(Update::Incompatible);
            }
            Err(_) => return Ok(()),
        };
        let Ok(out) = stream.try_clone() else {
            return Ok(());
        };
        self.set_outbox(Some(writer(out)));
        let told = self.listen(lines);
        self.set_outbox(None);
        told?;
        self.tell(Update::Lost)
    }

    fn listen(&self, mut lines: Lines<Stream>) -> Result<(), Closed> {
        while let Ok(event) = lines.read() {
            self.tell(Update::Event(event))?;
        }
        Ok(())
    }

    fn tell(&self, update: Update) -> Result<(), Closed> {
        self.tell.send(update).map_err(|_| Closed)?;
        (self.wake)();
        Ok(())
    }

    fn set_outbox(&self, outbox: Option<Sender<ClientRequest>>) {
        *self.outbox.lock().unwrap_or_else(PoisonError::into_inner) = outbox;
    }
}

fn writer(mut out: Stream) -> Sender<ClientRequest> {
    let (outbox, requests) = mpsc::channel::<ClientRequest>();
    thread::spawn(move || {
        for request in requests {
            if wire::write(&mut out, &request).is_err() {
                break;
            }
        }
    });
    outbox
}

#[cfg(test)]
mod tests {
    use super::*;
    use common::SessionId;
    use common::pipe::{Accept, Listener};
    use std::time::Instant;

    fn name(test: &str) -> String {
        format!("rust-code-test-{}-{test}", std::process::id())
    }

    fn wait(connection: &Connection) -> Update {
        let start = Instant::now();
        while start.elapsed() < Duration::from_secs(15) {
            if let Some(update) = connection.try_recv() {
                return update;
            }
            thread::sleep(Duration::from_millis(5));
        }
        panic!("nothing arrived");
    }

    fn accept(listener: &Listener) -> (Stream, Lines<Stream>) {
        let stream = listener.accept().unwrap();
        let lines = wire::open(&stream).unwrap();
        (stream, lines)
    }

    fn hello(text: &str) -> ServerEvent {
        ServerEvent::Error {
            session: None,
            message: text.into(),
        }
    }

    #[test]
    fn it_finds_the_service_again_after_losing_it() {
        let name = name("again");
        let listener = pipe::listen(&name).unwrap();
        let connection = Connection::open(name, Box::new(|| {}));
        for round in ["first", "second"] {
            let (mut stream, mut lines) = accept(&listener);
            wire::write(&mut stream, &hello(round)).unwrap();
            assert!(matches!(wait(&connection), Update::Event(e) if e == hello(round)));
            connection.send(ClientRequest::OpenSession(SessionId(4)));
            let asked: ClientRequest = lines.read().unwrap();
            assert_eq!(asked, ClientRequest::OpenSession(SessionId(4)));
            drop((stream, lines));
            assert!(matches!(wait(&connection), Update::Lost));
        }
    }

    #[test]
    fn requests_without_a_service_go_nowhere() {
        let name = name("nobody");
        let connection = Connection::open(name, Box::new(|| {}));
        connection.send(ClientRequest::OpenSession(SessionId(1)));
        thread::sleep(Duration::from_millis(50));
        assert!(connection.try_recv().is_none());
    }

    #[test]
    fn another_protocol_is_reported() {
        let name = name("other");
        let listener = pipe::listen(&name).unwrap();
        let connection = Connection::open(name, Box::new(|| {}));
        let mut stream = listener.accept().unwrap();
        let theirs = b"{\"protocol\":999}\n";
        std::io::Write::write_all(&mut stream, theirs).unwrap();
        let mut ours = String::new();
        std::io::BufRead::read_line(&mut std::io::BufReader::new(stream), &mut ours).unwrap();
        assert!(ours.contains("protocol"));
        assert!(matches!(wait(&connection), Update::Incompatible));
    }
}
