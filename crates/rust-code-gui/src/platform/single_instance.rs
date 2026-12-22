use std::io::{Read, Write};
use std::net::{Ipv4Addr, SocketAddr, TcpListener, TcpStream};
use std::time::Duration;

const PORT: u16 = 47_861;
const HELLO: &[u8] = b"rust-code show\n";
const REPLY: &[u8] = b"ok\n";
const WAIT: Duration = Duration::from_millis(600);

pub enum Instance {
    First(Option<Listener>),
    Second,
}

pub struct Listener(TcpListener);

fn addr() -> SocketAddr {
    SocketAddr::from((Ipv4Addr::LOCALHOST, PORT))
}

pub fn claim() -> Instance {
    if wake_running() {
        return Instance::Second;
    }
    match TcpListener::bind(addr()) {
        Ok(listener) => Instance::First(Some(Listener(listener))),
        Err(_) if wake_running() => Instance::Second,
        Err(_) => Instance::First(None),
    }
}

fn wake_running() -> bool {
    crate::platform::let_others_take_focus();
    let Ok(mut stream) = TcpStream::connect_timeout(&addr(), WAIT) else {
        return false;
    };
    if stream.set_read_timeout(Some(WAIT)).is_err() || stream.write_all(HELLO).is_err() {
        return false;
    }
    let mut reply = [0u8; REPLY.len()];
    stream.read_exact(&mut reply).is_ok() && reply == REPLY
}

impl Listener {
    pub fn serve(self, on_show: impl Fn() + Send + 'static) {
        let spawned = std::thread::Builder::new()
            .name("rust-code single instance".into())
            .spawn(move || {
                for stream in self.0.incoming().flatten() {
                    if answer(stream) {
                        on_show();
                    }
                }
            });
        if let Err(err) = spawned {
            eprintln!("rust-code: can't watch for other instances: {err}");
        }
    }
}

fn answer(mut stream: TcpStream) -> bool {
    if stream.set_read_timeout(Some(WAIT)).is_err() {
        return false;
    }
    let mut hello = [0u8; HELLO.len()];
    stream.read_exact(&mut hello).is_ok() && hello == HELLO && stream.write_all(REPLY).is_ok()
}
