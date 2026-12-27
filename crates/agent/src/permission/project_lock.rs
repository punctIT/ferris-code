use std::collections::BTreeSet;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, PoisonError};

use crate::project::commands::never_works_in_the_lock;

#[derive(Debug, Default)]
pub struct ProjectLock {
    on: AtomicBool,
    outgrown: Mutex<BTreeSet<String>>,
    kept_in: Mutex<BTreeSet<String>>,
}

fn has(commands: &Mutex<BTreeSet<String>>, command: &str) -> bool {
    let commands = commands.lock().unwrap_or_else(PoisonError::into_inner);
    commands.contains(command)
}

fn add(commands: &Mutex<BTreeSet<String>>, command: &str) {
    let mut commands = commands.lock().unwrap_or_else(PoisonError::into_inner);
    commands.insert(command.to_owned());
}

impl ProjectLock {
    pub fn set(&self, on: bool) {
        self.on.store(on, Ordering::Relaxed);
    }

    pub fn is_on(&self) -> bool {
        self.on.load(Ordering::Relaxed)
    }

    pub fn holds(&self, command: &str) -> bool {
        self.is_on() && !has(&self.outgrown, command) && !never_works_in_the_lock(command)
    }

    pub fn is_too_small_for(&self, command: &str) {
        add(&self.outgrown, command);
    }

    pub fn has_to_do_for(&self, command: &str) {
        add(&self.kept_in, command);
    }

    pub fn may_be_left_by(&self, command: &str) -> bool {
        !has(&self.kept_in, command)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_was_too_big_once_is_not_tried_inside_again() {
        let lock = ProjectLock::default();
        assert!(!lock.holds("make"));
        lock.set(true);
        assert!(lock.holds("make") && lock.may_be_left_by("make"));
        lock.is_too_small_for("make");
        assert!(!lock.holds("make") && lock.holds("make all"));
        lock.has_to_do_for("make all");
        assert!(lock.holds("make all") && !lock.may_be_left_by("make all"));
    }
}
