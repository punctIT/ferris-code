mod group;
#[cfg(test)]
mod tests;

use std::fs::{self, File};
use std::io;
use std::process::{Child, Command, Stdio};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread;
use std::time::{Duration, Instant};

use crate::client::service_process::group::{Group, stay_unseen};
use crate::connection::pipe;
use crate::data;

pub use group::lead;

pub const ROLE: &str = "--service";

const TIME_TO_LEAVE: Duration = Duration::from_millis(1500);
const PATIENCE: [Duration; 5] = [
    Duration::ZERO,
    Duration::from_secs(1),
    Duration::from_secs(2),
    Duration::from_secs(5),
    Duration::from_secs(15),
];
const STEADY: Duration = Duration::from_secs(60);

type Recipe = Box<dyn Fn() -> io::Result<Command> + Send>;

#[derive(Clone)]
pub struct ServiceProcess(Arc<Mutex<State>>);

struct State {
    recipe: Recipe,
    child: Option<Child>,
    group: Option<Group>,
    started: Option<Instant>,
    failures: usize,
    stopped: bool,
}

impl ServiceProcess {
    pub fn of_this_app() -> Option<Self> {
        pipe::is_usual().then(|| Self::new(Box::new(this_program)))
    }

    fn new(recipe: Recipe) -> Self {
        Self(Arc::new(Mutex::new(State {
            recipe,
            child: None,
            group: None,
            started: None,
            failures: 0,
            stopped: false,
        })))
    }

    pub fn keep_running(&self) {
        let mut state = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        if let Err(err) = state.keep_running() {
            eprintln!("ferris-code: can't start the service: {err}");
        }
    }

    pub fn stop(&self) {
        let mut state = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        state.stop();
    }

    pub fn is_at_work(&self) -> bool {
        let mut state = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        let child = state.child.as_mut();
        child.is_some_and(|child| matches!(child.try_wait(), Ok(None)))
    }

    #[cfg(test)]
    fn id(&self) -> Option<u32> {
        self.0.lock().unwrap().child.as_ref().map(Child::id)
    }
}

impl State {
    fn keep_running(&mut self) -> io::Result<()> {
        if self.stopped {
            return Ok(());
        }
        if let Some(child) = &mut self.child
            && child.try_wait()?.is_none()
        {
            return Ok(());
        }
        let ran = self.started.map(|at| at.elapsed());
        if ran.is_some_and(|ran| ran > STEADY) {
            self.failures = 0;
        }
        let patience = PATIENCE[self.failures.min(PATIENCE.len() - 1)];
        if ran.is_some_and(|ran| ran < patience) {
            return Ok(());
        }
        self.failures += 1;
        self.started = Some(Instant::now());
        if self.group.is_none() {
            self.group = Some(Group::new()?);
        }
        let mut child = (self.recipe)()?.stdin(Stdio::piped()).spawn()?;
        if let Some(group) = &mut self.group
            && let Err(err) = group.add(&child)
        {
            let _ = child.kill();
            return Err(err);
        }
        self.child = Some(child);
        Ok(())
    }

    fn stop(&mut self) {
        self.stopped = true;
        if let Some(mut child) = self.child.take() {
            drop(child.stdin.take());
            let asked = Instant::now();
            while matches!(child.try_wait(), Ok(None)) {
                if asked.elapsed() > TIME_TO_LEAVE {
                    let _ = child.kill();
                    let _ = child.wait();
                    break;
                }
                thread::sleep(Duration::from_millis(5));
            }
        }
        self.group = None;
    }
}

fn this_program() -> io::Result<Command> {
    let mut command = Command::new(std::env::current_exe()?);
    command.arg(ROLE).stdout(log()).stderr(Stdio::null());
    stay_unseen(&mut command);
    Ok(command)
}

fn log() -> Stdio {
    let file = data::folder().and_then(|folder| {
        fs::create_dir_all(&folder).ok()?;
        File::create(folder.join("service.log")).ok()
    });
    file.map_or_else(Stdio::null, Stdio::from)
}
