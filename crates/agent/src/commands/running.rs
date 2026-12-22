use std::io::{self, PipeReader, Read};
use std::path::Path;
use std::process::{Child, ExitStatus, Stdio};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use common::ProcessStatus;
use tokio::sync::watch;

use crate::commands::family::Family;
use crate::commands::shell;
use crate::commands::transcript::Transcript;

const LAST_WORDS: Duration = Duration::from_secs(1);
const STACK: usize = 128 * 1024;

#[derive(Clone)]
pub struct Running(Arc<Shared>);

struct Shared {
    started: Instant,
    state: Mutex<State>,
    news: watch::Sender<u64>,
}

struct State {
    transcript: Transcript,
    family: Option<Family>,
    stopped: bool,
    status: ProcessStatus,
    took: Option<Duration>,
}

impl Running {
    pub fn start(text: &str, folder: &Path) -> io::Result<Self> {
        let (reader, writer) = io::pipe()?;
        let mut command = shell::command(text, folder);
        command
            .stdin(Stdio::null())
            .stdout(writer.try_clone()?)
            .stderr(writer);
        let started = Instant::now();
        let mut child = command.spawn()?;
        drop(command);
        let family = Family::of(&child).inspect_err(|_| {
            let _ = child.kill();
        })?;
        let running = Self(Arc::new(Shared {
            started,
            state: Mutex::new(State {
                transcript: Transcript::default(),
                family: Some(family),
                stopped: false,
                status: ProcessStatus::Running,
                took: None,
            }),
            news: watch::Sender::new(0),
        }));
        let listener = running.clone();
        let listening = spawn("command output", move || listener.listen(reader));
        let waiter = running.clone();
        let waiting = listening.and_then(|listening| {
            spawn("command end", move || waiter.wait(&mut child, &listening))
        });
        if let Err(err) = waiting {
            running.stop();
            return Err(err);
        }
        Ok(running)
    }

    fn state(&self) -> MutexGuard<'_, State> {
        self.0.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn tell(&self) {
        self.0.news.send_modify(|news| *news += 1);
    }

    fn listen(&self, mut reader: PipeReader) {
        let mut bytes = [0; 8 * 1024];
        while let Ok(size) = reader.read(&mut bytes)
            && size > 0
        {
            self.state().transcript.add(&bytes[..size]);
            self.tell();
        }
    }

    fn wait(&self, child: &mut Child, listening: &JoinHandle<()>) {
        let status = child.wait();
        let family = self.state().family.take();
        drop(family);
        let end = Instant::now() + LAST_WORDS;
        while !listening.is_finished() && Instant::now() < end {
            thread::sleep(Duration::from_millis(5));
        }
        let mut state = self.state();
        state.took = Some(self.0.started.elapsed());
        state.status = if state.stopped {
            ProcessStatus::Stopped
        } else {
            ProcessStatus::Exited(status.as_ref().map_or(-1, code))
        };
        drop(state);
        self.tell();
    }

    pub fn stop(&self) {
        let mut state = self.state();
        if state.status.is_running() {
            state.stopped = true;
            let family = state.family.take();
            drop(state);
            drop(family);
        }
    }

    pub fn status(&self) -> ProcessStatus {
        self.state().status
    }

    pub fn elapsed(&self) -> Duration {
        let took = self.state().took;
        took.unwrap_or_else(|| self.0.started.elapsed())
    }

    pub fn last_lines(&self, most: usize) -> Vec<String> {
        self.state().transcript.last_lines(most)
    }

    pub fn shortened(&self, most_bytes: usize) -> String {
        self.state().transcript.shortened(most_bytes)
    }

    pub fn news(&self) -> watch::Receiver<u64> {
        self.0.news.subscribe()
    }

    pub async fn ended(&self) {
        let mut news = self.news();
        while self.status().is_running() {
            let _ = news.changed().await;
        }
    }
}

fn spawn(name: &str, work: impl FnOnce() + Send + 'static) -> io::Result<JoinHandle<()>> {
    let thread = thread::Builder::new().name(name.into()).stack_size(STACK);
    thread.spawn(work)
}

#[cfg(windows)]
fn code(status: &ExitStatus) -> i32 {
    status.code().unwrap_or(-1)
}

#[cfg(unix)]
fn code(status: &ExitStatus) -> i32 {
    use std::os::unix::process::ExitStatusExt;

    let signal = status.signal().map_or(-1, |signal| 128 + signal);
    status.code().unwrap_or(signal)
}
