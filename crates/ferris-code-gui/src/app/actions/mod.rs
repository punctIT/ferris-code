pub(super) mod folders;
mod messages;
mod screens;

use std::collections::HashSet;
use std::hash::Hash;

use eframe::egui::{self, OpenUrl};

use common::{ClientRequest, PermissionMode};

use crate::app::FerrisCodeApp;
use crate::state::{Action, Dialog, View};
use crate::ui::images::pictures;

pub(super) use common::client::words::STUDIO;

impl FerrisCodeApp {
    pub(super) fn handle(&mut self, ctx: &egui::Context, actions: Vec<Action>) {
        if !actions.is_empty() {
            self.store.error = None;
        }
        for action in actions {
            match action {
                Action::NewSession => self.state.navigate(View::NewSession),
                Action::NewSessionIn(folder) => self.new_session_in(folder),
                Action::OpenSession(id) => self.open_session(id),
                Action::SetKind(kind) => self.set_kind(kind),
                Action::AskToRename(id) => {
                    self.state.dialog = self.store.session(id).map(Dialog::rename);
                }
                Action::Rename { session, title } => {
                    self.request(ClientRequest::RenameSession { session, title });
                }
                Action::Pin { session, pinned } => {
                    self.request(ClientRequest::PinSession { session, pinned });
                }
                Action::AskToDelete(id) => {
                    self.state.dialog = self.store.session(id).map(Dialog::delete);
                }
                Action::Ask(dialog) => self.state.dialog = Some(dialog),
                Action::Delete(sessions) => self.delete(sessions),
                Action::ShowFolder(folder) => self.show_folder(folder.as_ref()),
                Action::History { forward } => self.step_in_history(forward),
                Action::ToggleSidebar => self.turn_sidebar(),
                Action::ToggleDetails => self.turn_details(ctx),
                Action::TogglePreview => self.turn_preview(),
                Action::OpenPreview(kind) => self.open_preview(kind),
                Action::ShowFile(path) => {
                    if let Some(session) = self.code_session() {
                        self.show_file(session, path);
                    }
                }
                Action::OpenBoard(path) => {
                    if let Some(session) = self.code_session() {
                        self.open_board(session, path);
                    }
                }
                Action::ToggleWholePanel => self.turn_whole_panel(),
                Action::ClosePreview(tab) => self.state.preview.close(&tab),
                Action::OpenLink(address) => self.open_link(ctx, address),
                Action::OpenSite(address) => {
                    if let Some(session) = self.code_session() {
                        self.open_site(session, address);
                    }
                }
                Action::OpenOutside(address) => ctx.open_url(OpenUrl::new_tab(address)),
                Action::OpenAnywhere(path) => {
                    if let Some(session) = self.code_session() {
                        self.open_file(session, path);
                    }
                }
                Action::OpenInProgram(path) => self.open_in_program(&path),
                Action::ShowInFolder(path) => self.show_in_folder(&path),
                Action::ToggleAsWritten(path) => turn(&mut self.state.preview.as_written, path),
                Action::OpenStudio => self.open_studio(),
                Action::OpenWorkspaces => self.open_workspaces(),
                Action::DistrustFolder(folder) => self.distrust(folder),
                Action::RemoveWorkspace { folder, sessions } => {
                    self.remove_workspace(folder, sessions)
                }
                Action::ReadDesigns => {
                    if let Some(session) = self.code_session() {
                        self.request(ClientRequest::ReadDesigns(session));
                    }
                }
                Action::Write(text) => self.write_for_the_user(&text),
                Action::StepInSite(step) => self.step_in_site(step),
                Action::StopProcess(process) => {
                    if let Some(session) = self.code_session() {
                        self.request(ClientRequest::StopProcess { session, process });
                    }
                }
                Action::StopAgent(id) => self.request(ClientRequest::Interrupt(id)),
                Action::OpenAside => self.open_aside(),
                Action::NewAside => self.start_aside(String::new()),
                Action::SendInSide(id) => self.send_in_side(id),
                Action::CloseLineNote(path) => self.close_line_note(path),
                Action::SendLineNote { path, version } => self.send_line_note(path, version),
                Action::ChooseReader { session, reader } => {
                    self.choose_reader(ctx, session, reader)
                }
                Action::LookAtTeam { session, look } => self.look_at_team(session, look),
                Action::SendToTeam(session) => self.send_to_team(session),
                Action::SetAgentModel { kind, model } => {
                    self.state.composer.agents.set(kind, model);
                }
                Action::AskToUndo(message) => self.ask_to_undo(message),
                Action::Undo { session, message } => {
                    self.request(ClientRequest::UndoChanges { session, message });
                }
                Action::ToggleSearch => self.turn_search(),
                Action::OpenSettings(page) => self.open_settings(page),
                Action::ShowMcp(page) => self.show_mcp(page),
                Action::SaveMcpServer(draft) => {
                    let folder = self.folder_now();
                    self.request(ClientRequest::SaveMcpServer { folder, draft });
                }
                Action::RemoveMcpServer(name) => {
                    self.request(ClientRequest::RemoveMcpServer(name));
                }
                Action::SwitchMcpServer { name, on } => {
                    let folder = self.folder_now();
                    self.request(ClientRequest::SwitchMcpServer { folder, name, on });
                }
                Action::StartMcpServer(name) => {
                    let folder = self.folder_now();
                    self.request(ClientRequest::StartMcpServer { folder, name });
                }
                Action::SignInMcpServer { name, step } => {
                    let folder = self.folder_now();
                    self.request(ClientRequest::SignInMcpServer { folder, name, step });
                }
                Action::SetZoom(zoom) => ctx.set_zoom_factor(zoom),
                Action::Quit => self.quit(ctx),
                Action::SetMode(mode) => self.set_mode(mode, false),
                Action::UpdateProvider(update) => {
                    self.request(ClientRequest::UpdateProvider(update));
                }
                Action::ForgetProviderKey(kind) => {
                    self.request(ClientRequest::ForgetProviderKey(kind));
                }
                Action::TestProvider(kind) => self.request(ClientRequest::TestProvider(kind)),
                Action::SignInProvider { kind, step } => {
                    self.request(ClientRequest::SignInProvider { kind, step });
                }
                Action::SaveOwnProvider(draft) => {
                    self.request(ClientRequest::SaveOwnProvider(draft));
                }
                Action::RemoveOwnProvider(kind) => {
                    self.request(ClientRequest::RemoveOwnProvider(kind));
                }
                Action::Send => self.send_what_is_typed(ctx),
                Action::Run(command) => self.run(ctx, command),
                Action::ReadPrompts => self.read_prompts(),
                Action::UpdateSearch(update) => self.request(ClientRequest::UpdateSearch(update)),
                Action::ForgetSearchKey(engine) => {
                    self.request(ClientRequest::ForgetSearchKey(engine));
                }
                Action::LockCommands(on) => self.request(ClientRequest::LockCommands(on)),
                Action::MakeTheme => self.start_own_theme(ctx),
                Action::RemoveTheme(id) => self.remove_theme(&id),
                Action::ShowThemes => self.show_themes(),
                Action::WatchReleases(on) => self.request(ClientRequest::WatchReleases(on)),
                Action::LookForRelease => self.request(ClientRequest::LookForRelease),
                Action::AllowAgentModels(allowed) => {
                    self.request(ClientRequest::AllowAgentModels(allowed));
                }
                Action::ReadUsage => self.connection.send(ClientRequest::ReadUsage),
                Action::Compact(session) => self.compact(session),
                Action::Interrupt => {
                    if let Some(id) = self.open_view_session() {
                        self.request(ClientRequest::Interrupt(id));
                    }
                }
                Action::SendWaiting { session, message } => {
                    self.request(ClientRequest::SendWaiting { session, message });
                }
                Action::EditWaiting { session, message } => {
                    self.edit_waiting(ctx, session, message);
                }
                Action::DropWaiting { session, message } => {
                    self.request(ClientRequest::DropWaiting { session, message });
                }
                Action::Reply {
                    session,
                    ask,
                    reply,
                } => self.request(ClientRequest::Reply {
                    session,
                    ask,
                    reply,
                }),
                Action::SelectModel(id) => self.choose(|choice| choice.model = id),
                Action::SetUsualModel(id) => self.state.composer.usual.model = id,
                Action::SetUsualMode(mode) => self.set_mode(mode, true),
                Action::AllowFullAuto { as_usual } => {
                    self.state.prefs.knows_full_auto = true;
                    self.set_mode(PermissionMode::FullAuto, as_usual);
                }
                Action::SetThinking(on) => self.choose(|choice| choice.thinking = on),
                Action::SetEffort(effort) => self.choose(|choice| {
                    choice.thinking = true;
                    choice.effort = effort;
                }),
                Action::NotYet(what) => self.state.dialog = Some(Dialog::NotYet(what)),
                Action::CycleMode => self.choose(|choice| choice.mode = choice.mode.next()),
                Action::Browse(pick) => self.asked = Some(pick),
                Action::PastePicture(image) => self.picker.paste(ctx, image),
                Action::ShowPicture(picture) => {
                    self.state.dialog = Some(Dialog::Picture(picture));
                }
                Action::SavePicture(picture) => self.saving = Some(picture),
                Action::CopyPicture(picture) => {
                    if let Some(from) = pictures::path_of(ctx, &picture) {
                        self.picker.copy(ctx, from);
                    }
                }
                Action::OpenFolder(workspace) => self.open_folder(workspace),
                Action::LeaveFolder => self.state.composer.leave_folder(),
                Action::TrustFolder(workspace) => self.trust_folder(workspace),
                Action::WorkInGit(folder, work) => self.work_in_git(folder, work),
                Action::RefreshBranches => self.refresh_branches(),
                Action::Detach(i) => self.detach(i),
                Action::ToggleGroup(name) => turn(&mut self.state.collapsed_groups, name),
                Action::ToggleList(list) => {
                    if !self.state.hidden_lists.remove(&list) {
                        self.state.hidden_lists.insert(list);
                    }
                }
                Action::ToggleTool(key) => turn(&mut self.state.tool_toggles, key),
                Action::ToggleThinking(session) => turn(&mut self.state.shown_thinking, session),
                Action::Copy(text) => ctx.copy_text(text),
                Action::CopyConversation(session) => self.copying = Some(session),
                Action::Retry(session) => self.retry(session),
            }
        }
    }
}

fn turn<T: Eq + Hash>(set: &mut HashSet<T>, item: T) {
    if !set.remove(&item) {
        set.insert(item);
    }
}
