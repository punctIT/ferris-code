use common::SessionId;

use crate::state::UiState;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum View {
    NewSession,
    Workspaces,
    Session(SessionId),
}

impl UiState {
    pub fn navigate(&mut self, view: View) {
        if self.view == view {
            return;
        }
        if view == View::NewSession {
            self.greeting.change();
        }
        self.history.truncate(self.history_pos + 1);
        self.history.push(view);
        self.history_pos = self.history.len() - 1;
        self.turn_to(view);
    }

    fn turn_to(&mut self, view: View) {
        if self.view != view {
            self.drafts.turn(&mut self.composer, self.view, view);
            self.view = view;
            self.preview.whole_window = false;
        }
    }

    pub fn can_go_back(&self) -> bool {
        self.history_pos > 0
    }

    pub fn can_go_forward(&self) -> bool {
        self.history_pos + 1 < self.history.len()
    }

    pub fn step_history(&mut self, forward: bool) -> Option<View> {
        let pos = if forward {
            (self.history_pos + 1 < self.history.len()).then(|| self.history_pos + 1)?
        } else {
            self.history_pos.checked_sub(1)?
        };
        self.history_pos = pos;
        self.turn_to(self.history[pos]);
        Some(self.view)
    }

    pub fn forget(&mut self, id: SessionId) {
        let mut kept: Vec<View> = Vec::new();
        let mut place = 0;
        for (i, view) in self.history.iter().enumerate() {
            if *view != View::Session(id) && kept.last() != Some(view) {
                kept.push(*view);
            }
            if i == self.history_pos {
                place = kept.len().saturating_sub(1);
            }
        }
        if kept.is_empty() {
            kept.push(View::NewSession);
        }
        self.history = kept;
        self.history_pos = place;
        self.turn_to(self.history[place]);
        self.drafts.forget(id);
        self.preview.forget(id);
        self.dialog.take_if(|dialog| dialog.is_about(id));
    }
}
