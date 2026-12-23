pub mod frame;
pub mod home;
pub mod popups;
pub mod session;
pub mod settings;
pub mod shared;
pub mod side_panels;
pub mod workspaces;

use common::Choice;

use crate::state::store::Store;
use crate::state::{Action, UiState};

pub struct ViewContext<'a> {
    pub store: &'a Store,
    pub state: &'a mut UiState,
    pub actions: &'a mut Vec<Action>,
    pub time: f64,
}

impl ViewContext<'_> {
    pub fn choice(&self) -> Choice {
        self.state.choice(self.store)
    }

    pub fn act(&mut self, action: Action) {
        self.actions.push(action);
    }
}
