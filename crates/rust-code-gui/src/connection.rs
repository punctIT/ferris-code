use std::io::{self, ErrorKind};
use std::net::{Shutdown, SocketAddr, TcpStream};
use std::sync::mpsc::{self, Receiver, SendError, Sender};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread;
use std::time::Duration;

use common::wire::{self, Lines, PROTOCOL};
use common::{ClientRequest, ServerEvent};

const PATIENCE: Duration = Duration::from_millis(400);
const GREETING_WAIT: Duration = Duration::from_secs(3);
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
    pub fn open(address: SocketAddr, wake: Waker) -> Self {
        let outbox = Outbox::default();
        let (tell, updates) = mpsc::channel();
        let link = Link {
            address,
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

struct Link {
    address: SocketAddr,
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

    fn attempt(&self) -> Result<(), SendError<Update>> {
        let Ok(stream) = TcpStream::connect_timeout(&self.address, PATIENCE) else {
            return Ok(());
        };
        let lines = match greet(&stream) {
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
        let _ = stream.shutdown(Shutdown::Both);
        told?;
        self.tell(Update::Lost)
    }

    fn listen(&self, mut lines: Lines<TcpStream>) -> Result<(), SendError<Update>> {
        while let Ok(event) = lines.read() {
            self.tell(Update::Event(event))?;
        }
        Ok(())
    }

    fn tell(&self, update: Update) -> Result<(), SendError<Update>> {
        self.tell.send(update)?;
        (self.wake)();
        Ok(())
    }

    fn set_outbox(&self, outbox: Option<Sender<ClientRequest>>) {
        *self.outbox.lock().unwrap_or_else(PoisonError::into_inner) = outbox;
    }
}

fn greet(stream: &TcpStream) -> io::Result<Lines<TcpStream>> {
    stream.set_nodelay(true)?;
    stream.set_read_timeout(Some(GREETING_WAIT))?;
    let mut lines = Lines::new(stream.try_clone()?);
    if wire::greet(stream, &mut lines)?.protocol != PROTOCOL {
        return Err(ErrorKind::Unsupported.into());
    }
    stream.set_read_timeout(None)?;
    Ok(lines)
}

fn writer(mut out: TcpStream) -> Sender<ClientRequest> {
    let (outbox, requests) = mpsc::channel::<ClientRequest>();
    thread::spawn(move || {
        for request in requests {
            if wire::write(&mut out, &request).is_err() {
                let _ = out.shutdown(Shutdown::Both);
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
    use std::net::TcpListener;
    use std::time::Instant;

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

    fn accept(listener: &TcpListener) -> (TcpStream, Lines<TcpStream>) {
        let (stream, _) = listener.accept().unwrap();
        let lines = greet(&stream).unwrap();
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
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        let connection = Connection::open(address, Box::new(|| {}));
        for round in ["first", "second"] {
            let (mut stream, mut lines) = accept(&listener);
            wire::write(&mut stream, &hello(round)).unwrap();
            assert!(matches!(wait(&connection), Update::Event(e) if e == hello(round)));
            connection.send(ClientRequest::OpenSession(SessionId(4)));
            let asked: ClientRequest = lines.read().unwrap();
            assert_eq!(asked, ClientRequest::OpenSession(SessionId(4)));
            stream.shutdown(Shutdown::Both).unwrap();
            assert!(matches!(wait(&connection), Update::Lost));
        }
    }

    #[test]
    fn requests_without_a_service_go_nowhere() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        drop(listener);
        let connection = Connection::open(address, Box::new(|| {}));
        connection.send(ClientRequest::OpenSession(SessionId(1)));
        thread::sleep(Duration::from_millis(50));
        assert!(connection.try_recv().is_none());
    }

    #[test]
    fn another_protocol_is_reported() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        let connection = Connection::open(address, Box::new(|| {}));
        let (mut stream, _) = listener.accept().unwrap();
        let other = b"{\"name\":\"rust-code\",\"protocol\":999}\n";
        io::Write::write_all(&mut stream, other).unwrap();
        assert!(matches!(wait(&connection), Update::Incompatible));
    }
}
