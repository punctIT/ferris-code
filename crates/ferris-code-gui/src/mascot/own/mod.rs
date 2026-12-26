pub(super) mod stage;
#[cfg(test)]
mod tests;

use std::path::PathBuf;
use std::sync::Arc;

use eframe::egui::{Context, Id};

use crate::mascot::MascotState;
use crate::ui::images::film::Kind;

type Worn = Option<Arc<OwnMascot>>;

#[derive(Debug, Clone, PartialEq)]
pub struct OwnMascot {
    name: String,
    pixelated: bool,
    films: [Vec<PathBuf>; MascotState::KINDS],
}

impl OwnMascot {
    pub fn new(name: &str, pixelated: bool) -> Self {
        Self {
            name: name.to_owned(),
            pixelated,
            films: Default::default(),
        }
    }

    pub fn plays(&mut self, state: MascotState, films: Vec<PathBuf>) {
        self.films[state.kind()] = films;
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn films(&self, state: MascotState) -> &[PathBuf] {
        let films = &self.films[state.kind()];
        match instead_of(state) {
            Some(other) if films.is_empty() => self.films(other),
            _ => films,
        }
    }

    pub fn own_films(&self, state: MascotState) -> &[PathBuf] {
        &self.films[state.kind()]
    }

    pub fn kind(&self) -> Kind {
        Kind::Mascot {
            pixelated: self.pixelated,
        }
    }
}

fn instead_of(state: MascotState) -> Option<MascotState> {
    match state {
        MascotState::Idle => None,
        MascotState::Working => Some(MascotState::Thinking),
        MascotState::Offline => Some(MascotState::Sleeping),
        MascotState::Announcing => Some(MascotState::Done),
        MascotState::Thinking
        | MascotState::Waiting
        | MascotState::Done
        | MascotState::Sleeping
        | MascotState::Walking { .. }
        | MascotState::Held => Some(MascotState::Idle),
    }
}

fn id() -> Id {
    Id::unique("ferris-code-own-mascot")
}

pub fn wear(ctx: &Context, mascot: Worn) {
    ctx.data_mut(|data| data.insert_temp(id(), mascot));
}

pub(super) fn worn(ctx: &Context) -> Worn {
    ctx.data(|data| data.get_temp::<Worn>(id())).flatten()
}
