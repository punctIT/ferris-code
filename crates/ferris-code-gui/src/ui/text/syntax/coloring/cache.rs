use std::collections::{HashMap, HashSet};
use std::sync::{LazyLock, Mutex, MutexGuard, PoisonError};

use crate::ui::text::syntax::coloring::Lines;

static CACHE: LazyLock<Mutex<Cache>> = LazyLock::new(Mutex::default);
const MOST_TEXTS: usize = 256;
const MOST_LINES: usize = 60_000;

pub(super) fn lock() -> MutexGuard<'static, Cache> {
    CACHE.lock().unwrap_or_else(PoisonError::into_inner)
}

#[derive(Default)]
pub(super) struct Cache {
    known: HashMap<u64, (Lines, u64)>,
    lines: usize,
    tick: u64,
    pub(super) asked: HashSet<u64>,
    pub(super) awaited: Option<u64>,
}

impl Cache {
    pub(super) fn get(&mut self, key: u64) -> Option<Lines> {
        self.tick += 1;
        let tick = self.tick;
        self.known.get_mut(&key).map(|(lines, used)| {
            *used = tick;
            lines.clone()
        })
    }

    pub(super) fn has(&self, key: u64) -> bool {
        self.known.contains_key(&key)
    }

    pub(super) fn put(&mut self, key: u64, lines: Lines, instead_of: Option<u64>) {
        if let Some(older) = instead_of {
            self.remove(older);
        }
        self.remove(key);
        self.tick += 1;
        self.lines += lines.len();
        self.known.insert(key, (lines, self.tick));
        while (self.known.len() > MOST_TEXTS || self.lines > MOST_LINES) && self.known.len() > 1 {
            let oldest = self.known.iter().min_by_key(|(_, (_, used))| *used);
            let Some(oldest) = oldest.map(|(key, _)| *key) else {
                return;
            };
            self.remove(oldest);
        }
    }

    fn remove(&mut self, key: u64) {
        if let Some((lines, _)) = self.known.remove(&key) {
            self.lines -= lines.len();
        }
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use super::*;

    fn text(lines: usize) -> Lines {
        Arc::new(vec![Arc::default(); lines])
    }

    #[test]
    fn a_text_that_grew_takes_the_place_of_the_shorter_one() {
        let mut cache = Cache::default();
        cache.put(1, text(3), None);
        cache.put(2, text(4), Some(1));
        assert!(!cache.has(1) && cache.has(2));
        assert_eq!(cache.lines, 4);
    }

    #[test]
    fn it_forgets_what_was_not_used_for_the_longest_time() {
        let mut cache = Cache::default();
        for key in 0..MOST_TEXTS as u64 {
            cache.put(key, text(1), None);
        }
        cache.get(0);
        cache.put(1000, text(1), None);
        assert!(cache.has(0) && !cache.has(1) && cache.has(1000));
        cache.put(2000, text(MOST_LINES), None);
        assert_eq!((cache.known.len(), cache.lines), (1, MOST_LINES));
        cache.put(3000, text(MOST_LINES + 1), None);
        assert!(cache.has(3000), "even a very long text is kept");
    }
}
