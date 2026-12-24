use eframe::egui::{self, Event, OpenUrl};

use common::{ClientRequest, GitDone, GitWork};

use crate::app::FerrisCodeApp;
use crate::state::PreviewKind;

impl FerrisCodeApp {
    fn git_folder_shown(&self) -> Option<String> {
        let session = self.code_session()?;
        let preview = &self.state.preview;
        let tab = preview.active_of(session).filter(|_| preview.open)?;
        let workspace = self.store.session(session)?.workspace.as_ref()?;
        (tab.kind == PreviewKind::Git).then(|| workspace.folder.clone())
    }

    pub(in crate::app) fn read_git_again(&self) {
        if let Some(folder) = self.git_folder_shown() {
            self.connection.send(ClientRequest::ReadGit(folder));
        }
    }

    pub(in crate::app) fn keep_git(&mut self, ctx: &egui::Context) {
        if !self.store.online() {
            return;
        }
        let shown = self.git_folder_shown();
        let came_back = |event: &Event| *event == Event::WindowFocused(true);
        if shown != self.git_asked_for {
            self.git_asked_for = shown;
            self.read_git_again();
        } else if shown.is_some() && ctx.input(|i| i.events.iter().any(came_back)) {
            self.read_git_again();
        }
    }

    pub(in crate::app::actions) fn work_in_git(&mut self, folder: String, work: GitWork) {
        if self.store.online() {
            let desk = self.state.git.entry(folder.clone()).or_default();
            desk.begin(work.clone());
        }
        self.request(ClientRequest::WorkInGit { folder, work });
    }

    pub(in crate::app) fn git_done(
        &mut self,
        ctx: &egui::Context,
        folder: String,
        done: Result<GitDone, String>,
    ) {
        let shown = self.git_folder_shown().as_ref() == Some(&folder);
        let desk = self.state.git.entry(folder).or_default();
        if let Some(page) = desk.hear(done) {
            ctx.open_url(OpenUrl::new_tab(page));
        }
        if !shown && let Some(Err(problem)) = desk.told.take() {
            self.store.error = Some(problem);
        }
        self.read_git_again();
        self.refresh_branches();
    }
}
