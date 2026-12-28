mod find_program;

use std::collections::{BTreeMap, HashMap, VecDeque};
use std::io::{self, BufRead, BufReader, Read, Write};
use std::path::Path;
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread;
use std::time::{Duration, Instant};

use sandbox::Family;
use serde_json::Value;
use tokio::sync::{Notify, oneshot, watch};
use tokio::time::timeout;

use crate::mcp::connection::messages::{self, Heard, TOOLS_CHANGED};
use crate::mcp::transport::{Problem, Question};
use crate::project::commands::quietly;
use crate::provider::Key;

const LONGEST_MESSAGE: u64 = 16 * 1024 * 1024;
const LONGEST_WORDS: u64 = 4 * 1024;
const MOST_WORDS: usize = 30;
const TIME_TO_END: Duration = Duration::from_secs(2);
const LAST_WORDS: Duration = Duration::from_millis(300);
const STACK: usize = 256 * 1024;

type Told = Result<Value, Problem>;

pub struct Program(Arc<Shared>);

struct Shared {
    ids: AtomicU64,
    waiting: Mutex<HashMap<u64, oneshot::Sender<Told>>>,
    out: Mutex<Option<Sender<Value>>>,
    family: Mutex<Option<Family>>,
    words: Mutex<VecDeque<String>>,
    closed: watch::Sender<bool>,
    tools_changed: Arc<Notify>,
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

impl Program {
    pub fn start(
        command: &str,
        args: &[String],
        env: &BTreeMap<String, Key>,
        folder: Option<&Path>,
    ) -> Result<Self, Problem> {
        let program = find_program::find(command, folder).ok_or_else(|| {
            Problem::Other(format!("{command} isn't installed on this computer."))
        })?;
        let mut command = quietly(&program);
        command
            .args(args)
            .envs(env.iter().map(|(name, value)| (name, value.reveal())))
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        if let Some(folder) = folder {
            command.current_dir(folder);
        }
        run(command).map_err(|err| Problem::Other(format!("It can't be started: {err}.")))
    }

    pub async fn ask(&self, question: Question<'_>) -> Told {
        let shared = &self.0;
        let id = shared.ids.fetch_add(1, Ordering::Relaxed);
        let (tell, told) = oneshot::channel();
        lock(&shared.waiting).insert(id, tell);
        let _waiting = Waiting { shared, id };
        if *shared.closed.borrow() {
            return Err(shared.end());
        }
        shared.send(messages::request(id, question.method, &question.params));
        match timeout(question.longest, told).await {
            Ok(Ok(told)) => told,
            Ok(Err(_)) => Err(shared.end()),
            Err(_) => Err(Problem::NoAnswer(question.longest)),
        }
    }

    pub fn tell(&self, method: &str) {
        self.0.send(messages::notice(method, &Value::Null));
    }

    pub fn tools_changed(&self) -> Arc<Notify> {
        self.0.tools_changed.clone()
    }

    pub fn closed(&self) -> watch::Receiver<bool> {
        self.0.closed.subscribe()
    }
}

impl Drop for Program {
    fn drop(&mut self) {
        let shared = self.0.clone();
        lock(&shared.out).take();
        let ending = thread::Builder::new().stack_size(STACK).spawn(move || {
            let end = Instant::now() + TIME_TO_END;
            while !*shared.closed.borrow() && Instant::now() < end {
                thread::sleep(Duration::from_millis(20));
            }
            lock(&shared.family).take();
        });
        if ending.is_err() {
            lock(&self.0.family).take();
        }
    }
}

struct Waiting<'a> {
    shared: &'a Shared,
    id: u64,
}

impl Drop for Waiting<'_> {
    fn drop(&mut self) {
        if lock(&self.shared.waiting).remove(&self.id).is_some() {
            self.shared.send(messages::cancelled(self.id));
        }
    }
}

impl Shared {
    fn send(&self, message: Value) {
        if let Some(out) = &*lock(&self.out) {
            let _ = out.send(message);
        }
    }

    fn end(&self) -> Problem {
        Problem::Closed(lock(&self.words).iter().cloned().collect())
    }

    fn hear(&self, line: &[u8]) {
        for heard in Heard::all(line) {
            match heard {
                Heard::Answer { id, result } => {
                    let waiting = id.and_then(|id| lock(&self.waiting).remove(&id));
                    if let Some(waiting) = waiting {
                        let _ = waiting.send(result.map_err(Problem::Refused));
                    }
                }
                Heard::Request { id, method } => self.send(messages::reply(&id, &method)),
                Heard::Notice { method } if method == TOOLS_CHANGED => {
                    self.tools_changed.notify_one();
                }
                Heard::Notice { .. } => {}
            }
        }
    }

    fn listen(&self, out: ChildStdout) {
        let mut out = BufReader::new(out);
        let mut line = Vec::new();
        while let Ok(size) = out
            .by_ref()
            .take(LONGEST_MESSAGE)
            .read_until(b'\n', &mut line)
            && size > 0
        {
            self.hear(&line);
            line.clear();
        }
    }

    fn note(&self, err: impl Read) {
        let mut err = BufReader::new(err);
        let mut line = Vec::new();
        while let Ok(size) = err
            .by_ref()
            .take(LONGEST_WORDS)
            .read_until(b'\n', &mut line)
            && size > 0
        {
            let text = String::from_utf8_lossy(&line).trim_end().to_owned();
            line.clear();
            if text.trim().is_empty() {
                continue;
            }
            let mut words = lock(&self.words);
            if words.len() == MOST_WORDS {
                words.pop_front();
            }
            words.push_back(text);
        }
    }

    fn over(&self) {
        lock(&self.out).take();
        self.closed.send_replace(true);
        let waiting: Vec<_> = lock(&self.waiting).drain().collect();
        for (_, waiting) in waiting {
            let _ = waiting.send(Err(self.end()));
        }
    }
}

fn run(mut command: Command) -> io::Result<Program> {
    let mut child = command.spawn()?;
    let family = Family::of(&child).inspect_err(|_| {
        let _ = child.kill();
    })?;
    let missing = || io::Error::from(io::ErrorKind::BrokenPipe);
    let input = child.stdin.take().ok_or_else(missing)?;
    let output = child.stdout.take().ok_or_else(missing)?;
    let errors = child.stderr.take().ok_or_else(missing)?;
    let (out, messages) = mpsc::channel();
    let shared = Arc::new(Shared {
        ids: AtomicU64::new(1),
        waiting: Mutex::default(),
        out: Mutex::new(Some(out)),
        family: Mutex::new(Some(family)),
        words: Mutex::default(),
        closed: watch::Sender::new(false),
        tools_changed: Arc::default(),
    });
    let program = Program(shared.clone());
    let thread = |name: &str| thread::Builder::new().name(name.into()).stack_size(STACK);
    thread("mcp input").spawn(move || write(input, &messages))?;
    let listener = shared.clone();
    let noting = thread("mcp errors").spawn(move || listener.note(errors))?;
    thread("mcp output").spawn(move || {
        shared.listen(output);
        let end = Instant::now() + LAST_WORDS;
        while !noting.is_finished() && Instant::now() < end {
            thread::sleep(Duration::from_millis(5));
        }
        shared.over();
        finish(&shared, &mut child);
    })?;
    Ok(program)
}

fn finish(shared: &Shared, child: &mut Child) {
    let end = Instant::now() + TIME_TO_END;
    while matches!(child.try_wait(), Ok(None)) && Instant::now() < end {
        thread::sleep(Duration::from_millis(20));
    }
    lock(&shared.family).take();
    let _ = child.wait();
}

fn write(mut input: ChildStdin, messages: &Receiver<Value>) {
    for message in messages {
        let mut line = message.to_string();
        line.push('\n');
        if input.write_all(line.as_bytes()).is_err() || input.flush().is_err() {
            break;
        }
    }
}
