use common::{ClientRequest, SessionId, SessionKind};

use crate::app::FerrisCodeApp;
use crate::app::actions::STUDIO;
use crate::state::{View, Written};

impl FerrisCodeApp {
    pub(in crate::app) fn send_prompt(&self, session: SessionId, written: Written) {
        self.connection.send(ClientRequest::SendPrompt {
            session,
            text: written.text,
            pictures: written.pictures,
            how: self.state.how_to_answer(&self.store),
        });
    }

    pub(in crate::app) fn send(&mut self) {
        if !self.store.online() {
            return;
        }
        let kind = self.state.kind;
        match self.state.view {
            View::Workspaces => {}
            View::NewSession => {
                if self.pending_prompt.is_some() {
                    return;
                }
                let workspace = self
                    .state
                    .composer
                    .workspace
                    .clone()
                    .filter(|_| kind == SessionKind::Code);
                let needs_folder = self.state.composer.text.starts_with(STUDIO);
                if workspace.is_none() && needs_folder {
                    let why = "Choose a folder first. The design is saved in it.";
                    self.store.error = Some(why.into());
                    return;
                }
                let folder = workspace.as_ref().map(|w| w.folder.as_str());
                let Some(written) = self.state.composer.take_message(folder) else {
                    return;
                };
                self.request(ClientRequest::NewSession {
                    kind,
                    workspace,
                    title: title_from(&written.text),
                });
                self.pending_prompt = Some(written);
            }
            View::Session(id) => {
                let folder = self
                    .store
                    .session(id)
                    .and_then(|s| s.workspace.as_ref())
                    .map(|w| w.folder.as_str());
                if let Some(written) = self.state.composer.take_message(folder) {
                    self.send_prompt(id, written);
                }
            }
        }
    }

    pub(in crate::app) fn compact(&mut self, session: SessionId) {
        if self.busy() {
            let why = "Wait for the answer, then summarize.";
            self.store.error = Some(why.into());
            return;
        }
        let how = self.state.how_to_answer(&self.store);
        self.request(ClientRequest::Compact { session, how });
    }

    pub(in crate::app) fn retry(&mut self, session: SessionId) {
        let known = self.store.session(session);
        let rests = known.is_some_and(|known| !known.activity.is_busy());
        if self.store.online() && rests {
            let how = self.state.how_to_answer(&self.store);
            self.connection.send(ClientRequest::Retry { session, how });
        }
    }
}

pub(super) fn title_from(text: &str) -> String {
    const MAX: usize = 48;
    let text = text.strip_prefix(STUDIO).unwrap_or(text);
    let line = text.lines().next().unwrap_or("A picture");
    let line = line.replace(['`', '*', '#'], "");
    let line = line.trim();
    if line.chars().count() <= MAX {
        return line.to_owned();
    }
    let mut cut: String = line.chars().take(MAX).collect();
    if let Some(space) = cut.rfind(' ').filter(|&i| i > MAX / 2) {
        cut.truncate(space);
    }
    let end = |c: char| c.is_whitespace() || c.is_ascii_punctuation();
    format!("{}…", cut.trim_end_matches(end))
}

#[cfg(test)]
mod tests {
    use super::title_from;

    #[test]
    fn titles_are_short() {
        assert_eq!(title_from("Fix the bug\nmore details"), "Fix the bug");
        assert_eq!(title_from(""), "A picture");
        assert_eq!(title_from("/studio a sign-in page"), "a sign-in page");
        assert_eq!(title_from("Explain `Vec` **now**."), "Explain Vec now.");
        let long = "Write a streaming client for the Gemini API with retries and backoff please";
        let t = title_from(long);
        assert!(t.ends_with('…'));
        assert!(t.chars().count() <= 49);
    }
}
