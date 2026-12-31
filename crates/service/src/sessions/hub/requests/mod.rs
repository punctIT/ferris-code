pub(super) mod managing;
mod releases;
pub(super) mod serving;
mod signing_in;

use std::path::Path;

use common::{ClientRequest, ServerEvent};

use crate::project::files::designs;
use crate::server::ClientId;
use crate::sessions::hub::Hub;
use crate::sessions::hub::answering::Asked;
use crate::sessions::hub::publishing::To;

impl Hub {
    fn search_changed(&self, app: ClientId, done: Result<(), String>) {
        if let Err(problem) = done {
            self.complain(To::Only(app), None, problem);
        }
        self.emit(To::Everyone, &ServerEvent::Search(self.search.info()));
    }

    pub(super) fn answer_app(&mut self, app: ClientId, request: ClientRequest) {
        match request {
            ClientRequest::OpenSession(id) => self.open(app, id),
            ClientRequest::ReadEarlier {
                session,
                before,
                wanted,
            } => self.read_earlier(app, session, before, wanted),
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
            ClientRequest::SendPrompt {
                session,
                text,
                pictures,
                how,
            } if pictures.is_empty() => self.prompt(app, session, Asked::new(&text), &how),
            ClientRequest::SendPrompt {
                session,
                text,
                pictures,
                how,
            } => self.keep_pictures(app, session, text, pictures, how),
            ClientRequest::TellTeam {
                session,
                to,
                text,
                how,
            } => self.tell_team(app, session, to, &text, &how),
            ClientRequest::SendWaiting { session, message } => self.send_now(session, message),
            ClientRequest::DropWaiting { session, message } => {
                self.leave_line(session, message);
            }
            ClientRequest::Retry { session, how } => self.retry(app, session, &how),
            ClientRequest::Compact { session, how } => self.compact(app, session, &how),
            ClientRequest::Interrupt(id) => self.interrupt(id),
            ClientRequest::StartAside {
                session,
                title,
                text,
                how,
            } => self.start_aside(app, session, title, Asked::new(&text), &how),
            ClientRequest::Choose { session, choice } => self.choose(app, session, choice),
            ClientRequest::UndoChanges { session, message } => {
                self.undo_changes(app, session, message);
            }
            ClientRequest::StopProcess { session, process } => {
                self.stop_process(session, process);
            }
            ClientRequest::PageSeen { session, page } => self.page_seen(app, session, page),
            ClientRequest::ReadFolder(path) => self.read_folder(app, path),
            ClientRequest::TrustFolder(path) => {
                self.trust.add(Path::new(&path));
                self.read_folder(app, path);
            }
            ClientRequest::DistrustFolder(path) => self.distrust(app, &path),
            ClientRequest::ReadWorkspaces => self.read_workspaces(app),
            ClientRequest::ReadGit(folder) => self.read_git(app, folder),
            ClientRequest::WorkInGit { folder, work } => self.work_in_git(app, folder, work),
            ClientRequest::ReadPrompts(folder) => self.read_prompts(app, folder),
            ClientRequest::ReadFile {
                session,
                path,
                anywhere,
            } => self.read_file(app, session, path, anywhere),
            ClientRequest::SavePage {
                session,
                path,
                text,
                version,
            } => self.save_page(app, session, path, text, version),
            ClientRequest::ReadDesigns(session) => self.read_designs(app, session),
            ClientRequest::PlaceDesign { session, path, at } => {
                if let Some(folder) = self.folder_of(session) {
                    designs::place(&folder, &path, at);
                }
            }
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
            ClientRequest::SignInProvider { kind, step } => self.sign_in(app, kind, step),
            ClientRequest::SaveOwnProvider(draft) => match self.providers.save_own(draft) {
                Ok((kind, check)) => {
                    self.start(check.into_iter().collect());
                    self.publish_providers();
                    self.emit(To::Only(app), &ServerEvent::OwnProviderSaved(kind));
                }
                Err(problem) => {
                    self.emit(To::Only(app), &ServerEvent::OwnProviderRefused(problem));
                }
            },
            ClientRequest::RemoveOwnProvider(kind) => {
                if let Err(problem) = self.providers.remove_own(kind) {
                    self.complain(To::Only(app), None, problem);
                }
                self.publish_providers();
            }
            ClientRequest::UpdateSearch(update) => {
                let done = self.search.update(update);
                self.search_changed(app, done);
            }
            ClientRequest::ForgetSearchKey(engine) => {
                let done = self.search.forget_key(engine);
                self.search_changed(app, done);
            }
            ClientRequest::LockCommands(on) => {
                self.lock.turn(on);
                self.emit(To::Everyone, &ServerEvent::Lock(self.lock.info()));
            }
            ClientRequest::AllowAgentModels(allowed) => {
                self.agent_models.allow(allowed);
                self.emit(To::Everyone, &ServerEvent::AgentModels(allowed));
            }
            ClientRequest::WatchReleases(on) => {
                self.releases.watch(on);
                self.publish_releases();
            }
            ClientRequest::LookForRelease => self.look_for_release(),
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
            ClientRequest::SignInMcpServer { folder, name, step } => {
                self.sign_in_server(app, folder.as_deref(), &name, step);
            }
        }
    }
}
