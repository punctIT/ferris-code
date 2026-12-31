use std::io::ErrorKind;
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread;
use std::time::Duration;

use crate::client::service_process::ServiceProcess;
use crate::connection::pipe::{self, Stream, TryClone};
use crate::connection::wire::{self, Lines};
use crate::{ClientRequest, ServerEvent};

const PAUSE: Duration = Duration::from_millis(150);
const PAUSE_FOR_A_STRANGER: Duration = Duration::from_secs(1);
const STEPS_TOGETHER: Duration = Duration::from_millis(33);

pub type Waker = Box<dyn Fn(Duration) + Send>;

#[derive(Debug)]
pub enum Update {
    Event(Box<ServerEvent>),
    Lost,
    Incompatible,
}

impl Update {
    fn is_seen_within(&self) -> Duration {
        match self {
            Self::Event(event) if is_a_step(event) => STEPS_TOGETHER,
            _ => Duration::ZERO,
        }
    }
}

fn is_a_step(event: &ServerEvent) -> bool {
    matches!(
        event,
        ServerEvent::SessionCreated(_)
            | ServerEvent::SessionChanged(_)
            | ServerEvent::ActivityChanged { .. }
            | ServerEvent::DetailsChanged { .. }
            | ServerEvent::MessageStarted { .. }
            | ServerEvent::MessageChanged { .. }
            | ServerEvent::BlockAdded { .. }
            | ServerEvent::BlockUpdated { .. }
            | ServerEvent::TextDelta { .. }
            | ServerEvent::LetterWritten { .. }
            | ServerEvent::TeamTasksChanged { .. }
            | ServerEvent::ProcessUpdated { .. }
            | ServerEvent::UsageRead(_)
    )
}

type Outbox = Arc<Mutex<Option<Sender<ClientRequest>>>>;

pub struct Connection {
    outbox: Outbox,
    updates: Receiver<Update>,
    service: Option<ServiceProcess>,
}

impl Connection {
    pub fn open(pipe: String, service: Option<ServiceProcess>, wake: Waker) -> Self {
        let outbox = Outbox::default();
        let (tell, updates) = mpsc::channel();
        let link = Link {
            pipe,
            outbox: outbox.clone(),
            tell,
            wake,
            service: service.clone(),
        };
        thread::Builder::new()
            .name("ferris-code service link".into())
            .spawn(move || link.keep_alive())
            .expect("failed to start the service link");
        Self {
            outbox,
            updates,
            service,
        }
    }

    #[cfg(feature = "fake")]
    pub fn fake() -> (Self, Sender<Update>, Receiver<ClientRequest>) {
        let (tell, updates) = mpsc::channel();
        let (outbox, requests) = mpsc::channel();
        let connection = Self {
            outbox: Arc::new(Mutex::new(Some(outbox))),
            updates,
            service: None,
        };
        (connection, tell, requests)
    }

    pub fn runs_the_service(&self) -> bool {
        let service = self.service.as_ref();
        service.is_some_and(ServiceProcess::is_at_work)
    }

    pub fn close(&self) {
        if let Some(service) = &self.service {
            service.stop();
        }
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
    service: Option<ServiceProcess>,
}

impl Link {
    fn keep_alive(&self) {
        while self.attempt().is_ok() {
            thread::sleep(PAUSE);
        }
    }

    fn attempt(&self) -> Result<(), Closed> {
        let Ok(stream) = pipe::connect(&self.pipe) else {
            if let Some(service) = &self.service {
                service.keep_running();
            }
            return Ok(());
        };
        let lines = match wire::open(&stream) {
            Ok(lines) => lines,
            Err(err) if err.kind() == ErrorKind::Unsupported => {
                self.tell(Update::Incompatible)?;
                thread::sleep(PAUSE_FOR_A_STRANGER);
                return Ok(());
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
            self.tell(Update::Event(Box::new(event)))?;
        }
        Ok(())
    }

    fn tell(&self, update: Update) -> Result<(), Closed> {
        let within = update.is_seen_within();
        self.tell.send(update).map_err(|_| Closed)?;
        (self.wake)(within);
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
    use crate::connection::pipe::{Accept, Listener};
    use crate::{MessageId, SessionId};
    use std::time::Instant;

    fn name(test: &str) -> String {
        format!("ferris-code-test-{}-{test}", std::process::id())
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
        let connection = Connection::open(name, None, Box::new(|_| {}));
        for round in ["first", "second"] {
            let (mut stream, mut lines) = accept(&listener);
            wire::write(&mut stream, &hello(round)).unwrap();
            assert!(matches!(wait(&connection), Update::Event(e) if *e == hello(round)));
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
        let connection = Connection::open(name, None, Box::new(|_| {}));
        connection.send(ClientRequest::OpenSession(SessionId(1)));
        thread::sleep(Duration::from_millis(50));
        assert!(connection.try_recv().is_none());
    }

    #[test]
    fn small_steps_are_shown_together() {
        let word = ServerEvent::TextDelta {
            session: SessionId(1),
            message: MessageId(1),
            text: "a".into(),
        };
        let within = |event| Update::Event(Box::new(event)).is_seen_within();
        assert_eq!(within(word), STEPS_TOGETHER);
        assert_eq!(within(hello("a")), Duration::ZERO);
        assert_eq!(Update::Lost.is_seen_within(), Duration::ZERO);
    }

    #[test]
    fn another_protocol_is_reported() {
        let name = name("other");
        let listener = pipe::listen(&name).unwrap();
        let connection = Connection::open(name, None, Box::new(|_| {}));
        let mut stream = listener.accept().unwrap();
        let theirs = b"{\"protocol\":999}\n";
        std::io::Write::write_all(&mut stream, theirs).unwrap();
        let mut ours = String::new();
        std::io::BufRead::read_line(&mut std::io::BufReader::new(stream), &mut ours).unwrap();
        assert!(ours.contains("protocol"));
        assert!(matches!(wait(&connection), Update::Incompatible));
    }
}
