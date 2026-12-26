pub mod frame;
pub mod home;
pub mod popups;
pub mod session;
pub mod settings;
pub mod shared;
pub mod side_panels;
pub mod workspaces;

use common::{Choice, Release};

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

    pub fn unseen_release(&self) -> Option<&Release> {
        let newer = self.store.releases.newer.as_ref();
        newer.filter(|release| release.version != self.state.prefs.seen_release)
    }

    pub fn act(&mut self, action: Action) {
        self.actions.push(action);
    }
}
