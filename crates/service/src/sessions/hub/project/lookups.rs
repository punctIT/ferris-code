use std::path::Path;
use std::thread;

use agent::project::workspace::Boundary;
use agent::prompts::skills::Skills;
use agent::subagent::{Crew, OwnAgents};
use common::{FolderAccess, FolderInfo, Prompts, ServerEvent, SessionId};

use crate::project::files;
use crate::project::files::designs;
use crate::project::git::branches;
use crate::project::workspaces::{self, Used};
use crate::server::ClientId;
use crate::sessions::hub::Hub;

impl Hub {
    pub(super) fn look_up(
        &self,
        app: ClientId,
        look: impl FnOnce() -> ServerEvent + Send + 'static,
    ) {
        if let Some(events) = self.events_of(app) {
            thread::spawn(move || {
                let _ = events.send(look());
            });
        }
    }

    pub(in crate::sessions::hub) fn save_page(
        &self,
        app: ClientId,
        session: SessionId,
        path: String,
        text: String,
        version: u64,
    ) {
        let Some(folder) = self.folder_of(session) else {
            return;
        };
        self.look_up(app, move || ServerEvent::FileRead {
            session,
            file: files::save_page(&folder, &path, &text, version),
            path,
        });
    }

    pub(in crate::sessions::hub) fn read_designs(&self, app: ClientId, session: SessionId) {
        let Some(folder) = self.folder_of(session) else {
            return;
        };
        self.look_up(app, move || ServerEvent::DesignsRead {
            session,
            designs: designs::designs(&folder),
        });
    }

    pub(in crate::sessions::hub) fn read_file(
        &self,
        app: ClientId,
        session: SessionId,
        path: String,
        anywhere: bool,
    ) {
        let Some(folder) = self.folder_of(session) else {
            return;
        };
        self.look_up(app, move || ServerEvent::FileRead {
            session,
            file: files::read(&folder, &path, anywhere),
            path,
        });
    }

    pub(in crate::sessions::hub) fn read_folder(&self, app: ClientId, path: String) {
        let trusted = self.trust.trusted.clone();
        self.look_up(app, move || {
            let folder = Path::new(&path);
            let access = trusted.access(folder);
            let repository = match access {
                FolderAccess::Trusted => branches::read(folder),
                FolderAccess::Untrusted | FolderAccess::Missing => None,
            };
            ServerEvent::FolderRead(FolderInfo {
                path,
                access,
                repository,
            })
        });
    }

    pub(in crate::sessions::hub) fn read_workspaces(&self, app: ClientId) {
        let sessions = self.sessions.iter().map(|session| &session.summary);
        let used = sessions.filter(|summary| summary.parent.is_none());
        let used = used.filter_map(|summary| {
            Some(Used {
                folder: summary.workspace.as_ref()?.folder.clone(),
                session: Some((summary.id, self.archive.path(summary.id))),
            })
        });
        let (used, trusted) = (used.collect(), self.trust.trusted.clone());
        self.look_up(app, move || {
            ServerEvent::WorkspacesRead(workspaces::list(used, &trusted))
        });
    }

    pub(in crate::sessions::hub) fn distrust(&mut self, app: ClientId, folder: &str) {
        self.trust.remove(Path::new(folder));
        for allowed in [&mut self.commands, &mut self.tools, &mut self.sites] {
            allowed.forget(folder);
        }
        self.mcp.forget(folder);
        let left = self.sessions.iter().filter(|session| {
            let workspace = session.summary.workspace.as_ref();
            session.run.is_some() && workspace.is_some_and(|at| self.distrusts(&at.folder))
        });
        let left: Vec<SessionId> = left.map(|session| session.summary.id).collect();
        for session in left {
            self.interrupt(session);
        }
        self.servers_changed(None);
        self.read_workspaces(app);
    }

    pub(in crate::sessions::hub) fn read_prompts(&self, app: ClientId, folder: Option<String>) {
        let (trusted, home) = (self.trust.trusted.clone(), self.home.clone());
        self.look_up(app, move || {
            let project = folder.as_deref().map(Path::new);
            let project = project.filter(|path| trusted.access(path) == FolderAccess::Trusted);
            let project = project.and_then(|path| Boundary::new(path).ok());
            let (project, home) = (project.as_ref(), home.as_deref());
            let crew = Crew::new(None, None, OwnAgents::find(project, home));
            let prompts = Prompts {
                skills: Skills::find(project, home).for_user(),
                agents: crew.for_user(),
            };
            ServerEvent::PromptsRead { folder, prompts }
        });
    }
}
