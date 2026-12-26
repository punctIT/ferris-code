mod process;
mod project_lock;
#[cfg(test)]
pub(crate) mod tests;

use std::fmt;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use common::{Process, ProcessId};
use tokio::sync::{Semaphore, SemaphorePermit};
use tokio::time::sleep;

use crate::machine::commands_at_once;
pub use process::running_command::{Reach, Running};
pub(crate) use process::shell::{in_folder, quietly};
pub use process::system::set_apart;
pub(crate) use process::system::{Family, about_shell};
pub use project_lock::is_possible as lock_is_possible;
pub(crate) use project_lock::{
    LIMITS as LOCK_LIMITS, SIGNS as LOCK_SIGNS, WAY_OUT, is_ready as lock_is_ready,
};

const MOST_AT_ONCE: usize = 8;
const MOST_FINISHED: usize = 12;
const MOST_LINES: usize = 300;
const BETWEEN_NEWS: Duration = Duration::from_millis(250);

type Tell = Arc<dyn Fn(Process) + Send + Sync>;

#[derive(Clone)]
struct Kept {
    id: ProcessId,
    command: String,
    running: Running,
}

impl Kept {
    fn describe(&self) -> Process {
        Process {
            id: self.id,
            command: self.command.clone(),
            status: self.running.status(),
            elapsed_secs: self.running.elapsed().as_secs(),
            output: self.running.last_lines(MOST_LINES),
        }
    }

    async fn follow(self, tell: Tell) {
        let mut news = self.running.news();
        loop {
            news.mark_unchanged();
            let process = self.describe();
            let over = !process.status.is_running();
            tell(process);
            if over {
                return;
            }
            sleep(BETWEEN_NEWS).await;
            let _ = news.changed().await;
        }
    }
}

pub struct Commands {
    kept: Mutex<Vec<Kept>>,
    tell: Tell,
    seats: Semaphore,
}

impl Commands {
    pub fn new(tell: impl Fn(Process) + Send + Sync + 'static) -> Self {
        Self {
            kept: Mutex::default(),
            tell: Arc::new(tell),
            seats: Semaphore::new(commands_at_once()),
        }
    }

    pub async fn seat(&self) -> Option<SemaphorePermit<'_>> {
        self.seats.acquire().await.ok()
    }

    fn kept(&self) -> MutexGuard<'_, Vec<Kept>> {
        self.kept.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub fn has_room(&self) -> bool {
        let kept = self.kept();
        let running = kept.iter().filter(|k| k.running.status().is_running());
        running.count() < MOST_AT_ONCE
    }

    pub fn keep(&self, command: &str, running: Running) -> ProcessId {
        let mut kept = self.kept();
        let id = ProcessId(kept.iter().map(|k| k.id.0).max().unwrap_or(0) + 1);
        let finished = |k: &Kept| !k.running.status().is_running();
        while kept.iter().filter(|k| finished(k)).count() > MOST_FINISHED
            && let Some(oldest) = kept.iter().position(finished)
        {
            kept.remove(oldest);
        }
        let new = Kept {
            id,
            command: command.to_owned(),
            running,
        };
        kept.push(new.clone());
        drop(kept);
        tokio::spawn(new.follow(self.tell.clone()));
        id
    }

    pub fn find(&self, id: ProcessId) -> Option<(String, Running)> {
        let kept = self.kept();
        let found = kept.iter().find(|k| k.id == id)?;
        Some((found.command.clone(), found.running.clone()))
    }

    pub fn list(&self) -> Vec<Process> {
        self.kept().iter().rev().map(Kept::describe).collect()
    }

    pub fn stop_all(&self) {
        for kept in self.kept().iter() {
            kept.running.stop();
        }
    }
}

impl Default for Commands {
    fn default() -> Self {
        Self::new(|_| {})
    }
}

impl Drop for Commands {
    fn drop(&mut self) {
        self.stop_all();
    }
}

impl fmt::Debug for Commands {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Commands").finish_non_exhaustive()
    }
}
