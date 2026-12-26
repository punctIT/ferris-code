use common::{ClientRequest, SessionId, design_of, is_design};

use crate::app::FerrisCodeApp;
use crate::state::{PreviewKind, PreviewTab};

impl FerrisCodeApp {
    pub(super) fn read_shown_files_again(&self, session: SessionId) {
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

    pub(in crate::app) fn keep_only_shown_files(&mut self) {
        let shown = self.open_view_session();
        if self.store.online() && self.files_asked_for != shown {
            self.files_asked_for = shown;
            self.agent_asked_for = None;
            if let Some(session) = shown {
                self.read_shown_files_again(session);
                let agent = &mut self.store.agent;
                agent.take_if(|agent| agent.summary.parent != shown);
            }
        }
        let preview = &self.state.preview;
        self.store
            .files
            .retain(|(session, path), _| preview.needs_file(*session, path, shown));
    }

    pub(in crate::app) fn reads_file(&self, session: SessionId, path: &str) -> ClientRequest {
        ClientRequest::ReadFile {
            session,
            path: path.to_owned(),
            anywhere: self.state.preview.anywhere.contains(path),
        }
    }

    pub(super) fn read_pages(&mut self, session: SessionId) {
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

    pub(in crate::app) fn open_board(&mut self, session: SessionId, path: Option<String>) {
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

    pub(in crate::app) fn show_file(&mut self, session: SessionId, path: String) {
        if is_design(&path) {
            return self.open_board(session, Some(path));
        }
        self.request(self.reads_file(session, &path));
        let kind = PreviewKind::File(path);
        self.state.show_preview(PreviewTab { session, kind });
    }

    pub(in crate::app) fn open_file(&mut self, session: SessionId, path: String) {
        if is_design(&path) {
            return self.open_board(session, Some(path));
        }
        self.state.preview.anywhere.insert(path.clone());
        self.request(self.reads_file(session, &path));
        let kind = PreviewKind::File(path);
        self.state.show_preview(PreviewTab { session, kind });
    }
}
