use crate::mascot::MascotState;
use crate::mascot::animation::acts::{self, Act, PER_STATE};

#[derive(Clone, Copy)]
pub struct Playbill {
    seed: u32,
    played: [u8; MascotState::KINDS],
    last: [usize; MascotState::KINDS],
}

impl Default for Playbill {
    fn default() -> Self {
        Self {
            seed: 0x9E37_79B9,
            played: [0; MascotState::KINDS],
            last: [0; MascotState::KINDS],
        }
    }
}

impl Playbill {
    pub fn pick(&mut self, state: MascotState, now: f64) -> Act {
        const ALL: u8 = (1 << PER_STATE) - 1;
        let kind = state.kind();
        if self.played[kind] == ALL {
            self.played[kind] = 1 << self.last[kind];
        }
        let unplayed = PER_STATE - self.played[kind].count_ones() as usize;
        let nth = self.roll(now) as usize % unplayed;
        let choice = (0..PER_STATE)
            .filter(|i| self.played[kind] & (1 << i) == 0)
            .nth(nth)
            .unwrap_or(0);
        self.played[kind] |= 1 << choice;
        self.last[kind] = choice;
        acts::for_state(state)[choice]
    }

    fn roll(&mut self, now: f64) -> u32 {
        let mut x = self.seed ^ ((now * 1000.0) as u32).wrapping_mul(0x85EB_CA6B);
        x = x.max(1);
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.seed = x;
        x >> 8
    }
}
