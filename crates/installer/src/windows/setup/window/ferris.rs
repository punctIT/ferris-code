use crate::windows::setup::steps::pages::Mood;
use crate::windows::setup::window::shapes::{Rect, WIDTH};

pub const SHEET_WIDTH: u32 = 2400;

const SIZE: f32 = 0.6;
const GROUND: f32 = 356.0;
const HOME: f32 = 0.5 * WIDTH;
const SIDE: f32 = 130.0;
const OUTSIDE: f32 = 80.0;
const SPEED: f32 = 72.0;
const CHANGE: f32 = 0.25;
const REST: f32 = 3.2;

struct Film {
    top: u32,
    frame: [u32; 2],
    ground: [f32; 2],
    count: u32,
    secs: f32,
}

const GREETS: Film = Film {
    top: 0,
    frame: [260, 182],
    ground: [127.0, 147.8],
    count: 24,
    secs: 1.6,
};
const CARRIES: Film = Film {
    top: 546,
    frame: [203, 174],
    ground: [102.0, 139.8],
    count: 12,
    secs: 0.5,
};
const CHEERS: Film = Film {
    top: 894,
    frame: [258, 257],
    ground: [119.0, 222.8],
    count: 24,
    secs: 1.9,
};
const PUZZLES: Film = Film {
    top: 1665,
    frame: [254, 127],
    ground: [126.0, 92.8],
    count: 24,
    secs: 2.0,
};
const BLINK: u32 = GREETS.count;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Sprite {
    pub from: Rect,
    pub to: Rect,
    pub is_mirrored: bool,
    pub opacity: f32,
}

#[derive(Debug, Clone, Copy)]
struct Act {
    mood: Mood,
    since: f32,
    start: f32,
}

#[derive(Debug)]
pub struct Ferris {
    act: Act,
    before: Option<Act>,
}

impl Mood {
    fn film(self) -> &'static Film {
        match self {
            Self::Greets => &GREETS,
            Self::CarriesIn | Self::CarriesOut => &CARRIES,
            Self::Cheers => &CHEERS,
            Self::Puzzles => &PUZZLES,
        }
    }

    fn speed(self) -> f32 {
        match self {
            Self::CarriesIn => SPEED,
            Self::CarriesOut => -SPEED,
            _ => 0.0,
        }
    }

    fn frame(self, secs: f32) -> u32 {
        let film = self.film();
        let step = |secs: f32| ((secs / film.secs * film.count as f32) as u32).min(film.count - 1);
        match self {
            Self::CarriesIn | Self::CarriesOut | Self::Cheers => step(secs % film.secs),
            Self::Greets | Self::Puzzles => {
                let secs = secs % (film.secs + REST);
                let rest = secs - film.secs;
                match (self, rest) {
                    (_, rest) if rest < 0.0 => step(secs),
                    (Self::Greets, 1.4..1.55) => BLINK,
                    _ => 0,
                }
            }
        }
    }
}

impl Act {
    fn at(&self, now: f32) -> f32 {
        let along = self.start + self.mood.speed() * (now - self.since);
        (along + OUTSIDE).rem_euclid(WIDTH + 2.0 * OUTSIDE) - OUTSIDE
    }

    fn sprite(&self, now: f32, opacity: f32) -> Sprite {
        let film = self.mood.film();
        let [wide, high] = film.frame;
        let columns = SHEET_WIDTH / wide;
        let frame = self.mood.frame(now - self.since);
        let left = (frame % columns * wide) as f32;
        let top = (film.top + frame / columns * high) as f32;
        let is_mirrored = self.mood == Mood::CarriesOut;
        let ground = match is_mirrored {
            true => wide as f32 - film.ground[0],
            false => film.ground[0],
        };
        let corner = [self.at(now) - SIZE * ground, GROUND - SIZE * film.ground[1]];
        let size = [SIZE * wide as f32, SIZE * high as f32];
        Sprite {
            from: Rect::new(left, top, wide as f32, high as f32),
            to: Rect::new(corner[0], corner[1], size[0], size[1]),
            is_mirrored,
            opacity,
        }
    }
}

impl Ferris {
    pub fn new(mood: Mood) -> Self {
        let act = Act {
            mood,
            since: 0.0,
            start: HOME,
        };
        Self { act, before: None }
    }

    pub fn change(&mut self, mood: Mood, now: f32) {
        if mood == self.act.mood {
            return;
        }
        let at = self.act.at(now);
        let next = Act {
            mood,
            since: now,
            start: at.clamp(SIDE, WIDTH - SIDE),
        };
        self.before = Some(std::mem::replace(&mut self.act, next));
    }

    pub fn sprites(&self, now: f32) -> impl Iterator<Item = Sprite> {
        let shown = ((now - self.act.since) / CHANGE).clamp(0.0, 1.0);
        let before = self.before.filter(|_| shown < 1.0);
        let shown = if before.is_some() { shown } else { 1.0 };
        let before = before.map(|act| act.sprite(now, 1.0 - shown));
        before.into_iter().chain([self.act.sprite(now, shown)])
    }

    pub fn still(&self) -> Sprite {
        self.act.sprite(self.act.since, 1.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ALL: [Mood; 5] = [
        Mood::Greets,
        Mood::CarriesIn,
        Mood::CarriesOut,
        Mood::Cheers,
        Mood::Puzzles,
    ];

    #[test]
    fn every_frame_is_on_the_sheet() {
        let films = [&GREETS, &CARRIES, &CHEERS, &PUZZLES];
        for pair in films.windows(2) {
            let columns = SHEET_WIDTH / pair[0].frame[0];
            let rows = (pair[0].count + 1).div_ceil(columns);
            assert!(pair[0].top + rows * pair[0].frame[1] <= pair[1].top + pair[0].frame[1]);
        }
        for mood in ALL {
            for tick in 0..400 {
                let frame = mood.frame(tick as f32 / 30.0);
                assert!(frame < mood.film().count || (mood == Mood::Greets && frame == BLINK));
            }
        }
    }

    #[test]
    fn a_change_keeps_his_place_and_fades() {
        let mut ferris = Ferris::new(Mood::Greets);
        ferris.change(Mood::CarriesIn, 2.0);
        assert_eq!(ferris.sprites(2.1).count(), 2);
        assert_eq!(ferris.sprites(3.0).count(), 1);
        let there = ferris.act.at(3.5);
        assert!((there - HOME - 1.5 * SPEED).abs() < 0.1);
        ferris.change(Mood::Cheers, 3.5);
        assert!((ferris.act.at(9.0) - there).abs() < 0.1);
    }

    #[test]
    fn he_comes_back_from_the_other_side() {
        let mut ferris = Ferris::new(Mood::Greets);
        ferris.change(Mood::CarriesOut, 0.0);
        let places: Vec<f32> = (0..200)
            .map(|tick| ferris.act.at(tick as f32 / 10.0))
            .collect();
        assert!(
            places
                .iter()
                .all(|x| (-OUTSIDE..=WIDTH + OUTSIDE).contains(x))
        );
        assert!(places.windows(2).any(|two| two[1] > two[0] + WIDTH));
    }
}
