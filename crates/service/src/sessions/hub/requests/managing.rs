use std::path::Path;

use common::{FolderAccess, ServerEvent, SessionId, SessionKind, SessionSummary, Workspace};

use crate::server::ClientId;
use crate::sessions::hub::Hub;
use crate::sessions::hub::publishing::To;
use crate::sessions::session::Session;
use crate::sessions::session::archive::{Header, Talk};
use crate::storage::log;

const LONGEST_TITLE: usize = 120;

impl Hub {
    pub(in crate::sessions::hub) fn create(
        &mut self,
        app: ClientId,
        kind: SessionKind,
        workspace: Option<Workspace>,
        title: String,
    ) {
        let workspace = workspace.filter(|_| kind == SessionKind::Code);
        if let Some(workspace) = &workspace
            && let Some(problem) = self.refusal(&workspace.folder)
        {
            self.complain(To::Only(app), None, problem.into());
            return;
        }
        let header = Header::new(kind, title, workspace);
        let (id, saved) = self.archive.create(&header);
        let mut session = Session::new(id, header, Some(Talk::default()));
        session.kit = self.kit(id);
        let summary = session.summary.clone();
        self.sessions.insert(0, session);
        self.emit(To::Only(app), &ServerEvent::SessionCreated(summary));
        self.emit(To::Others(app), &ServerEvent::Sessions(self.summaries()));
        if let Err(err) = saved {
            self.not_saved(id, &err);
        }
    }

    pub(in crate::sessions::hub) fn distrusts(&self, folder: &str) -> bool {
        self.trust.trusted.access(Path::new(folder)) == FolderAccess::Untrusted
    }

    pub(in crate::sessions::hub) fn refusal(&self, folder: &str) -> Option<&'static str> {
        match self.trust.trusted.access(Path::new(folder)) {
            FolderAccess::Trusted => None,
            FolderAccess::Untrusted => {
                Some("Choose this folder again and confirm that you trust it.")
            }
            FolderAccess::Missing => Some("This folder no longer exists."),
        }
    }

    pub(in crate::sessions::hub) fn rename(&mut self, app: ClientId, id: SessionId, title: &str) {
        let title: String = title.split_whitespace().collect::<Vec<_>>().join(" ");
        let title: String = title.chars().take(LONGEST_TITLE).collect();
        if !title.is_empty() {
            self.change(To::Only(app), id, |summary| summary.title = title);
        }
    }

    pub(in crate::sessions::hub) fn pin(&mut self, app: ClientId, id: SessionId, pinned: bool) {
        self.change(To::Only(app), id, |summary| summary.pinned = pinned);
    }

    pub(in crate::sessions::hub) fn change(
        &mut self,
        app: To,
        id: SessionId,
        change: impl FnOnce(&mut SessionSummary),
    ) {
        let Some(place) = self.sessions.iter().position(|s| s.summary.id == id) else {
            return;
        };
        let session = &mut self.sessions[place];
        let before = session.summary.clone();
        change(&mut session.summary);
        if session.summary == before {
            return;
        }
        if let Err(err) = self.archive.update(id, &session.header()) {
            session.summary = before;
            log::line(&format!("Session {} can't be changed: {err}", id.0));
            let problem = format!("This change can't be saved: {err}");
            self.complain(app, None, problem);
        }
        let changed = ServerEvent::SessionChanged(self.sessions[place].summary.clone());
        self.emit(To::Everyone, &changed);
    }

    pub(in crate::sessions::hub) fn parent_of(&self, id: SessionId) -> Option<SessionId> {
        self.session(id)?.summary.parent
    }

    pub(in crate::sessions::hub) fn children_of(&self, id: SessionId) -> Vec<SessionId> {
        let children = self.sessions.iter();
        let children = children.filter(|s| s.summary.parent == Some(id));
        children.map(|s| s.summary.id).collect()
    }

    pub(in crate::sessions::hub) fn delete(&mut self, app: ClientId, id: SessionId) {
        let Some(place) = self.sessions.iter().position(|s| s.summary.id == id) else {
            self.emit(To::Only(app), &ServerEvent::SessionDeleted(id));
            return;
        };
        if let Some(run) = self.sessions[place].run.take() {
            run.stop();
        }
        if self.parent_of(id).is_none() {
            self.sessions[place].kit.commands.stop_all();
        }
        for child in self.children_of(id) {
            self.delete(app, child);
        }
        if let Err(err) = self.archive.delete(id) {
            log::line(&format!("Session {} can't be deleted: {err}", id.0));
            let problem = format!("This session can't be deleted: {err}");
            self.complain(To::Only(app), None, problem);
            return;
        }
        self.sessions.retain(|s| s.summary.id != id);
        self.opened.retain(|known| *known != id);
        self.emit(To::Everyone, &ServerEvent::SessionDeleted(id));
    }
}
