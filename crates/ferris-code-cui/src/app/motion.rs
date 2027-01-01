use std::time::Duration;

use common::client::store::Link;

use crate::desk::Desk;
use crate::ferris::{FALLS_ASLEEP, Mood};

const A_FRAME: Duration = Duration::from_millis(120);
const A_PULSE: Duration = Duration::from_millis(250);
const A_CALM_STEP: Duration = Duration::from_secs(1);
const FOR_A_WHILE: f64 = FALLS_ASLEEP + 9.0;

pub fn pace(desk: &Desk) -> Option<Duration> {
    let is_busy = desk.open().is_some_and(|open| open.is_busy()) || desk.anyone_at_work();
    let is_near = desk.now() - desk.touched.get() < FOR_A_WHILE;
    let plays = is_busy || is_near || Mood::of(desk).moves();
    let runs = desk.open().is_some_and(|open| {
        let mut processes = open.details.processes.iter();
        processes.any(|process| process.status.is_running())
    });
    let waits = desk.store.link != Link::Online || desk.has_fresh_note();
    match () {
        () if desk.saved.is_still => (is_busy || runs || waits).then_some(A_CALM_STEP),
        () if plays && desk.shows_ferris && !desk.is_behind_a_dialog() => Some(match desk.shown {
            Some(_) => A_PULSE,
            None => A_FRAME,
        }),
        () if is_busy => Some(A_PULSE),
        () => (runs || waits).then_some(A_CALM_STEP),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::samples::Trial;

    #[test]
    fn nothing_moves_when_nobody_looks() {
        let trial = Trial::connected("pace");
        let mut desk = trial.desk.write();
        desk.saved.is_still = false;
        desk.shows_ferris = true;
        assert_eq!(pace(&desk), Some(A_FRAME));
        desk.dialogs = 1;
        assert_ne!(pace(&desk), Some(A_FRAME));
        desk.dialogs = 0;
        desk.store.sessions.clear();
        desk.skips(FALLS_ASLEEP);
        assert_eq!(
            (Mood::of(&desk), pace(&desk)),
            (Mood::Sleeps, Some(A_FRAME))
        );
        desk.skips(FOR_A_WHILE);
        assert_eq!(pace(&desk), None);
    }
}
