use std::io::{Read, Write};

use common::connection::pipe::{self, ListenerExt};

const WINDOW: &str = "rust-code-window";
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
    crate::platform::let_others_take_focus();
    let mut reply = [0];
    pipe::connect(name).is_ok_and(|mut stream| stream.read_exact(&mut reply).is_ok())
        && reply[0] == SHOWN
}

impl Listener {
    pub fn serve(self, on_show: impl Fn() + Send + 'static) {
        let spawned = std::thread::Builder::new()
            .name("rust-code single instance".into())
            .spawn(move || {
                for mut stream in self.0.incoming().flatten() {
                    on_show();
                    let _ = stream.write_all(&[SHOWN]);
                }
            });
        if let Err(err) = spawned {
            eprintln!("rust-code: can't watch for other instances: {err}");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::mpsc;

    #[test]
    fn the_second_copy_wakes_the_first() {
        let name = format!("rust-code-test-{}-window", std::process::id());
        let Instance::First(Some(listener)) = claim_as(&name) else {
            panic!("nobody else has this name");
        };
        let (shown, heard) = mpsc::channel();
        listener.serve(move || shown.send(()).unwrap());
        for _ in 0..2 {
            assert!(matches!(claim_as(&name), Instance::Second));
            assert!(heard.try_recv().is_ok());
        }
    }
}
