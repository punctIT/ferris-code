mod agents;
pub mod composer;
pub mod connection;
pub mod conversation;
pub mod details;
pub mod dialogs;
pub mod home;
pub mod notices;
mod output;
mod plans;
pub mod preview;
pub mod requests;
pub mod search;
pub mod session_menu;
pub mod settings;
pub mod sidebar;
pub mod titlebar;

use crate::state::store::Store;
use crate::state::{Action, UiState};

pub struct ViewContext<'a> {
    pub store: &'a Store,
    pub state: &'a mut UiState,
    pub actions: &'a mut Vec<Action>,
    pub time: f64,
}

impl ViewContext<'_> {
    pub fn act(&mut self, action: Action) {
        self.actions.push(action);
    }
}
