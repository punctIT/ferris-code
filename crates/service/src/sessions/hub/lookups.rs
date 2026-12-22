use std::path::Path;
use std::thread;

use agent::skills::Skills;
use agent::subagent::{Crew, OwnAgents};
use agent::workspace::Boundary;
use common::{FolderAccess, FolderInfo, Prompts, ServerEvent, SessionId};

use crate::project::{branches, files};
use crate::server::ClientId;
use crate::sessions::hub::Hub;

impl Hub {
    fn look_up(&self, app: ClientId, look: impl FnOnce() -> ServerEvent + Send + 'static) {
        if let Some(events) = self.events_of(app) {
            thread::spawn(move || {
                let _ = events.send(look());
            });
        }
    }

    pub(super) fn read_file(&self, app: ClientId, session: SessionId, path: String) {
        let known = self.session(session);
        let workspace = known.and_then(|s| s.summary.workspace.as_ref());
        let Some(folder) = workspace.map(|workspace| workspace.folder.clone()) else {
            return;
        };
        self.look_up(app, move || match files::read(&folder, &path) {
            Ok(file) => ServerEvent::FileRead { session, file },
            Err(message) => ServerEvent::Error {
                session: Some(session),
                message,
            },
        });
    }

    pub(super) fn read_folder(&self, app: ClientId, path: String) {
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

    pub(super) fn read_prompts(&self, app: ClientId, folder: Option<String>) {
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
