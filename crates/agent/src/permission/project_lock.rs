use std::collections::{BTreeMap, BTreeSet};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, MutexGuard, PoisonError};

use crate::project::commands::{Reach, at_least};

#[derive(Debug, Default)]
pub struct ProjectLock {
    on: AtomicBool,
    needed: Mutex<BTreeMap<String, Reach>>,
    refused: Mutex<BTreeSet<(String, Reach)>>,
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

impl ProjectLock {
    pub fn set(&self, on: bool) {
        self.on.store(on, Ordering::Relaxed);
    }

    pub fn is_on(&self) -> bool {
        self.on.load(Ordering::Relaxed)
    }

    pub fn reach_of(&self, command: &str) -> Reach {
        if !self.is_on() {
            return Reach::Everything;
        }
        let known = lock(&self.needed).get(command).copied();
        at_least(command).max(known.unwrap_or(Reach::Project))
    }

    pub fn is_needed_by(&self, command: &str, reach: Reach) {
        lock(&self.needed).insert(command.to_owned(), reach);
    }

    pub fn is_refused_to(&self, command: &str, reach: Reach) {
        lock(&self.refused).insert((command.to_owned(), reach));
    }

    pub fn was_refused_to(&self, command: &str, reach: Reach) -> bool {
        lock(&self.refused).contains(&(command.to_owned(), reach))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_needed_more_once_starts_with_it_the_next_time() {
        let lock = ProjectLock::default();
        assert_eq!(lock.reach_of("make"), Reach::Everything);
        lock.set(true);
        assert_eq!(lock.reach_of("make"), Reach::Project);
        lock.is_needed_by("make", Reach::Online);
        assert_eq!(lock.reach_of("make"), Reach::Online);
        assert_eq!(lock.reach_of("make all"), Reach::Project);
        lock.is_refused_to("make all", Reach::Online);
        assert!(lock.was_refused_to("make all", Reach::Online));
        assert!(!lock.was_refused_to("make all", Reach::Everything));
    }
}
