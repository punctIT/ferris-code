mod asides;
mod commands;
pub(super) mod file_picker;
mod in_git;
mod shortcuts;
mod side_talks;

use eframe::egui::{self, OpenUrl};

use common::{Choice, ClientRequest, PermissionMode, SessionId, SessionKind};

use crate::app::FerrisCodeApp;
use crate::app::window::panels::details_shown;
use crate::platform::desktop::file_manager;
use crate::state::{Action, Dialog, Pick, PreviewKind, PreviewTab, SettingsPage, View, Written};
use crate::ui::pictures;
use crate::views::side_panels::preview::side_input;

pub(super) const STUDIO: &str = "/studio ";

impl FerrisCodeApp {
    pub(super) fn open_session(&mut self, id: SessionId) {
        if self.store.open_id() != Some(id) {
            self.connection.send(ClientRequest::OpenSession(id));
        }
        if let Some(s) = self.store.session(id) {
            self.state.kind = s.kind;
        }
        self.state.navigate(View::Session(id));
    }

    pub(super) fn open_the_shown_agent(&mut self) {
        let session = self.open_view_session();
        let session = session.filter(|_| self.store.online());
        let shown = session.and_then(|session| self.state.preview.agent_of(session));
        if let Some(agent) = shown.filter(|_| self.agent_asked_for != shown) {
            self.agent_asked_for = shown;
            self.connection.send(ClientRequest::OpenSession(agent));
        }
    }

    pub(super) fn send_prompt(&self, session: SessionId, written: Written) {
        self.connection.send(ClientRequest::SendPrompt {
            session,
            text: written.text,
            pictures: written.pictures,
            how: self.state.how_to_answer(&self.store),
        });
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
                Action::ShowFolder(folder) => {
                    if !file_manager::show(folder.as_ref()) {
                        self.store.error = Some("This folder can't be opened.".into());
                    }
                }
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
                    let settings = &mut self.state.settings;
                    settings.open = true;
                    settings.usage_read = None;
                    if let Some(page) = page {
                        settings.page = page;
                        settings.back();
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
                Action::Retry(session) => self.retry(session),
            }
        }
    }

    fn leave_whole_panel(&mut self) -> bool {
        std::mem::take(&mut self.state.preview.whole_window)
    }

    fn open_workspaces(&mut self) {
        self.state.kind = SessionKind::Code;
        self.state.navigate(View::Workspaces);
        self.request(ClientRequest::ReadWorkspaces);
    }

    fn open_studio(&mut self) {
        self.state.kind = SessionKind::Code;
        self.state.navigate(View::NewSession);
        self.state.composer.write_command(STUDIO);
        self.read_prompts();
        if self.state.composer.workspace.is_none() {
            self.asked = Some(Pick::Workspace);
        }
    }

    pub(super) fn send(&mut self) {
        if !self.store.online() {
            return;
        }
        let kind = self.state.kind;
        match self.state.view {
            View::Workspaces => {}
            View::NewSession => {
                if self.pending_prompt.is_some() {
                    return;
                }
                let workspace = self
                    .state
                    .composer
                    .workspace
                    .clone()
                    .filter(|_| kind == SessionKind::Code);
                let needs_folder = self.state.composer.text.starts_with(STUDIO);
                if workspace.is_none() && needs_folder {
                    let why = "Choose a folder first. The design is saved in it.";
                    self.store.error = Some(why.into());
                    return;
                }
                let folder = workspace.as_ref().map(|w| w.folder.as_str());
                let Some(written) = self.state.composer.take_message(folder) else {
                    return;
                };
                self.request(ClientRequest::NewSession {
                    kind,
                    workspace,
                    title: title_from(&written.text),
                });
                self.pending_prompt = Some(written);
            }
            View::Session(id) => {
                let folder = self
                    .store
                    .session(id)
                    .and_then(|s| s.workspace.as_ref())
                    .map(|w| w.folder.as_str());
                if let Some(written) = self.state.composer.take_message(folder) {
                    self.send_prompt(id, written);
                }
            }
        }
    }

    fn set_mode(&mut self, mode: PermissionMode, as_usual: bool) {
        if mode.never_asks() && !self.state.prefs.knows_full_auto {
            self.state.dialog = Some(Dialog::FullAuto { as_usual });
        } else if as_usual {
            self.state.prefs.mode = mode;
            self.state.composer.usual.mode = mode;
        } else {
            self.choose(|choice| choice.mode = mode);
        }
    }

    fn choose(&mut self, change: impl FnOnce(&mut Choice)) {
        let View::Session(session) = self.state.view else {
            change(&mut self.state.composer.usual);
            return;
        };
        let mut choice = self.state.choice(&self.store);
        change(&mut choice);
        if self.store.online() {
            self.store.choose(session, &choice);
        }
        self.request(ClientRequest::Choose { session, choice });
    }

    fn compact(&mut self, session: SessionId) {
        if self.busy() {
            let why = "Wait for the answer, then summarize.";
            self.store.error = Some(why.into());
            return;
        }
        let how = self.state.how_to_answer(&self.store);
        self.request(ClientRequest::Compact { session, how });
    }

    fn retry(&mut self, session: SessionId) {
        let known = self.store.session(session);
        let rests = known.is_some_and(|known| !known.activity.is_busy());
        if self.store.online() && rests {
            let how = self.state.how_to_answer(&self.store);
            self.connection.send(ClientRequest::Retry { session, how });
        }
    }
}

fn title_from(text: &str) -> String {
    const MAX: usize = 48;
    let text = text.strip_prefix(STUDIO).unwrap_or(text);
    let line = text.lines().next().unwrap_or("A picture");
    let line = line.replace(['`', '*', '#'], "");
    let line = line.trim();
    if line.chars().count() <= MAX {
        return line.to_owned();
    }
    let mut cut: String = line.chars().take(MAX).collect();
    if let Some(space) = cut.rfind(' ').filter(|&i| i > MAX / 2) {
        cut.truncate(space);
    }
    let end = |c: char| c.is_whitespace() || c.is_ascii_punctuation();
    format!("{}…", cut.trim_end_matches(end))
}

#[cfg(test)]
mod tests {
    use super::title_from;

    #[test]
    fn titles_are_short() {
        assert_eq!(title_from("Fix the bug\nmore details"), "Fix the bug");
        assert_eq!(title_from(""), "A picture");
        assert_eq!(title_from("/studio a sign-in page"), "a sign-in page");
        assert_eq!(title_from("Explain `Vec` **now**."), "Explain Vec now.");
        let long = "Write a streaming client for the Gemini API with retries and backoff please";
        let t = title_from(long);
        assert!(t.ends_with('…'));
        assert!(t.chars().count() <= 49);
    }
}
