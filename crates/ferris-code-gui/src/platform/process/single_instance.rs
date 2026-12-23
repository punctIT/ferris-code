use std::io::{Read, Write};
use std::sync::Arc;

use common::connection::pipe::{self, ListenerExt};

const WINDOW: &str = "ferris-code-window";
const SHOW: u8 = 2;
const SHOWN: u8 = 1;

pub enum Instance {
    First(Option<Listener>),
    Second,
}

pub struct Listener(pipe::Listener);

pub fn claim() -> Instance {
    if pipe::is_usual() {
        claim_as(WINDOW)
    } else {
        claim_as(&format!("{}-window", pipe::service()))
    }
}

fn claim_as(name: &str) -> Instance {
    if wake_running(name) {
        return Instance::Second;
    }
    match pipe::listen(name) {
        Ok(listener) => Instance::First(Some(Listener(listener))),
        Err(_) if wake_running(name) => Instance::Second,
        Err(_) => Instance::First(None),
    }
}

fn wake_running(name: &str) -> bool {
    crate::platform::screen::let_others_take_focus();
    let mut reply = [0];
    let mut ask = |mut stream: pipe::Stream| {
        stream.write_all(&[SHOW])?;
        stream.read_exact(&mut reply)
    };
    pipe::connect(name).and_then(&mut ask).is_ok() && reply[0] == SHOWN
}

impl Listener {
    pub fn serve(self, on_show: impl Fn() + Send + Sync + 'static) {
        let on_show = Arc::new(on_show);
        let spawned = std::thread::Builder::new()
            .name("ferris-code single instance".into())
            .spawn(move || {
                for stream in self.0.incoming().flatten() {
                    let on_show = on_show.clone();
                    std::thread::spawn(move || answer(stream, on_show.as_ref()));
                }
            });
        if let Err(err) = spawned {
            eprintln!("ferris-code: can't watch for other instances: {err}");
        }
    }
}

fn answer(mut stream: pipe::Stream, on_show: &dyn Fn()) {
    let mut wish = [0];
    if stream.read_exact(&mut wish).is_ok() && wish[0] == SHOW {
        on_show();
        let _ = stream.write_all(&[SHOWN]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::mpsc;
    use std::time::Duration;

    #[test]
    fn the_second_copy_wakes_the_first() {
        let name = format!("ferris-code-test-{}-window", std::process::id());
        let Instance::First(Some(listener)) = claim_as(&name) else {
            panic!("nobody else has this name");
        };
        let (shown, heard) = mpsc::channel();
        listener.serve(move || shown.send(()).unwrap());
        let silent = pipe::connect(&name).unwrap();
        drop(pipe::connect(&name).unwrap());
        assert!(heard.recv_timeout(Duration::from_millis(200)).is_err());
        for _ in 0..2 {
            assert!(matches!(claim_as(&name), Instance::Second));
            assert!(heard.try_recv().is_ok());
        }
        drop(silent);
    }
}
