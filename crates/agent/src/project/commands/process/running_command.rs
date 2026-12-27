use std::future::pending;
use std::io::{self, PipeReader, PipeWriter, Read};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use common::ProcessStatus;
use tokio::sync::watch;
use tokio::time::sleep;

use crate::project::commands::process::address::is_named_in;
use crate::project::commands::process::shell;
use crate::project::commands::process::system::{self, Family};
use crate::project::commands::process::transcript::Transcript;
use crate::project::commands::project_lock::{self, Locked, Room, SYSTEM, Wish};

const LAST_WORDS: Duration = Duration::from_secs(1);
const STACK: usize = 128 * 1024;
const SERVES_UNSEEN: &str = "It serves at an address that nobody outside the sandbox can open";
const BETWEEN_LOOKS: Duration = Duration::from_millis(400);

#[derive(Clone)]
pub struct Running(Arc<Shared>);

struct Shared {
    text: String,
    folder: PathBuf,
    started: Instant,
    stays: AtomicBool,
    state: Mutex<State>,
    news: watch::Sender<u64>,
}

struct State {
    transcript: Transcript,
    heard: usize,
    reach: Reach,
    room: Option<Room>,
    family: Option<Family>,
    stopped: bool,
    status: ProcessStatus,
    took: Option<Duration>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Reach {
    Project,
    Online,
    Everything,
}

enum Started {
    Free(Child),
    Locked(Locked),
}

impl Started {
    fn wait(&mut self) -> io::Result<i32> {
        match self {
            Self::Free(child) => child.wait().map(system::code),
            Self::Locked(child) => child.wait(),
        }
    }
}

fn freely(mut command: Command, output: &PipeWriter) -> io::Result<(Child, Family)> {
    command
        .stdin(Stdio::null())
        .stdout(output.try_clone()?)
        .stderr(output.try_clone()?);
    let mut child = command.spawn()?;
    let family = Family::of(&child).inspect_err(|_| {
        let _ = child.kill();
    })?;
    Ok((child, family))
}

impl Running {
    pub fn start(text: &str, folder: &Path, reach: Reach) -> io::Result<Self> {
        let (reader, writer) = io::pipe()?;
        let command = shell::command(text, folder);
        let started = Instant::now();
        let (mut child, family, room) = match reach {
            Reach::Project | Reach::Online => {
                let (child, family, room) = project_lock::start(command, folder, reach, &writer)?;
                (Started::Locked(child), family, Some(room))
            }
            Reach::Everything => {
                let (child, family) = freely(command, &writer)?;
                (Started::Free(child), family, None)
            }
        };
        drop(writer);
        let running = Self(Arc::new(Shared {
            text: text.to_owned(),
            folder: folder.to_owned(),
            started,
            stays: AtomicBool::new(false),
            state: Mutex::new(State {
                transcript: Transcript::default(),
                heard: 0,
                reach,
                room,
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

    fn wait(&self, child: &mut Started, listening: &JoinHandle<()>) {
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
            ProcessStatus::Exited(status.unwrap_or(-1))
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

    pub fn unheard(&self, most_bytes: usize) -> String {
        let mut state = self.state();
        let written = state.transcript.written();
        let heard = std::mem::replace(&mut state.heard, written);
        state.transcript.since(heard, most_bytes)
    }

    pub fn has_unheard(&self) -> bool {
        let state = self.state();
        state.transcript.written() > state.heard
    }

    pub fn was_heard(&self) -> bool {
        self.state().heard > 0
    }

    pub fn tell_again(&self) {
        self.state().heard = 0;
    }

    pub fn names_an_address(&self) -> bool {
        let state = self.state();
        let lines = state.transcript.lines_since(state.heard);
        lines.iter().any(|line| is_named_in(line))
    }

    pub fn reach(&self) -> Reach {
        self.state().reach
    }

    pub fn is_locked(&self) -> bool {
        self.reach() != Reach::Everything
    }

    pub fn wish(&self) -> Option<Wish> {
        if !self.may_leave_the_lock() {
            return None;
        }
        let serves_unseen = !SYSTEM.shares_localhost && self.reach() == Reach::Project;
        if serves_unseen && self.names_an_address() {
            return Some(Wish {
                needs: Reach::Online,
                tried: SERVES_UNSEEN.into(),
            });
        }
        let state = self.state();
        let (room, family) = (state.room.as_ref()?, state.family.as_ref()?);
        room.wish(family)
    }

    pub async fn wishes(&self) -> Wish {
        while self.status().is_running() {
            sleep(BETWEEN_LOOKS).await;
            if let Some(wish) = self.wish() {
                return wish;
            }
        }
        pending().await
    }

    pub fn let_online(&self) -> bool {
        let mut state = self.state();
        let (room, family) = (state.room.as_ref(), state.family.as_ref());
        let is_open = room
            .zip(family)
            .is_some_and(|(room, family)| room.let_online(family));
        if is_open {
            state.reach = Reach::Online;
        }
        is_open
    }

    pub fn stay_locked(&self) {
        self.0.stays.store(true, Ordering::Relaxed);
    }

    pub fn may_leave_the_lock(&self) -> bool {
        self.is_locked() && !self.0.stays.load(Ordering::Relaxed)
    }

    pub fn misses_what_the_lock_hides(&self, output: &str) -> bool {
        project_lock::hides(&self.0.text, &self.0.folder, output)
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
