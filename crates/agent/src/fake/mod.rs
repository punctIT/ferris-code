mod folder;
pub mod mcp;
mod picture;
#[cfg(any(target_os = "windows", target_os = "linux"))]
mod plan;
mod reply;
mod site;

use std::collections::VecDeque;
use std::io::{self, BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread;
use std::time::Duration;

pub use folder::TestFolder;
pub use picture::picture;
#[cfg(any(target_os = "windows", target_os = "linux"))]
pub use plan::{EMAIL, FakePlan};
pub use reply::Reply;
pub use site::FakeSite;

#[derive(Debug, Clone)]
pub struct Asked {
    pub path: String,
    pub body: String,
    headers: Vec<(String, String)>,
}

impl Asked {
    pub fn header(&self, name: &str) -> Option<&str> {
        let found = self.headers.iter().find(|(n, _)| n == name);
        found.map(|(_, value)| value.as_str())
    }
}

#[derive(Default)]
struct Shared {
    replies: Mutex<VecDeque<Reply>>,
    for_some: Mutex<Vec<(String, Reply)>>,
    models: Mutex<Option<Reply>>,
    asked: Mutex<Vec<Asked>>,
    hung_up: AtomicUsize,
    closed: AtomicBool,
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

pub struct FakeModel {
    port: u16,
    shared: Arc<Shared>,
}

impl FakeModel {
    pub fn start(replies: Vec<Reply>) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").expect("a free port");
        let port = listener.local_addr().expect("an address").port();
        let shared = Arc::new(Shared {
            replies: Mutex::new(replies.into()),
            ..Default::default()
        });
        let state = shared.clone();
        thread::spawn(move || {
            for stream in listener.incoming().flatten() {
                if state.closed.load(Ordering::SeqCst) {
                    break;
                }
                let state = state.clone();
                thread::spawn(move || serve(&stream, &state));
            }
        });
        Self { port, shared }
    }

    pub fn url(&self) -> String {
        format!("http://127.0.0.1:{}/v1", self.port)
    }

    pub fn address(&self) -> String {
        format!("http://127.0.0.1:{}", self.port)
    }

    pub fn reply(&self, reply: Reply) {
        lock(&self.shared.replies).push_back(reply);
    }

    pub fn reply_to(&self, words: &str, reply: Reply) {
        lock(&self.shared.for_some).push((words.into(), reply));
    }

    pub fn set_models(&self, reply: Reply) {
        *lock(&self.shared.models) = Some(reply);
    }

    pub fn offer(&self, ids: &[&str]) {
        let list: Vec<_> = ids
            .iter()
            .map(|id| serde_json::json!({ "id": id, "active": true, "context_window": 131_072 }))
            .collect();
        let body = serde_json::json!({ "object": "list", "data": list });
        self.set_models(Reply::status(200, &body.to_string()));
    }

    pub fn requests(&self) -> Vec<Asked> {
        lock(&self.shared.asked).clone()
    }

    pub fn hung_up(&self) -> usize {
        self.shared.hung_up.load(Ordering::SeqCst)
    }

    pub fn close(&self) -> u16 {
        self.shared.closed.store(true, Ordering::SeqCst);
        let _ = TcpStream::connect(("127.0.0.1", self.port));
        while TcpStream::connect(("127.0.0.1", self.port)).is_ok() {
            thread::sleep(Duration::from_millis(2));
        }
        self.port
    }
}

fn serve(stream: &TcpStream, shared: &Shared) {
    let Ok(asked) = read(stream) else {
        return;
    };
    let reply = if asked
        .path
        .split('?')
        .next()
        .is_some_and(|p| p.ends_with("/models"))
    {
        lock(&shared.models).clone()
    } else {
        let mut for_some = lock(&shared.for_some);
        let wanted = for_some
            .iter()
            .position(|(words, _)| asked.body.contains(words));
        lock(&shared.asked).push(asked);
        match wanted {
            Some(place) => Some(for_some.remove(place).1),
            None => lock(&shared.replies).pop_front(),
        }
    };
    let reply = reply.unwrap_or_else(|| Reply::status(500, ""));
    if answer(stream, &reply).is_err() {
        shared.hung_up.fetch_add(1, Ordering::SeqCst);
    }
}

fn next_line(reader: &mut impl BufRead, line: &mut String) -> io::Result<()> {
    line.clear();
    match reader.read_line(line)? {
        0 => Err(io::ErrorKind::UnexpectedEof.into()),
        _ => Ok(()),
    }
}

fn read(stream: &TcpStream) -> io::Result<Asked> {
    let mut reader = BufReader::new(stream);
    let mut line = String::new();
    next_line(&mut reader, &mut line)?;
    let path = line.split(' ').nth(1).unwrap_or_default().to_owned();
    let mut headers = Vec::new();
    loop {
        next_line(&mut reader, &mut line)?;
        if line.trim().is_empty() {
            break;
        }
        if let Some((name, value)) = line.split_once(':') {
            headers.push((name.to_lowercase(), value.trim().to_owned()));
        }
    }
    let mut asked = Asked {
        path,
        body: String::new(),
        headers,
    };
    let length = asked.header("content-length");
    let mut body = vec![0; length.and_then(|n| n.parse().ok()).unwrap_or(0)];
    reader.read_exact(&mut body)?;
    asked.body = String::from_utf8_lossy(&body).into_owned();
    Ok(asked)
}

fn answer(mut stream: &TcpStream, reply: &Reply) -> io::Result<()> {
    let mut head = format!("HTTP/1.1 {} Reply\r\nconnection: close\r\n", reply.status);
    for header in &reply.headers {
        head += &format!("{header}\r\n");
    }
    write!(stream, "{head}\r\n")?;
    for piece in &reply.pieces {
        stream.write_all(piece.as_bytes())?;
        stream.flush()?;
        thread::sleep(reply.pause);
    }
    Ok(())
}
