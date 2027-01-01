use std::path::Path;

use common::{ClientRequest, SessionId};

use crate::app::FerrisCodeApp;
use crate::platform::desktop::file_manager;

const NO_FOLDER: &str = "This folder can't be opened.";
const NO_FILE: &str = "This file can't be opened.";

impl FerrisCodeApp {
    pub(in crate::app::actions) fn folder_now(&self) -> Option<String> {
        self.state.folder(&self.store).map(str::to_owned)
    }

    pub(in crate::app) fn show_folder(&mut self, folder: &Path) {
        if !file_manager::show(folder) {
            self.store.error = Some(NO_FOLDER.into());
        }
    }

    pub(in crate::app::actions) fn show_in_folder(&mut self, file: &str) {
        if !file_manager::show_file(file.as_ref()) {
            self.store.error = Some(NO_FOLDER.into());
        }
    }

    pub(in crate::app::actions) fn open_in_program(&mut self, file: &str) {
        if !file_manager::open(file.as_ref()) {
            self.store.error = Some(NO_FILE.into());
        }
    }

    pub(in crate::app::actions) fn show_themes(&mut self) {
        let themes = self.state.appearance.library.prepared_folder();
        if let Ok(themes) = themes.map(Path::to_owned) {
            self.show_folder(&themes);
        }
    }

    pub(in crate::app::actions) fn delete(&mut self, sessions: Vec<SessionId>) {
        for session in sessions {
            self.request(ClientRequest::DeleteSession(session));
        }
    }

    pub(in crate::app::actions) fn distrust(&mut self, folder: String) {
        self.state.composer.forget_folder(&folder);
        self.request(ClientRequest::DistrustFolder(folder));
    }

    pub(in crate::app::actions) fn remove_workspace(
        &mut self,
        folder: String,
        sessions: Vec<SessionId>,
    ) {
        self.delete(sessions);
        self.distrust(folder);
    }
}
