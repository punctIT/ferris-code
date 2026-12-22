use std::path::Path;

use common::ClientRequest;

use crate::server::ClientId;
use crate::sessions::hub::Hub;
use crate::sessions::hub::publishing::To;

impl Hub {
    pub(super) fn answer_app(&mut self, app: ClientId, request: ClientRequest) {
        match request {
            ClientRequest::OpenSession(id) => self.open(app, id),
            ClientRequest::RenameSession { session, title } => self.rename(app, session, &title),
            ClientRequest::PinSession { session, pinned } => self.pin(app, session, pinned),
            ClientRequest::DeleteSession(id) => self.delete(app, id),
            ClientRequest::Reply {
                session,
                ask,
                reply,
            } => self.reply(session, ask, reply),
            ClientRequest::NewSession {
                kind,
                workspace,
                title,
            } => self.create(app, kind, workspace, title),
            ClientRequest::SendPrompt { session, text, how } => {
                self.prompt(app, session, &text, &how)
            }
            ClientRequest::SendWaiting { session, message } => self.send_now(session, message),
            ClientRequest::DropWaiting { session, message } => {
                self.leave_line(session, message);
            }
            ClientRequest::Retry { session, how } => self.retry(app, session, &how),
            ClientRequest::Compact { session, how } => self.compact(app, session, &how),
            ClientRequest::Interrupt(id) => self.interrupt(id),
            ClientRequest::SetMode { session, mode } => self.set_mode(session, mode),
            ClientRequest::UndoChanges { session, message } => {
                self.undo_changes(app, session, message);
            }
            ClientRequest::StopProcess { session, process } => {
                self.stop_process(session, process);
            }
            ClientRequest::ReadFolder(path) => self.read_folder(app, path),
            ClientRequest::TrustFolder(path) => {
                self.trust.add(Path::new(&path));
                self.read_folder(app, path);
            }
            ClientRequest::ReadPrompts(folder) => self.read_prompts(app, folder),
            ClientRequest::ReadFile { session, path } => self.read_file(app, session, path),
            ClientRequest::UpdateProvider(update) => {
                match self.providers.update(update) {
                    Ok(check) => self.start(check.into_iter().collect()),
                    Err(problem) => self.complain(To::Only(app), None, problem),
                }
                self.publish_providers();
            }
            ClientRequest::ForgetProviderKey(kind) => {
                match self.providers.forget_key(kind) {
                    Ok(check) => self.start(check.into_iter().collect()),
                    Err(problem) => self.complain(To::Only(app), None, problem),
                }
                self.publish_providers();
            }
            ClientRequest::TestProvider(kind) => {
                let check = self.providers.check(kind);
                self.start(check.into_iter().collect());
                self.publish_providers();
            }
            ClientRequest::ReadUsage => self.publish_usage(To::Only(app)),
            ClientRequest::ReadMcpServers(folder) => self.read_servers(folder.as_deref()),
            ClientRequest::SaveMcpServer { folder, draft } => {
                self.save_server(app, folder.as_deref(), draft);
            }
            ClientRequest::RemoveMcpServer(name) => self.remove_server(app, &name),
            ClientRequest::SwitchMcpServer { folder, name, on } => {
                self.switch_server(folder.as_deref(), name, on);
            }
            ClientRequest::StartMcpServer { folder, name } => {
                self.start_server(folder.as_deref(), &name);
            }
        }
    }
}
