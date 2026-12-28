#[cfg(test)]
mod tests;

use crate::mascot::MascotState;
use crate::mascot::animation::acts::Act;
use crate::mascot::animation::performance::playbill::Playbill;
use crate::mascot::animation::pose::Pose;
use crate::mascot::animation::pose::blend;

const BLEND: f32 = 0.6;
const TURN: f32 = 0.3;
const AWAY: f64 = 0.6;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Cue {
    pub state: MascotState,
    take: u64,
    one_act: bool,
}

impl Cue {
    pub fn again(state: MascotState, at: f64) -> Self {
        Self {
            state,
            take: at.to_bits(),
            one_act: false,
        }
    }

    pub fn one_act(state: MascotState, since: f64) -> Self {
        Self {
            one_act: true,
            ..Self::again(state, since)
        }
    }

    pub(in crate::mascot) fn take(self) -> u64 {
        self.take
    }

    pub(in crate::mascot) fn is_same_act(&self, other: &Self) -> bool {
        self.state.kind() == other.state.kind() && self.take == other.take
    }
}

impl From<MascotState> for Cue {
    fn from(state: MascotState) -> Self {
        Self {
            state,
            take: 0,
            one_act: false,
        }
    }
}

#[derive(Clone)]
struct Transition {
    from: Pose,
    began: f64,
    secs: f32,
    same_act: bool,
}

#[derive(Clone)]
struct Performance {
    cue: Cue,
    act: Act,
    began: f64,
    seen: f64,
    shown: Pose,
    transition: Option<Transition>,
}

#[derive(Clone, Default)]
pub struct Actor {
    now_playing: Option<Performance>,
}

impl Actor {
    pub fn perform(&mut self, bill: &mut Playbill, cue: Cue, now: f64) -> Pose {
        let previous = self
            .now_playing
            .take()
            .filter(|show| (0.0..AWAY).contains(&(now - show.seen)));
        let mut show = match previous {
            None => Performance {
                cue,
                act: bill.pick(cue.state, now),
                began: now,
                seen: now,
                shown: Pose::default(),
                transition: None,
            },
            Some(show) => show.continued(bill, cue, now),
        };
        let pose = show
            .act
            .pose((now - show.began) as f32, cue.state.direction());
        show.shown = match &show.transition {
            Some(tr) => {
                let progress = (now - tr.began) as f32 / tr.secs;
                blend::blend(&tr.from, pose, progress.min(1.0), tr.same_act)
            }
            None => pose,
        };
        show.seen = now;
        let shown = show.shown.clone();
        self.now_playing = Some(show);
        shown
    }
}

impl Performance {
    fn continued(mut self, bill: &mut Playbill, cue: Cue, now: f64) -> Self {
        let finished = !cue.one_act && now - self.began >= f64::from(self.act.secs());
        let new_scene = cue.state.kind() != self.cue.state.kind() || cue.take != self.cue.take;
        let turned = cue.state != self.cue.state;
        if self
            .transition
            .as_ref()
            .is_some_and(|tr| now - tr.began >= f64::from(tr.secs))
        {
            self.transition = None;
        }
        if finished || new_scene {
            self.act = bill.pick(cue.state, now);
            self.began = now;
            self.transition = Some(self.transition_from_here(now, BLEND, false));
        } else if turned {
            self.transition = Some(self.transition_from_here(now, TURN, true));
        }
        self.cue = cue;
        self
    }

    fn transition_from_here(&self, now: f64, secs: f32, same_act: bool) -> Transition {
        Transition {
            from: self.shown.clone(),
            began: now,
            secs,
            same_act,
        }
    }
}
