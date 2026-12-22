use std::path::Path;

use eframe::egui;

use common::{ClientRequest, FolderInfo, SessionId, Workspace};

use crate::app::RustCodeApp;
use crate::connection::Update;
use crate::state::View;
use crate::state::store::{Applied, Link};

impl RustCodeApp {
    pub(super) fn pump(&mut self, ctx: &egui::Context) {
        let now = ctx.input(|i| i.time);
        while let Some(update) = self.connection.try_recv() {
            match update {
                Update::Event(event) => match self.store.apply(event, now) {
                    Applied::Nothing => {}
                    Applied::Connected => self.connected(),
                    Applied::FolderRead(info) => self.folder_read(info),
                    Applied::SessionCreated(id) => self.session_created(id),
                },
                Update::Lost => self.lost(now),
                Update::Incompatible => self.store.set_link(Link::Incompatible, now),
            }
        }
    }

    pub(super) fn request(&mut self, request: ClientRequest) {
        if self.store.online() {
            self.connection.send(request);
        } else {
            self.store.error = Some("The service isn't connected, so nothing was changed.".into());
        }
    }

    pub(super) fn open_folder(&mut self, workspace: Workspace) {
        self.connection
            .send(ClientRequest::ReadFolder(workspace.folder.clone()));
        self.state.composer.open_folder(workspace);
    }

    pub(super) fn refresh_branches(&self) {
        if let Some(workspace) = &self.state.composer.workspace {
            self.connection
                .send(ClientRequest::ReadFolder(workspace.folder.clone()));
        }
    }

    fn connected(&mut self) {
        let composer = &mut self.state.composer;
        if self.store.model(&composer.model).is_none() {
            composer.model.clone_from(&self.store.default_model);
        }
        if composer.workspace.is_some() {
            self.refresh_branches();
        } else {
            let here = std::env::current_dir().unwrap_or_default();
            let here = here.to_string_lossy().into_owned();
            self.connection.send(ClientRequest::ReadFolder(here));
        }
        self.reopen_session();
    }

    fn reopen_session(&mut self) {
        while let View::Session(id) = self.state.view {
            if self.store.session(id).is_some() {
                self.connection.send(ClientRequest::OpenSession(id));
                return;
            }
            self.store.open = None;
            self.store.error = Some("That session is gone: the service was restarted.".into());
            self.state.forget(id);
        }
    }

    fn folder_read(&mut self, info: FolderInfo) {
        if self.state.composer.workspace.is_some() {
            self.state.composer.learn(&info.path, info.repository);
        } else if let Some(repository) = info.repository {
            let folder = repository.root.clone();
            self.state.composer.open_folder(Workspace {
                folder: folder.clone(),
                branch: None,
            });
            self.state.composer.learn(&folder, Some(repository));
        } else if let Some(workspace) = self.last_workspace() {
            self.open_folder(workspace);
        }
    }

    fn last_workspace(&self) -> Option<Workspace> {
        let recent = &self.state.composer.recent;
        let kept = recent.iter().find(|folder| Path::new(folder).is_dir());
        kept.map(|folder| Workspace {
            folder: folder.clone(),
            branch: None,
        })
        .or_else(|| self.store.sessions.iter().find_map(|s| s.workspace.clone()))
    }

    fn session_created(&mut self, id: SessionId) {
        self.open_session(id);
        if let Some(text) = self.pending_prompt.take() {
            self.send_prompt(id, text);
        }
    }

    fn lost(&mut self, now: f64) {
        self.store.lose_service(now);
        if let Some(text) = self.pending_prompt.take()
            && self.state.composer.text.is_empty()
        {
            self.state.composer.text = text;
        }
    }
}
