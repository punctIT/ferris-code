mod busy;
mod moving;
mod resting;
mod telling;

use crate::mascot::MascotState;
use crate::mascot::animation::acts::busy::{thinking, working};
use crate::mascot::animation::acts::moving::{held, walking};
use crate::mascot::animation::acts::resting::{idle, offline, sleeping};
use crate::mascot::animation::acts::telling::{announcing, done, waiting};
use crate::mascot::animation::pose::Pose;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Act {
    Lookout,
    Gaming,
    Coffee,
    Music,
    Ponder,
    Pace,
    Read,
    Idea,
    Hammer,
    Code,
    Crates,
    Gears,
    Hop,
    Sign,
    Bell,
    Knock,
    Flip,
    Trophy,
    Shades,
    Popper,
    Nap,
    Nightcap,
    Dream,
    Snore,
    Scuttle,
    Carry,
    Skip,
    Skate,
    Flail,
    Balloons,
    Swim,
    Hero,
    Unplugged,
    Antenna,
    Router,
    TinCan,
    Placard,
    Flag,
    Horn,
    Surprise,
}

pub const PER_STATE: usize = 4;
pub const CELEBRATION: f32 = done::LOOP / TEMPO;

const TEMPO: f32 = 0.87;

pub fn for_state(state: MascotState) -> &'static [Act; PER_STATE] {
    match state {
        MascotState::Idle => &[Act::Lookout, Act::Gaming, Act::Coffee, Act::Music],
        MascotState::Thinking => &[Act::Ponder, Act::Pace, Act::Read, Act::Idea],
        MascotState::Working => &[Act::Hammer, Act::Code, Act::Crates, Act::Gears],
        MascotState::Waiting => &[Act::Hop, Act::Sign, Act::Bell, Act::Knock],
        MascotState::Done => &[Act::Flip, Act::Trophy, Act::Shades, Act::Popper],
        MascotState::Sleeping => &[Act::Nap, Act::Nightcap, Act::Dream, Act::Snore],
        MascotState::Walking { .. } => &[Act::Scuttle, Act::Carry, Act::Skip, Act::Skate],
        MascotState::Held => &[Act::Flail, Act::Balloons, Act::Swim, Act::Hero],
        MascotState::Offline => &[Act::Unplugged, Act::Antenna, Act::Router, Act::TinCan],
        MascotState::Announcing => &[Act::Placard, Act::Flag, Act::Horn, Act::Surprise],
    }
}

impl Act {
    pub fn secs(self) -> f32 {
        self.length() / TEMPO
    }

    pub fn pose(self, secs: f32, dir: f32) -> Pose {
        self.at(secs * TEMPO, dir)
    }

    fn length(self) -> f32 {
        match self {
            Self::Lookout | Self::Code | Self::Crates => 12.0,
            Self::Gaming | Self::Coffee | Self::Music => 10.0,
            Self::Ponder | Self::Pace | Self::Hammer | Self::Gears => 8.0,
            Self::Read => 9.0,
            Self::Idea => 6.0,
            Self::Hop | Self::Sign | Self::Bell | Self::Knock => 6.0,
            Self::Flip | Self::Trophy | Self::Shades | Self::Popper => done::LOOP,
            Self::Nap | Self::Nightcap | Self::Snore => 12.0,
            Self::Dream => 10.4,
            Self::Scuttle | Self::Skip => 6.0,
            Self::Carry | Self::Skate => 8.0,
            Self::Flail => 4.0,
            Self::Balloons | Self::Swim | Self::Hero => 6.0,
            Self::Unplugged | Self::Antenna | Self::Router | Self::TinCan => 8.0,
            Self::Placard | Self::Flag => 6.0,
            Self::Horn => 6.8,
            Self::Surprise => 8.0,
        }
    }

    pub fn at(self, t: f32, dir: f32) -> Pose {
        let mut p = Pose {
            clock: t,
            ..Pose::default()
        };
        match self {
            Self::Lookout => idle::lookout(t, &mut p),
            Self::Gaming => idle::gaming(t, &mut p),
            Self::Coffee => idle::coffee(t, &mut p),
            Self::Music => idle::music(t, &mut p),
            Self::Ponder => thinking::ponder(t, &mut p),
            Self::Pace => thinking::pace(t, &mut p),
            Self::Read => thinking::read(t, &mut p),
            Self::Idea => thinking::idea(t, &mut p),
            Self::Hammer => working::hammer(t, &mut p),
            Self::Code => working::code(t, &mut p),
            Self::Crates => working::crates(t, &mut p),
            Self::Gears => working::gears(t, &mut p),
            Self::Hop => waiting::hop(t, &mut p),
            Self::Sign => waiting::sign(t, &mut p),
            Self::Bell => waiting::bell(t, &mut p),
            Self::Knock => waiting::knock(t, &mut p),
            Self::Flip => done::flip(t, &mut p),
            Self::Trophy => done::trophy(t, &mut p),
            Self::Shades => done::shades(t, &mut p),
            Self::Popper => done::popper(t, &mut p),
            Self::Nap => sleeping::nap(t, &mut p),
            Self::Nightcap => sleeping::nightcap(t, &mut p),
            Self::Dream => sleeping::dream(t, &mut p),
            Self::Snore => sleeping::snore(t, &mut p),
            Self::Scuttle => walking::scuttle(t, dir, &mut p),
            Self::Carry => walking::carry(t, dir, &mut p),
            Self::Skip => walking::skip(t, dir, &mut p),
            Self::Skate => walking::skate(t, dir, &mut p),
            Self::Flail => held::flail(t, &mut p),
            Self::Balloons => held::balloons(t, &mut p),
            Self::Swim => held::swim(t, &mut p),
            Self::Hero => held::hero(t, &mut p),
            Self::Unplugged => offline::unplugged(t, &mut p),
            Self::Antenna => offline::antenna(t, &mut p),
            Self::Router => offline::router(t, &mut p),
            Self::TinCan => offline::tin_can(t, &mut p),
            Self::Placard => announcing::placard(t, &mut p),
            Self::Flag => announcing::flag(t, &mut p),
            Self::Horn => announcing::horn(t, &mut p),
            Self::Surprise => announcing::surprise(t, &mut p),
        }
        p
    }
}
