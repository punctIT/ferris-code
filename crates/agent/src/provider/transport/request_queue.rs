use std::collections::HashMap;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use tokio::sync::{Mutex as Queue, OwnedMutexGuard};
use tokio::time::{Instant, sleep};

type Known = HashMap<(String, String), Arc<Line>>;

#[derive(Debug, Clone, Default)]
pub struct Lines(Arc<Mutex<Known>>);

#[derive(Debug, Default)]
pub struct Line {
    until: Mutex<Option<Instant>>,
    queue: Arc<Queue<()>>,
    waiting: AtomicUsize,
}

pub struct Turn {
    line: Arc<Line>,
    _first: OwnedMutexGuard<()>,
}

struct Waits<'a>(&'a AtomicUsize);

impl Drop for Waits<'_> {
    fn drop(&mut self) {
        self.0.fetch_sub(1, Ordering::Relaxed);
    }
}

impl Lines {
    pub fn to(&self, address: &str, model: &str) -> Arc<Line> {
        let mut lines = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        let key = (address.to_owned(), model.to_owned());
        lines.entry(key).or_default().clone()
    }
}

impl Line {
    fn until(&self) -> MutexGuard<'_, Option<Instant>> {
        self.until.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn left(&self) -> Option<Duration> {
        let until = *self.until();
        until.map(|until| until.saturating_duration_since(Instant::now()))
    }

    pub fn hold(&self, wait: Duration) {
        let mut until = self.until();
        let later = Instant::now() + wait;
        *until = Some(until.map_or(later, |known| known.max(later)));
    }

    pub async fn turn(self: &Arc<Self>, tell: impl Fn(Duration)) -> Option<Turn> {
        let left = self.left()?;
        if !left.is_zero() {
            tell(left);
        }
        self.waiting.fetch_add(1, Ordering::Relaxed);
        let _waits = Waits(&self.waiting);
        let first = self.queue.clone().lock_owned().await;
        while let Some(left) = self.left() {
            if left.is_zero() {
                return Some(Turn {
                    line: self.clone(),
                    _first: first,
                });
            }
            sleep(left).await;
        }
        None
    }
}

impl Turn {
    pub fn passes(self) {
        if self.line.waiting.load(Ordering::Relaxed) == 0 {
            *self.line.until() = None;
        }
    }
}

#[cfg(test)]
mod tests {
    use tokio::join;
    use tokio::runtime::Builder;

    use super::*;

    const SHORT: Duration = Duration::from_millis(20);

    #[test]
    fn after_a_limit_they_go_one_by_one() {
        let runtime = Builder::new_current_thread().enable_time().build();
        runtime.unwrap().block_on(async {
            let lines = Lines::default();
            let line = lines.to("here", "a");
            assert!(line.turn(|_| panic!("nothing to wait for")).await.is_none());
            line.hold(SHORT);
            line.hold(Duration::ZERO);
            assert!(lines.to("here", "b").turn(|_| {}).await.is_none());
            let told = AtomicUsize::new(0);
            let tell = |left: Duration| {
                assert!(left <= SHORT);
                told.fetch_add(1, Ordering::Relaxed);
            };
            let begun = Instant::now();
            let at_once = AtomicUsize::new(0);
            let goes = async || {
                let turn = line.turn(tell).await;
                assert!(begun.elapsed() >= SHORT);
                if let Some(turn) = turn {
                    assert_eq!(at_once.fetch_add(1, Ordering::Relaxed), 0);
                    sleep(Duration::from_millis(2)).await;
                    at_once.fetch_sub(1, Ordering::Relaxed);
                    turn.passes();
                }
            };
            join!(goes(), goes(), goes());
            assert_eq!(told.into_inner(), 3);
            assert!(line.left().is_none());
        });
    }
}
