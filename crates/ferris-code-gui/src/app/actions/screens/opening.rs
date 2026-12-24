use common::{ClientRequest, SessionId, SessionKind};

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

    pub(in crate::app::actions) fn leave_whole_panel(&mut self) -> bool {
        std::mem::take(&mut self.state.preview.whole_window)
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
