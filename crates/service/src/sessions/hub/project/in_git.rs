use std::path::Path;

use common::{GitWork, ServerEvent, SessionId};

use crate::project::git;
use crate::project::git::branches;
use crate::server::ClientId;
use crate::sessions::hub::publishing::To;
use crate::sessions::hub::{Hub, News};

impl Hub {
    pub(in crate::sessions::hub) fn read_git(&self, app: ClientId, folder: String) {
        if let Some(problem) = self.refusal(&folder) {
            let state = Err(problem.to_owned());
            self.emit(To::Only(app), &ServerEvent::GitRead { folder, state });
            return;
        }
        self.look_up(app, move || {
            let state = git::read(Path::new(&folder));
            ServerEvent::GitRead { folder, state }
        });
    }

    pub(in crate::sessions::hub) fn work_in_git(
        &self,
        app: ClientId,
        folder: String,
        work: GitWork,
    ) {
        let moves = matches!(work, GitWork::StartBranch(_) | GitWork::SwitchTo(_));
        let refusal = self.refusal(&folder).or_else(|| {
            let busy = moves && self.is_at_work_in(&folder);
            busy.then_some("The agent is working in this folder. Wait until it is done.")
        });
        if let Some(problem) = refusal {
            let done = Err(problem.to_owned());
            self.emit(To::Only(app), &ServerEvent::GitDone { folder, done });
            return;
        }
        let tell = self.tell.clone();
        self.look_up(app, move || {
            let done = git::work(Path::new(&folder), &work);
            let _ = tell.send(News::GitWorked(folder.clone()));
            ServerEvent::GitDone { folder, done }
        });
    }

    fn is_at_work_in(&self, folder: &str) -> bool {
        let busy = self.sessions.iter().filter(|session| session.run.is_some());
        busy.filter_map(|session| session.summary.workspace.as_ref())
            .any(|workspace| Path::new(&workspace.folder) == Path::new(folder))
    }

    pub(in crate::sessions::hub) fn learn_branches(&mut self, folder: &str) {
        let here = self.sessions.iter().filter(|session| {
            let workspace = session.summary.workspace.as_ref();
            workspace.is_some_and(|workspace| workspace.folder == folder)
        });
        let here: Vec<SessionId> = here.map(|session| session.summary.id).collect();
        for id in here {
            self.learn_branch(id);
        }
    }

    pub(in crate::sessions::hub) fn learn_branch(&mut self, id: SessionId) {
        let known = self.session(id).and_then(|s| s.summary.workspace.as_ref());
        let Some(known) = known else {
            return;
        };
        let folder = Path::new(&known.folder);
        if !folder.is_absolute() || !folder.is_dir() {
            return;
        }
        let now = branches::current(folder);
        if known.branch != now {
            self.change(To::Everyone, id, |summary| {
                if let Some(workspace) = &mut summary.workspace {
                    workspace.branch = now;
                }
            });
        }
    }
}
