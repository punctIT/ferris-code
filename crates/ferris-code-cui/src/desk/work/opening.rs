use common::{ClientRequest, SessionId, SessionKind, Wanted};

use crate::desk::Desk;

impl Desk {
    pub(super) fn set_kind(&mut self, kind: SessionKind) {
        if self.kind == kind {
            return;
        }
        self.kind = kind;
        let before = std::mem::replace(&mut self.elsewhere, self.shown);
        match before.filter(|id| self.store.session(*id).is_some()) {
            Some(before) => self.show_session(before),
            None => self.leave_session(),
        }
    }

    pub(super) fn swap_kind(&mut self) {
        self.set_kind(self.other_kind());
    }

    pub(super) fn show_session(&mut self, id: SessionId) {
        let kind = self.store.session(id).map(|session| session.kind);
        if let Some(kind) = kind.filter(|kind| *kind != self.kind) {
            self.kind = kind;
            self.elsewhere = self.shown;
        }
        self.side = None;
        self.shown = Some(id);
        if self.store.open_id() != Some(id) {
            self.store.open = None;
        }
        self.request(ClientRequest::OpenSession(id));
        self.read_again();
        self.marks.something_changed();
    }

    pub(super) fn leave_session(&mut self) {
        if self.shown.take().is_some() {
            self.greeting.change();
        }
        self.side = None;
        self.store.open = None;
        self.read_again();
        self.marks.something_changed();
    }

    pub(super) fn look_into(&mut self, id: SessionId) {
        if self.store.opened(id).is_none() {
            self.store.agent = None;
        }
        self.side = Some(id);
        self.request(ClientRequest::OpenSession(id));
        self.marks.something_changed();
    }

    pub(super) fn go_back(&mut self) {
        if self.side.take().is_none() {
            self.leave_session();
        }
        self.marks.something_changed();
    }

    pub fn read_earlier(&mut self) {
        let id = self.side.or(self.shown);
        let open = id.and_then(|id| self.store.open_mut(id));
        let request = open.and_then(|open| open.ask_for_earlier(Wanted::OnePage));
        if let Some(request) = request {
            self.connection.send(request);
        }
    }

    pub(super) fn read_again(&mut self) {
        let folder = self.folder().map(str::to_owned);
        self.connection
            .send(ClientRequest::ReadPrompts(folder.clone()));
        self.connection.send(ClientRequest::ReadMcpServers(folder));
    }
}
