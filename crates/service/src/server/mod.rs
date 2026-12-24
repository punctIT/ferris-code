#[cfg(test)]
mod tests;

use std::io::{self, ErrorKind};
use std::sync::mpsc::{self, Sender};
use std::thread;

use common::connection::pipe::{Listener, ListenerExt, Stream, TryClone};
use common::connection::wire::{self, Lines};
use common::{ClientRequest, ServerEvent};

use crate::storage::log;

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
