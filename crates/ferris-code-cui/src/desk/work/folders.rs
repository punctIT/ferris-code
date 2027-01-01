use common::{ClientRequest, FolderAccess, FolderInfo, SessionKind, SignInStep, Workspace};

use crate::desk::{Action, Desk, Dialog};

impl Desk {
    pub(super) fn open_folder(&mut self, folder: String) {
        self.set_kind(SessionKind::Code);
        self.leave_session();
        let branch = None;
        if self.request(ClientRequest::ReadFolder(folder.clone())) {
            self.opening = Some(Workspace { folder, branch });
        }
    }

    pub(super) fn trust(&mut self, workspace: Workspace) {
        let folder = workspace.folder.clone();
        if self.request(ClientRequest::TrustFolder(folder)) {
            self.opening = Some(workspace);
        }
    }

    pub(super) fn leave_folder(&mut self) {
        self.workspace = None;
        self.read_again();
        self.marks.something_changed();
    }

    pub(super) fn folder_read(&mut self, info: FolderInfo) {
        let branch = info.repository.and_then(|repository| repository.branch);
        let wanted = self.opening.take_if(|wanted| wanted.folder == info.path);
        let Some(wanted) = wanted else {
            let known = self.workspace.as_mut();
            if let Some(known) = known.filter(|known| known.folder == info.path) {
                known.branch = branch;
            }
            return;
        };
        match info.access {
            FolderAccess::Trusted => {
                self.workspace = Some(Workspace { branch, ..wanted });
                self.read_again();
            }
            FolderAccess::Untrusted => {
                self.wishes.push_back(Action::Ask(Dialog::Trust(wanted)));
            }
            FolderAccess::Missing => self.say("This folder no longer exists."),
        }
    }

    pub(super) fn switch_server(&mut self, name: String, on: bool) {
        let folder = self.folder().map(str::to_owned);
        self.request(ClientRequest::SwitchMcpServer { folder, name, on });
    }

    pub(super) fn start_server(&mut self, name: String) {
        let folder = self.folder().map(str::to_owned);
        self.request(ClientRequest::StartMcpServer { folder, name });
    }

    pub(super) fn sign_in_server(&mut self, name: String) {
        let folder = self.folder().map(str::to_owned);
        self.request(ClientRequest::SignInMcpServer {
            folder,
            name,
            step: SignInStep::Start,
        });
    }
}
