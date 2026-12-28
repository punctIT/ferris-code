use common::{ClientRequest, SessionId, SessionKind, Workspace};

use crate::app::FerrisCodeApp;
use crate::app::actions::STUDIO;
use crate::state::{Pick, View};

impl FerrisCodeApp {
    pub(in crate::app) fn open_session(&mut self, id: SessionId) {
        if self.store.open_id() != Some(id) {
            self.connection.send(ClientRequest::OpenSession(id));
        }
        if let Some(s) = self.store.session(id) {
            self.state.kind = s.kind;
        }
        self.state.navigate(View::Session(id));
    }

    pub(in crate::app) fn open_the_shown_agent(&mut self) {
        let session = self.open_view_session();
        let session = session.filter(|_| self.store.online());
        let shown = session.and_then(|session| self.state.preview.agent_of(session));
        if let Some(agent) = shown.filter(|_| self.agent_asked_for != shown) {
            self.agent_asked_for = shown;
            self.connection.send(ClientRequest::OpenSession(agent));
        }
    }

    pub(in crate::app::actions) fn new_session_in(&mut self, folder: Option<Workspace>) {
        self.state.navigate(View::NewSession);
        self.state.composer.leave_folder();
        if let Some(folder) = folder {
            self.open_folder(folder);
        }
    }

    pub(in crate::app::actions) fn set_kind(&mut self, kind: SessionKind) {
        self.state.kind = kind;
        let shown = self.open_view_session();
        let shown = shown.and_then(|id| self.store.session(id));
        if shown.is_some_and(|s| s.kind != kind) || self.state.view == View::Workspaces {
            self.state.navigate(View::NewSession);
        }
    }

    pub(in crate::app::actions) fn step_in_history(&mut self, forward: bool) {
        match self.state.step_history(forward) {
            Some(View::Session(id)) if self.store.session(id).is_some() => self.open_session(id),
            Some(View::Session(id)) => self.state.forget(id),
            Some(View::Workspaces) => self.open_workspaces(),
            Some(View::NewSession) | None => {}
        }
    }

    pub(in crate::app::actions) fn open_workspaces(&mut self) {
        self.state.kind = SessionKind::Code;
        self.state.navigate(View::Workspaces);
        self.request(ClientRequest::ReadWorkspaces);
    }

    pub(in crate::app::actions) fn open_studio(&mut self) {
        self.state.kind = SessionKind::Code;
        self.state.navigate(View::NewSession);
        self.state.composer.write_command(STUDIO);
        self.read_prompts();
        if self.state.composer.workspace.is_none() {
            self.asked = Some(Pick::Workspace);
        }
    }
}
