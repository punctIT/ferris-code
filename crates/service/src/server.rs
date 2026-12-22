use std::io::{self, ErrorKind};
use std::sync::mpsc::{self, Sender};
use std::thread;

use common::ClientRequest;
use common::pipe::{Listener, ListenerExt, Stream, TryClone};
use common::wire::{self, Lines};

use crate::log;
use crate::mock::{self, ClientId, Input};

pub fn serve(listener: &Listener) {
    let (inputs, queue) = mpsc::channel();
    thread::spawn(move || mock::run(&queue));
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
            "app {id} turned away: it isn't a matching rust-code"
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
                log::line(&format!("app {id} asks: {}", log::describe(&request)));
                let _ = inputs.send(Input::Asked(id, request));
            }
            Err(err) => return err,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use common::{
        Activity, Block, FolderInfo, PermissionMode, Role, ServerEvent, SessionKind, Welcome, pipe,
    };

    struct App {
        stream: Stream,
        lines: Lines<Stream>,
        welcome: Welcome,
    }

    impl App {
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
    }

    fn listen(test: &str) -> (Listener, String) {
        let name = format!("rust-code-test-{}-{test}", std::process::id());
        (pipe::listen(&name).unwrap(), name)
    }

    fn start(test: &str) -> impl Fn() -> App {
        let (listener, name) = listen(test);
        thread::spawn(move || serve(&listener));
        move || {
            let stream = pipe::connect(&name).unwrap();
            let mut lines = wire::open(&stream).unwrap();
            let ServerEvent::Welcome(welcome) = lines.read().unwrap() else {
                panic!("the first event is the welcome");
            };
            App {
                stream,
                lines,
                welcome,
            }
        }
    }

    #[test]
    fn everything_the_app_shows_arrives_with_the_welcome() {
        let app = start("welcome")();
        let w = &app.welcome;
        assert!(!w.sessions.is_empty() && !w.providers.is_empty());
        assert!(w.models.iter().any(|m| m.id == w.default_model));
        for model in &w.models {
            assert!(w.providers.iter().any(|p| p.kind == model.provider));
        }
        for provider in &w.providers {
            assert!(!provider.name.is_empty() && !provider.default_url.is_empty());
        }
    }

    #[test]
    fn a_new_session_gets_an_answer_and_the_other_app_sees_it() {
        let connect = start("two-apps");
        let (mut app, mut other) = (connect(), connect());
        app.ask(&ClientRequest::NewSession {
            kind: SessionKind::Chat,
            workspace: None,
            title: "Hi".into(),
        });
        let session = app.wait_for(|event| match event {
            ServerEvent::SessionCreated(s) => Some(s.id),
            _ => None,
        });
        let seen = other.wait_for(|event| match event {
            ServerEvent::Sessions(list) => Some(list),
            ServerEvent::SessionCreated(_) => panic!("only the app that asked opens it"),
            _ => None,
        });
        assert_eq!(seen[0].id, session);

        app.ask(&ClientRequest::SendPrompt {
            session,
            text: "Hello there".into(),
            model: app.welcome.default_model.clone(),
            mode: PermissionMode::default(),
        });
        let asked = app.wait_for(|event| match event {
            ServerEvent::MessageStarted { message, .. } if message.role == Role::User => {
                Some(message.blocks)
            }
            _ => None,
        });
        assert_eq!(asked, [Block::Text("Hello there".into())]);
        app.wait_for(|event| matches!(event, ServerEvent::TextDelta { .. }).then_some(()));
        app.ask(&ClientRequest::Interrupt(session));
        app.wait_for(|event| match event {
            ServerEvent::ActivityChanged { activity, .. } => {
                (activity == Activity::Idle).then_some(())
            }
            _ => None,
        });
    }

    #[test]
    fn folders_come_with_their_branches() {
        let mut app = start("folders")();
        let mut read = |path: &str| -> FolderInfo {
            app.ask(&ClientRequest::ReadFolder(path.into()));
            app.wait_for(|event| match event {
                ServerEvent::FolderRead(info) => Some(info),
                _ => None,
            })
        };
        let sample = read("~/projects/rust-code").repository.unwrap();
        assert!(sample.branches.contains(&sample.branch.unwrap()));
        assert_eq!(read("~/nowhere").repository, None);
    }

    #[test]
    fn strangers_are_turned_away() {
        use std::io::{Read, Write};
        let (listener, name) = listen("strangers");
        thread::spawn(move || serve(&listener));
        let mut stranger = pipe::connect(&name).unwrap();
        stranger.write_all(b"hello?\n").unwrap();
        let mut answer = String::new();
        let _ = stranger.read_to_string(&mut answer);
        assert!(answer.lines().count() <= 1);
        assert!(!answer.contains("Welcome"));
    }
}
