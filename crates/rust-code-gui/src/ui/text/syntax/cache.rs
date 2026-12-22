use std::collections::HashMap;
use std::sync::{LazyLock, Mutex};

use crate::ui::text::syntax::Lines;

static CACHE: LazyLock<Mutex<Cache>> = LazyLock::new(Mutex::default);
const CACHE_SIZE: usize = 256;

pub(super) fn lock() -> std::sync::MutexGuard<'static, Cache> {
    CACHE.lock().unwrap_or_else(|e| e.into_inner())
}

#[derive(Default)]
pub(super) struct Cache {
    entries: HashMap<u64, (Lines, u64)>,
    tick: u64,
}

impl Cache {
    pub(super) fn get(&mut self, key: u64) -> Option<Lines> {
        self.tick += 1;
        let tick = self.tick;
        self.entries.get_mut(&key).map(|(lines, used)| {
            *used = tick;
            lines.clone()
        })
    }

    pub(super) fn put(&mut self, key: u64, lines: Lines) {
        if self.entries.len() >= CACHE_SIZE
            && let Some(oldest) = self
                .entries
                .iter()
                .min_by_key(|(_, (_, used))| *used)
                .map(|(k, _)| *k)
        {
            self.entries.remove(&oldest);
        }
        self.tick += 1;
        self.entries.insert(key, (lines, self.tick));
    }
}
