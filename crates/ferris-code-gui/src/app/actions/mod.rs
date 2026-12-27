pub(super) mod folders;
mod messages;
mod screens;

use std::path::Path;

use eframe::egui::{self, OpenUrl};

use common::{ClientRequest, PermissionMode};

use crate::app::FerrisCodeApp;
use crate::app::window::panels::details_shown;
use crate::platform::desktop::file_manager;
use crate::state::{Action, Dialog, PreviewKind, PreviewTab, SettingsPage, View};
use crate::ui::images::pictures;
use crate::views::side_panels::preview::side_input;

pub(super) const STUDIO: &str = "/studio ";

impl FerrisCodeApp {
    pub(super) fn show_folder(&mut self, folder: &Path) {
        if !file_manager::show(folder) {
            self.store.error = Some("This folder can't be opened.".into());
        }
    }

    pub(super) fn handle(&mut self, ctx: &egui::Context, actions: Vec<Action>) {
        if !actions.is_empty() {
            self.store.error = None;
        }
        for action in actions {
            match action {
                Action::NewSession => self.state.navigate(View::NewSession),
                Action::NewSessionIn(folder) => {
                    self.state.navigate(View::NewSession);
                    self.state.composer.leave_folder();
                    if let Some(folder) = folder {
                        self.open_folder(folder);
                    }
                }
                Action::OpenSession(id) => self.open_session(id),
                Action::SetKind(kind) => {
                    self.state.kind = kind;
                    let other_kind = self
                        .open_view_session()
                        .and_then(|id| self.store.session(id))
                        .is_some_and(|s| s.kind != kind);
                    if other_kind || self.state.view == View::Workspaces {
                        self.state.navigate(View::NewSession);
                    }
                }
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
                Action::Delete(sessions) => {
                    for session in sessions {
                        self.request(ClientRequest::DeleteSession(session));
                    }
                }
                Action::ShowFolder(folder) => self.show_folder(folder.as_ref()),
                Action::History { forward } => match self.state.step_history(forward) {
                    Some(View::Session(id)) if self.store.session(id).is_some() => {
                        self.open_session(id);
                    }
                    Some(View::Session(id)) => self.state.forget(id),
                    Some(View::Workspaces) => self.open_workspaces(),
                    Some(View::NewSession) | None => {}
                },
                Action::ToggleSidebar => {
                    let was_covered = self.leave_whole_panel();
                    self.state.sidebar.open = was_covered || !self.state.sidebar.open;
                }
                Action::ToggleDetails => {
                    if self.leave_whole_panel() {
                        self.state.details.open = true;
                        continue;
                    }
                    let window = ctx.content_rect().width();
                    let shown = details_shown(window, &self.state, self.preview_shown());
                    self.state.details.open = !shown;
                    if !shown && !details_shown(window, &self.state, self.preview_shown()) {
                        self.state.preview.open = false;
                    }
                }
                Action::TogglePreview => {
                    let Some(session) = self.open_view_session() else {
                        continue;
                    };
                    let known = self.state.preview.active_of(session).cloned();
                    if known.is_none() && self.code_session().is_none() {
                        self.open_aside();
                        continue;
                    }
                    if self.state.preview.is_shown_in(session) {
                        self.state.preview.open = false;
                        self.state.preview.whole_window = false;
                    } else {
                        let kind = PreviewKind::Changes;
                        let tab = known.unwrap_or(PreviewTab { session, kind });
                        self.state.show_preview(tab);
                    }
                }
                Action::OpenPreview(kind) => {
                    let Some(session) = self.open_view_session() else {
                        continue;
                    };
                    if let PreviewKind::File(path) = &kind {
                        self.request(self.reads_file(session, path));
                    }
                    self.state.show_preview(PreviewTab { session, kind });
                }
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
                Action::ToggleWholePanel => {
                    let whole = &mut self.state.preview.whole_window;
                    *whole = !*whole;
                }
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
                Action::OpenInProgram(path) => {
                    if !file_manager::open(path.as_ref()) {
                        self.store.error = Some("This file can't be opened.".into());
                    }
                }
                Action::ShowInFolder(path) => {
                    if !file_manager::show_file(path.as_ref()) {
                        self.store.error = Some("This folder can't be opened.".into());
                    }
                }
                Action::ToggleAsWritten(path) => {
                    let known = &mut self.state.preview.as_written;
                    if !known.remove(&path) {
                        known.insert(path);
                    }
                }
                Action::OpenStudio => self.open_studio(),
                Action::OpenWorkspaces => self.open_workspaces(),
                Action::DistrustFolder(folder) => {
                    self.state.composer.forget_folder(&folder);
                    self.request(ClientRequest::DistrustFolder(folder));
                }
                Action::RemoveWorkspace { folder, sessions } => {
                    for session in sessions {
                        self.request(ClientRequest::DeleteSession(session));
                    }
                    self.state.composer.forget_folder(&folder);
                    self.request(ClientRequest::DistrustFolder(folder));
                }
                Action::ReadDesigns => {
                    if let Some(session) = self.code_session() {
                        self.request(ClientRequest::ReadDesigns(session));
                    }
                }
                Action::Write(text) => {
                    self.leave_whole_panel();
                    self.state.composer.write(&text);
                    if text == STUDIO {
                        self.read_prompts();
                    }
                }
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
                Action::CloseLineNote(path) => {
                    let notes = &mut self.state.preview.notes;
                    let session = self.store.open_id();
                    let key = session.map(|session| (session, path));
                    if let Some(notes) = key.and_then(|key| notes.get_mut(&key)) {
                        notes.open = None;
                    }
                }
                Action::SendLineNote { path, version } => self.send_line_note(path, version),
                Action::ChooseReader { session, reader } => {
                    let draft = self.state.preview.drafts.entry(session).or_default();
                    draft.reader = reader;
                    ctx.memory_mut(|m| m.request_focus(side_input(session)));
                }
                Action::LookAtTeam { session, look } => {
                    let draft = self.state.preview.drafts.entry(session).or_default();
                    draft.team.turn_to(look);
                }
                Action::SendToTeam(session) => self.send_to_team(session),
                Action::SetAgentModel { kind, model } => {
                    self.state.composer.agents.set(kind, model);
                }
                Action::AskToUndo(message) => {
                    let open = self.store.open.as_ref();
                    self.state.dialog =
                        open.and_then(|open| Dialog::undo(open.summary.id, &open.details, message));
                }
                Action::Undo { session, message } => {
                    self.request(ClientRequest::UndoChanges { session, message });
                }
                Action::ToggleSearch => {
                    let search = &mut self.state.search;
                    search.open = !search.open;
                    if search.open {
                        search.query.clear();
                        search.selected = 0;
                        search.focus = true;
                    }
                }
                Action::OpenSettings(page) => {
                    let tab = self.state.providers_tab(&self.store);
                    let settings = &mut self.state.settings;
                    settings.open = true;
                    settings.usage_read = None;
                    if let Some(page) = page {
                        settings.page = page;
                        settings.back();
                        settings.tab = tab;
                    }
                    if self.state.settings.page.shows_prompts() {
                        self.read_prompts();
                    } else if self.state.settings.page == SettingsPage::McpServers {
                        self.read_servers();
                    }
                }
                Action::ShowMcp(page) => {
                    let open = Action::OpenSettings(Some(SettingsPage::McpServers));
                    self.handle(ctx, vec![open]);
                    self.state.settings.mcp = page;
                }
                Action::SaveMcpServer(draft) => {
                    let folder = self.state.folder(&self.store).map(str::to_owned);
                    self.request(ClientRequest::SaveMcpServer { folder, draft });
                }
                Action::RemoveMcpServer(name) => {
                    self.request(ClientRequest::RemoveMcpServer(name));
                }
                Action::SwitchMcpServer { name, on } => {
                    let folder = self.state.folder(&self.store).map(str::to_owned);
                    self.request(ClientRequest::SwitchMcpServer { folder, name, on });
                }
                Action::StartMcpServer(name) => {
                    let folder = self.state.folder(&self.store).map(str::to_owned);
                    self.request(ClientRequest::StartMcpServer { folder, name });
                }
                Action::SignInMcpServer { name, step } => {
                    let folder = self.state.folder(&self.store).map(str::to_owned);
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
                Action::Send => {
                    if let Some(words) = self.words_aside() {
                        if self.store.online() {
                            self.state.composer.text.clear();
                        }
                        self.start_aside(words);
                    } else if let Some(command) = self.typed_command() {
                        self.state.composer.text.clear();
                        let action = self.action_of(command);
                        self.handle(ctx, action.into_iter().collect());
                    } else {
                        self.send();
                    }
                }
                Action::Run(command) => {
                    let action = self.action_of(command);
                    self.handle(ctx, action.into_iter().collect());
                }
                Action::ReadPrompts => self.read_prompts(),
                Action::UpdateSearch(update) => self.request(ClientRequest::UpdateSearch(update)),
                Action::ForgetSearchKey(engine) => {
                    self.request(ClientRequest::ForgetSearchKey(engine));
                }
                Action::LockCommands(on) => self.request(ClientRequest::LockCommands(on)),
                Action::MakeTheme => self.start_own_theme(ctx),
                Action::RemoveTheme(id) => self.remove_theme(&id),
                Action::ShowThemes => {
                    let themes = self.state.appearance.library.prepared_folder();
                    if let Ok(themes) = themes.map(Path::to_owned) {
                        self.show_folder(&themes);
                    }
                }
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
                Action::Detach(i) => {
                    let files = &mut self.state.composer.attachments;
                    if i < files.len() {
                        files.remove(i);
                    }
                }
                Action::ToggleGroup(name) => {
                    if !self.state.collapsed_groups.remove(&name) {
                        self.state.collapsed_groups.insert(name);
                    }
                }
                Action::ToggleList(list) => {
                    if !self.state.hidden_lists.remove(&list) {
                        self.state.hidden_lists.insert(list);
                    }
                }
                Action::ToggleTool(key) => {
                    if !self.state.tool_toggles.remove(&key) {
                        self.state.tool_toggles.insert(key);
                    }
                }
                Action::ToggleThinking(session) => {
                    if !self.state.shown_thinking.remove(&session) {
                        self.state.shown_thinking.insert(session);
                    }
                }
                Action::Copy(text) => ctx.copy_text(text),
                Action::CopyConversation(session) => self.copying = Some(session),
                Action::Retry(session) => self.retry(session),
            }
        }
    }
}
