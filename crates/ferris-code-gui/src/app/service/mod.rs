pub(crate) mod connection;
pub(super) mod notices;

use eframe::egui::{self, OpenUrl};

use common::{ClientRequest, FolderInfo, ProviderKind, SessionId, Workspace, design_of, is_design};

use crate::app::FerrisCodeApp;
use crate::app::actions::STUDIO;
use crate::app::service::connection::Update;
use crate::state::popups::notices::News;
use crate::state::side_panels::preview::site::is_web;
use crate::state::store::{Applied, Link};
use crate::state::{Dialog, FolderAnswer, McpPage, OwnForm, PreviewKind, PreviewTab, View};
use crate::ui::images::pictures;

impl FerrisCodeApp {
    pub(super) fn pump(&mut self, ctx: &egui::Context) {
        let now = ctx.input(|i| i.time);
        while let Some(update) = self.connection.try_recv() {
            match update {
                Update::Event(event) => match self.store.apply(*event, now) {
                    Applied::Nothing => {}
                    Applied::FilesChanged(id) => {
                        self.read_shown_files_again(id);
                        self.read_git_again();
                    }
                    Applied::GitDone { folder, done } => self.git_done(ctx, folder, done),
                    Applied::Connected => self.connected(),
                    Applied::FolderRead(info) => self.folder_read(info),
                    Applied::SessionCreated(id) => self.session_created(id),
                    Applied::AnswerReady(id) => {
                        self.announce(ctx, id, News::AnswerReady);
                        self.read_shown_files_again(id);
                        self.read_git_again();
                    }
                    Applied::AnswerNeeded(id) => {
                        if self.open_view_session() == Some(id) {
                            self.state.preview.whole_window = false;
                        }
                        self.announce(ctx, id, News::AnswerNeeded);
                    }
                    Applied::PlanProposed { session, plan } => {
                        let kind = PreviewKind::Plan(plan);
                        self.state.show_preview(PreviewTab { session, kind });
                    }
                    Applied::PageShown { session, address } => {
                        if is_web(&address) {
                            self.open_site(session, address);
                        } else {
                            self.open_file(session, address);
                        }
                    }
                    Applied::DesignsRead(session) => self.read_pages(session),
                    Applied::FileChanged(place) => pictures::forget(ctx, place.as_ref()),
                    Applied::PageWanted(session, wish) => self.page_wanted(session, wish),
                    Applied::SessionDeleted(id) => self.session_deleted(id),
                    Applied::AsideStarted { session, aside } => self.show_aside(session, aside),
                    Applied::OwnProviderSaved(kind) => self.provider_saved(kind),
                    Applied::OwnProviderRefused(why) => self.provider_refused(why),
                    Applied::McpServerSaved(name) => self.server_saved(name),
                    Applied::McpServerRefused(why) => self.server_refused(why),
                    Applied::SignInPage(page) => ctx.open_url(OpenUrl::new_tab(page)),
                    Applied::PlanEntered(name) => {
                        let knows = &mut self.state.prefs.knows_plans;
                        if !std::mem::replace(knows, true) && self.state.dialog.is_none() {
                            self.state.dialog = Some(Dialog::PlanInUse(name));
                        }
                    }
                    Applied::Refused => self.give_prompt_back(),
                },
                Update::Lost => self.lost(now),
                Update::Incompatible => self.store.set_link(Link::Incompatible, now),
            }
        }
    }

    fn read_shown_files_again(&self, session: SessionId) {
        for tab in self.state.preview.tabs_of(session) {
            match &tab.kind {
                PreviewKind::File(path) => {
                    self.connection.send(self.reads_file(session, path));
                }
                PreviewKind::Board => self.connection.send(ClientRequest::ReadDesigns(session)),
                _ => {}
            }
        }
    }

    pub(super) fn reads_file(&self, session: SessionId, path: &str) -> ClientRequest {
        ClientRequest::ReadFile {
            session,
            path: path.to_owned(),
            anywhere: self.state.preview.anywhere.contains(path),
        }
    }

    fn read_pages(&mut self, session: SessionId) {
        let Some(board) = self.state.preview.boards.get_mut(&session) else {
            return;
        };
        let designs = self.store.designs(session);
        board.list(designs);
        let guests: Vec<_> = board.guests().map(str::to_owned).collect();
        let changed = designs.iter().filter(|design| {
            let known = self.store.file(session, &design.path);
            let known = known.and_then(|file| file.as_ref().ok());
            known.is_none_or(|file| file.version != design.version)
        });
        let changed = changed.map(|design| design.path.as_str());
        for path in changed.chain(guests.iter().map(String::as_str)) {
            self.connection.send(self.reads_file(session, path));
        }
    }

    pub(super) fn open_board(&mut self, session: SessionId, path: Option<String>) {
        let kind = PreviewKind::Board;
        self.state.show_preview(PreviewTab { session, kind });
        if let Some(board) = self.state.preview.boards.get_mut(&session)
            && let Some(path) = path
        {
            let design = design_of(&path);
            if design.is_none() {
                board.add_guest(&path);
            }
            board.open(design.as_ref().unwrap_or(&path));
        }
        self.request(ClientRequest::ReadDesigns(session));
    }

    pub(super) fn show_file(&mut self, session: SessionId, path: String) {
        if is_design(&path) {
            return self.open_board(session, Some(path));
        }
        self.request(self.reads_file(session, &path));
        let kind = PreviewKind::File(path);
        self.state.show_preview(PreviewTab { session, kind });
    }

    pub(super) fn open_file(&mut self, session: SessionId, path: String) {
        if is_design(&path) {
            return self.open_board(session, Some(path));
        }
        self.state.preview.anywhere.insert(path.clone());
        self.request(self.reads_file(session, &path));
        let kind = PreviewKind::File(path);
        self.state.show_preview(PreviewTab { session, kind });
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
        self.read_workspaces_again();
        self.refresh_branches();
        self.agent_asked_for = None;
        self.servers_asked_for = None;
        self.git_asked_for = None;
        self.reopen_session();
    }

    fn provider_saved(&mut self, kind: ProviderKind) {
        let settings = &mut self.state.settings;
        if settings.own.as_ref().is_some_and(|form| form.waiting)
            && let Some(info) = self.store.provider(kind)
        {
            settings.edit(Some(kind), &info.base_url);
            settings.own = Some(OwnForm::of(info));
        }
    }

    fn provider_refused(&mut self, why: String) {
        if let Some(form) = &mut self.state.settings.own {
            form.waiting = false;
            form.problem = Some(why);
        }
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

    fn reopen_session(&mut self) {
        while let View::Session(id) = self.state.view {
            if self.store.session(id).is_some() {
                self.connection.send(ClientRequest::OpenSession(id));
                return;
            }
            self.store.error = Some("This session is no longer available.".into());
            self.state.forget(id);
        }
        self.store.open = None;
    }

    fn folder_read(&mut self, info: FolderInfo) {
        match self.state.composer.hear_about(info) {
            FolderAnswer::Settled => {
                self.read_workspaces_again();
                if self.state.composer.text.starts_with(STUDIO) {
                    self.read_prompts();
                }
            }
            FolderAnswer::NeedsTrust(workspace) => {
                self.state.dialog = Some(Dialog::Trust(workspace));
            }
            FolderAnswer::Missing => {
                self.store.error = Some("This folder no longer exists.".into());
            }
        }
    }

    fn read_workspaces_again(&self) {
        if self.state.view == View::Workspaces {
            self.connection.send(ClientRequest::ReadWorkspaces);
        }
    }

    fn session_created(&mut self, id: SessionId) {
        self.open_session(id);
        if let Some(written) = self.pending_prompt.take() {
            self.send_prompt(id, written);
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
        for desk in self.state.git.values_mut() {
            desk.working = None;
        }
        self.give_prompt_back();
    }

    fn give_prompt_back(&mut self) {
        if let Some(written) = self.pending_prompt.take() {
            self.state.give_back(written);
        }
    }
}
