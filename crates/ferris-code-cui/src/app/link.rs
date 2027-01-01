use std::sync::mpsc::{Receiver, RecvTimeoutError};
use std::time::{Duration, Instant};

use appcui::prelude::*;

const AT_LEAST: Duration = Duration::from_millis(33);
const AT_MOST: Duration = Duration::from_secs(3600);

pub type Bell = Receiver<Duration>;
pub type Reply = Option<Bell>;

pub struct News;

pub fn listen(link: &BackgroundTaskConector<News, Reply>) {
    let Some(Some(bell)) = link.query(News) else {
        return;
    };
    while wait(&bell) {
        if !link.notify(News) {
            return;
        }
    }
}

fn wait(bell: &Bell) -> bool {
    let Ok(within) = bell.recv() else {
        return false;
    };
    let start = Instant::now();
    let mut within = within.clamp(AT_LEAST, AT_MOST);
    loop {
        let left = within.saturating_sub(start.elapsed());
        match bell.recv_timeout(left) {
            Ok(sooner) => {
                let sooner = start.elapsed() + sooner;
                within = within.min(sooner).max(AT_LEAST);
            }
            Err(RecvTimeoutError::Timeout) => return true,
            Err(RecvTimeoutError::Disconnected) => return false,
        }
    }
}

#[cfg(test)]
mod tests {
    use std::sync::mpsc::channel;

    use super::*;

    #[test]
    fn many_small_steps_are_one_picture() {
        let (ring, bell) = channel();
        for _ in 0..50 {
            ring.send(Duration::ZERO).unwrap();
        }
        assert!(wait(&bell));
        assert!(bell.try_recv().is_err());
    }

    #[test]
    fn it_ends_with_the_connection() {
        let (ring, bell) = channel();
        ring.send(Duration::from_secs(900)).unwrap();
        drop(ring);
        assert!(!wait(&bell));
        assert!(!wait(&bell));
    }

    #[test]
    fn something_urgent_does_not_wait_for_something_slow() {
        let (ring, bell) = channel();
        ring.send(Duration::from_secs(900)).unwrap();
        ring.send(Duration::ZERO).unwrap();
        let start = Instant::now();
        assert!(wait(&bell));
        assert!(start.elapsed() < Duration::from_secs(5));
    }
}
