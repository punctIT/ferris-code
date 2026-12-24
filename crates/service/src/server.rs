use std::io::{self, ErrorKind};
use std::sync::mpsc::{self, Sender};
use std::thread;

use common::connection::pipe::{Listener, ListenerExt, Stream, TryClone};
use common::connection::wire::{self, Lines};
use common::{ClientRequest, ServerEvent};

use crate::log;

pub type ClientId = u64;

pub enum Input {
    Joined(ClientId, Sender<ServerEvent>),
    Asked(ClientId, ClientRequest),
    Left(ClientId),
    Quit,
}

pub fn serve(listener: &Listener, inputs: &Sender<Input>) {
    for (id, stream) in (1..).zip(listener.incoming()) {
        let inputs = inputs.clone();
        match stream {
            Ok(stream) => {
                thread::spawn(move || attend(id, stream, &inputs));
            }
            Err(err) => log::line(&format!("A connection failed: {err}")),
        }
    }
}

fn attend(id: ClientId, stream: Stream, inputs: &Sender<Input>) {
    let Ok(lines) = wire::open(&stream) else {
        log::line(&format!(
            "app {id} turned away: it isn't a matching ferris-code"
        ));
        return;
    };
    log::line(&format!("app {id} connected"));
    let end = talk(id, &stream, lines, inputs);
    let _ = inputs.send(Input::Left(id));
    match end.kind() {
        ErrorKind::InvalidData => log::line(&format!("app {id} sent something it should not")),
        _ => log::line(&format!("app {id} disconnected")),
    }
}

fn talk(
    id: ClientId,
    stream: &Stream,
    mut lines: Lines<Stream>,
    inputs: &Sender<Input>,
) -> io::Error {
    let mut out = match stream.try_clone() {
        Ok(out) => out,
        Err(err) => return err,
    };
    let (events, outbox) = mpsc::channel();
    thread::spawn(move || {
        for event in outbox {
            if wire::write(&mut out, &event).is_err() {
                break;
            }
        }
    });
    let _ = inputs.send(Input::Joined(id, events));
    loop {
        match lines.read::<ClientRequest>() {
            Ok(request) => {
                if !matches!(request, ClientRequest::ReadUsage) {
                    log::line(&format!("app {id} asks: {}", log::describe(&request)));
                }
                let _ = inputs.send(Input::Asked(id, request));
            }
            Err(err) => return err,
        }
    }
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::io::{Read, Write};
    use std::sync::Arc;
    use std::time::Duration;

    use agent::fake::TestFolder;
    use agent::turn::Pace;
    use common::connection::pipe;
    use common::{Activity, FolderAccess, FolderInfo, SessionKind, Welcome, Workspace};

    use super::*;
    use crate::sessions::{self, Setup};
    use crate::storage::MemoryKeys;

    struct App {
        stream: Stream,
        lines: Lines<Stream>,
        welcome: Welcome,
    }

    impl App {
        fn connect(name: &str) -> Self {
            let stream = pipe::connect(name).unwrap();
            let mut lines = wire::open(&stream).unwrap();
            let ServerEvent::Welcome(welcome) = lines.read().unwrap() else {
                panic!("the first event is the welcome");
            };
            Self {
                stream,
                lines,
                welcome,
            }
        }

        fn ask(&mut self, request: &ClientRequest) {
            wire::write(&mut self.stream, request).unwrap();
        }

        fn wait_for<T>(&mut self, found: impl Fn(ServerEvent) -> Option<T>) -> T {
            loop {
                if let Some(found) = found(self.lines.read().unwrap()) {
                    return found;
                }
            }
        }

        fn new_session(&mut self, title: &str) -> common::SessionId {
            self.ask(&ClientRequest::NewSession {
                kind: SessionKind::Chat,
                workspace: None,
                title: title.into(),
            });
            self.wait_for(|event| match event {
                ServerEvent::SessionCreated(summary) => Some(summary.id),
                _ => None,
            })
        }
    }

    struct Service {
        folder: TestFolder,
        name: String,
        inputs: Sender<Input>,
        work: Option<thread::JoinHandle<()>>,
    }

    impl Service {
        fn start(test: &str) -> Self {
            let folder = TestFolder::new(&format!("server-{test}"));
            let name = format!("ferris-code-test-{}-{test}", std::process::id());
            let listener = pipe::listen(&name).unwrap();
            let (inputs, queue) = mpsc::channel();
            let setup = Setup {
                folder: Some(folder.path().join("data")),
                home: None,
                keys: Arc::new(MemoryKeys::default()),
                pace: Pace(Duration::from_millis(4)),
            };
            let work = thread::spawn(move || sessions::run(queue, setup).unwrap());
            let asked = inputs.clone();
            thread::spawn(move || serve(&listener, &asked));
            Self {
                folder,
                name,
                inputs,
                work: Some(work),
            }
        }

        fn app(&self) -> App {
            App::connect(&self.name)
        }
    }

    impl Drop for Service {
        fn drop(&mut self) {
            let _ = self.inputs.send(Input::Quit);
            let _ = self.work.take().map(thread::JoinHandle::join);
        }
    }

    #[test]
    fn everything_the_app_shows_arrives_with_the_welcome() {
        let service = Service::start("welcome");
        let session = service.app().new_session("Hi");
        let welcome = service.app().welcome;
        assert_eq!(welcome.sessions.len(), 1);
        assert_eq!(welcome.sessions[0].id, session);
        assert!(!welcome.providers.is_empty());
        for provider in &welcome.providers {
            assert!(!provider.name.is_empty() && !provider.default_url.is_empty());
        }
    }

    #[test]
    fn only_the_app_that_asked_opens_the_new_session() {
        let service = Service::start("two-apps");
        let (mut app, mut other) = (service.app(), service.app());
        let session = app.new_session("Hi");
        let seen = other.wait_for(|event| match event {
            ServerEvent::Sessions(list) => Some(list),
            ServerEvent::SessionCreated(_) => panic!("the other app didn't ask"),
            _ => None,
        });
        assert_eq!((seen[0].id, seen[0].activity), (session, Activity::Idle));
    }

    fn answer(app: &mut App, request: &ClientRequest) -> FolderInfo {
        app.ask(request);
        app.wait_for(|event| match event {
            ServerEvent::FolderRead(info) => Some(info),
            _ => None,
        })
    }

    #[test]
    fn a_folder_is_read_only_after_it_is_trusted() {
        let service = Service::start("folders");
        let project = service.folder.path().join("project");
        fs::create_dir_all(project.join(".git/refs/heads")).unwrap();
        fs::write(project.join(".git/HEAD"), "ref: refs/heads/main\n").unwrap();
        fs::write(project.join(".git/refs/heads/menus"), "1").unwrap();
        let path = project.to_string_lossy().into_owned();
        let mut app = service.app();
        let read = ClientRequest::ReadFolder(path.clone());
        let before = answer(&mut app, &read);
        assert_eq!(before.access, FolderAccess::Untrusted);
        assert_eq!(before.repository, None);

        let session = ClientRequest::NewSession {
            kind: SessionKind::Code,
            workspace: Some(Workspace {
                folder: path.clone(),
                branch: None,
            }),
            title: "Hi".into(),
        };
        app.ask(&session);
        app.wait_for(|event| match event {
            ServerEvent::Error { message, .. } => message.contains("trust").then_some(()),
            ServerEvent::SessionCreated(_) => panic!("nobody trusted this folder"),
            _ => None,
        });

        let trusted = answer(&mut app, &ClientRequest::TrustFolder(path));
        assert_eq!(trusted.access, FolderAccess::Trusted);
        let repository = trusted.repository.unwrap();
        assert_eq!(repository.branch.as_deref(), Some("main"));
        assert_eq!(repository.branches, ["main", "menus"]);
        app.ask(&session);
        app.wait_for(|event| matches!(event, ServerEvent::SessionCreated(_)).then_some(()));

        let gone = service.folder.path().join("gone");
        let gone = ClientRequest::ReadFolder(gone.to_string_lossy().into_owned());
        assert_eq!(answer(&mut app, &gone).access, FolderAccess::Missing);
    }

    #[test]
    fn strangers_are_turned_away() {
        let service = Service::start("strangers");
        let mut stranger = pipe::connect(&service.name).unwrap();
        stranger.write_all(b"hello?\n").unwrap();
        let mut answer = String::new();
        let _ = stranger.read_to_string(&mut answer);
        assert!(answer.lines().count() <= 1);
        assert!(!answer.contains("Welcome"));
    }
}
