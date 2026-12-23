use eframe::egui;

use common::{ClientRequest, FolderInfo, SessionId, Workspace};

use crate::app::RustCodeApp;
use crate::connection::Update;
use crate::state::notices::News;
use crate::state::store::{Applied, Link};
use crate::state::{Dialog, FolderAnswer, McpPage, PreviewKind, PreviewTab, View};

impl RustCodeApp {
    pub(super) fn pump(&mut self, ctx: &egui::Context) {
        let now = ctx.input(|i| i.time);
        while let Some(update) = self.connection.try_recv() {
            match update {
                Update::Event(event) => match self.store.apply(*event, now) {
                    Applied::Nothing => {}
                    Applied::FilesChanged(id) => self.read_shown_files_again(id),
                    Applied::Connected => self.connected(),
                    Applied::ModelsChanged => self.choose_model(),
                    Applied::FolderRead(info) => self.folder_read(info),
                    Applied::SessionCreated(id) => self.session_created(id),
                    Applied::AnswerReady(id) => self.announce(ctx, id, News::AnswerReady),
                    Applied::AnswerNeeded(id) => self.announce(ctx, id, News::AnswerNeeded),
                    Applied::PlanProposed { session, plan } => {
                        let kind = PreviewKind::Plan(plan);
                        self.state.preview.show(PreviewTab { session, kind });
                    }
                    Applied::PageShown { session, address } => self.open_site(session, address),
                    Applied::SessionDeleted(id) => self.session_deleted(id),
                    Applied::McpServerSaved(name) => self.server_saved(name),
                    Applied::McpServerRefused(why) => self.server_refused(why),
                    Applied::Refused => self.give_prompt_back(),
                },
                Update::Lost => self.lost(now),
                Update::Incompatible => self.store.set_link(Link::Incompatible, now),
            }
        }
    }

    fn read_shown_files_again(&self, session: SessionId) {
        for tab in self.state.preview.tabs_of(session) {
            if let PreviewKind::File(path) = &tab.kind {
                let path = path.clone();
                self.connection
                    .send(ClientRequest::ReadFile { session, path });
            }
        }
    }

    pub(super) fn request(&mut self, request: ClientRequest) {
        if self.store.online() {
            self.connection.send(request);
        } else {
            self.store.error = Some("Service unavailable. Nothing was changed.".into());
        }
    }

    pub(super) fn open_folder(&mut self, workspace: Workspace) {
        self.request(ClientRequest::ReadFolder(workspace.folder.clone()));
        self.state.composer.opening = Some(workspace);
    }

    pub(super) fn trust_folder(&mut self, workspace: Workspace) {
        self.request(ClientRequest::TrustFolder(workspace.folder.clone()));
        self.state.composer.opening = Some(workspace);
    }

    pub(super) fn refresh_branches(&self) {
        if let Some(workspace) = &self.state.composer.workspace {
            self.connection
                .send(ClientRequest::ReadFolder(workspace.folder.clone()));
        }
    }

    fn connected(&mut self) {
        self.choose_model();
        self.refresh_branches();
        self.agent_asked_for = None;
        self.servers_asked_for = None;
        self.reopen_session();
    }

    fn server_saved(&mut self, name: String) {
        if matches!(&self.state.settings.mcp, McpPage::Form(form) if form.waiting) {
            self.state.settings.mcp = McpPage::Server(name);
        }
    }

    fn server_refused(&mut self, why: String) {
        if let McpPage::Form(form) = &mut self.state.settings.mcp {
            form.waiting = false;
            form.problem = Some(why);
        }
    }

    pub(super) fn read_servers(&mut self) {
        let folder = self.state.folder(&self.store).map(str::to_owned);
        self.connection
            .send(ClientRequest::ReadMcpServers(folder.clone()));
        self.servers_asked_for = Some(folder);
    }

    pub(super) fn read_servers_of_a_new_folder(&mut self) {
        if !self.store.online() {
            return;
        }
        let folder = self.state.folder(&self.store);
        let known = self.servers_asked_for.as_ref();
        if known.is_none_or(|known| known.as_deref() != folder) {
            self.read_servers();
        }
    }

    fn choose_model(&mut self) {
        let composer = &mut self.state.composer;
        let favourite = self.store.model(&composer.favourite_model);
        composer.model = favourite.filter(|model| model.available).map_or_else(
            || self.store.default_model.clone(),
            |model| model.id.clone(),
        );
    }

    fn reopen_session(&mut self) {
        while let View::Session(id) = self.state.view {
            if self.store.session(id).is_some() {
                self.connection.send(ClientRequest::OpenSession(id));
                return;
            }
            self.store.open = None;
            self.store.error = Some("This session is no longer available.".into());
            self.state.forget(id);
        }
    }

    fn folder_read(&mut self, info: FolderInfo) {
        match self.state.composer.hear_about(info) {
            FolderAnswer::Settled => {}
            FolderAnswer::NeedsTrust(workspace) => {
                self.state.dialog = Some(Dialog::Trust(workspace));
            }
            FolderAnswer::Missing => {
                self.store.error = Some("This folder no longer exists.".into());
            }
        }
    }

    fn session_created(&mut self, id: SessionId) {
        self.open_session(id);
        if let Some(text) = self.pending_prompt.take() {
            self.send_prompt(id, text);
        }
    }

    fn session_deleted(&mut self, id: SessionId) {
        let shown = self.open_view_session() == Some(id);
        self.state.forget(id);
        if shown {
            self.state.navigate(View::NewSession);
        }
    }

    fn lost(&mut self, now: f64) {
        self.server_refused("Service unavailable. Nothing was saved.".into());
        self.store.lose_service(now);
        self.state.composer.opening = None;
        self.give_prompt_back();
    }

    fn give_prompt_back(&mut self) {
        if let Some(text) = self.pending_prompt.take()
            && self.state.composer.text.is_empty()
        {
            self.state.composer.text = text;
        }
    }
}
