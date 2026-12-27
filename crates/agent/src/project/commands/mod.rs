mod kept;
mod process;
mod project_lock;
#[cfg(test)]
pub(crate) mod tests;

use std::fmt;
use std::future::pending;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use common::{Process, ProcessId};
use futures_util::future::select_all;
use tokio::sync::{Semaphore, SemaphorePermit};

use crate::machine::commands_at_once;
pub(crate) use crate::project::commands::kept::{Ended, Look, Nature, Owner};
use crate::project::commands::kept::{Kept, Tell};
pub use process::running_command::{Reach, Running};
pub(crate) use process::shell::{in_folder, quietly};
pub use process::system::set_apart;
pub(crate) use process::system::{Family, about_shell};
pub use project_lock::is_possible as lock_is_possible;
pub(crate) use project_lock::{
    LIMITS as LOCK_LIMITS, SIGNS as LOCK_SIGNS, SIGNS_OF_NO_INTERNET, Wish, at_least,
    is_ready as lock_is_ready,
};

const PATIENCE: Duration = Duration::from_secs(120);
const MOST_AT_ONCE: usize = 8;
const MOST_FINISHED: usize = 12;

pub struct Commands {
    kept: Mutex<Vec<Kept>>,
    tell: Tell,
    seats: Semaphore,
    patience: Duration,
}

impl Commands {
    pub fn new(tell: impl Fn(Process) + Send + Sync + 'static) -> Self {
        Self {
            kept: Mutex::default(),
            tell: Arc::new(tell),
            seats: Semaphore::new(commands_at_once()),
            patience: PATIENCE,
        }
    }

    #[cfg(test)]
    pub(crate) fn patient_for(patience: Duration) -> Self {
        let mut commands = Self::default();
        commands.patience = patience;
        commands
    }

    pub fn patience(&self) -> Duration {
        self.patience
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

    pub fn keep(&self, command: &str, running: Running, owner: Owner) -> ProcessId {
        let mut kept = self.kept();
        let id = ProcessId(kept.iter().map(|k| k.id.0).max().unwrap_or(0) + 1);
        while kept.iter().filter(|k| k.is_over()).count() > MOST_FINISHED
            && let Some(oldest) = kept.iter().position(Kept::is_over)
        {
            kept.remove(oldest);
        }
        let new = Kept::new(id, command, running, owner);
        let (process, tell) = (new.describe(), self.tell.clone());
        kept.push(new);
        drop(kept);
        tokio::spawn(process.follow(tell));
        id
    }

    pub fn look(&self, id: ProcessId) -> Option<Look> {
        let mut kept = self.kept();
        kept.iter_mut().find(|k| k.id == id).map(Kept::look)
    }

    pub fn told(&self, id: ProcessId, who: usize) {
        if let Some(kept) = self.kept().iter_mut().find(|k| k.id == id) {
            kept.is_told(who);
        }
    }

    pub fn take_over(&self, from: usize, to: usize) {
        let mut kept = self.kept();
        for left in kept.iter_mut().filter(|k| k.is_of(from)) {
            left.passes_to(to);
        }
    }

    pub fn take_over_all(&self, to: usize) {
        let mut kept = self.kept();
        for left in kept.iter_mut().filter(|k| !k.is_of(to)) {
            left.passes_to(to);
        }
    }

    pub fn is_awaited(&self, who: usize) -> bool {
        self.kept().iter().any(|k| k.wakes(who))
    }

    pub async fn one_ends(&self, who: usize) {
        let awaited: Vec<Running> = {
            let kept = self.kept();
            let awaited = kept.iter().filter(|k| k.wakes(who));
            awaited.map(|k| k.running.clone()).collect()
        };
        if awaited.is_empty() {
            return pending().await;
        }
        let ends = awaited.iter().map(|running| Box::pin(running.ended()));
        select_all(ends).await;
    }

    pub fn ended(&self, who: usize) -> Vec<Ended> {
        let mut kept = self.kept();
        kept.iter_mut().filter_map(|k| k.end_for(who)).collect()
    }

    pub fn list(&self) -> Vec<Process> {
        let kept = self.kept();
        kept.iter().rev().map(|k| k.describe().now()).collect()
    }

    pub fn stop(&self, id: ProcessId) {
        if let Some(kept) = self.kept().iter().find(|k| k.id == id) {
            kept.running.stop();
        }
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
