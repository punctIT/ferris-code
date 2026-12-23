use eframe::egui::{self, OpenUrl};

use common::{AskId, AskReply, ClientRequest, PermissionMode, SessionId, SessionKind, WaitingId};

use crate::app::RustCodeApp;
use crate::app::panels::details_shown;
use crate::platform::file_manager;
use crate::state::{Action, Dialog, PreviewKind, PreviewTab, SettingsPage, View};

impl RustCodeApp {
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
        let session = self.code_session().filter(|_| self.store.online());
        let shown = session.and_then(|session| self.state.preview.agent_of(session));
        if let Some(agent) = shown.filter(|_| self.agent_asked_for != shown) {
            self.agent_asked_for = shown;
            self.connection.send(ClientRequest::OpenSession(agent));
        }
    }

    pub(super) fn send_prompt(&self, session: SessionId, text: String) {
        let how = self.state.composer.how_to_answer();
        self.connection
            .send(ClientRequest::SendPrompt { session, text, how });
    }

    pub(super) fn handle(&mut self, ctx: &egui::Context, actions: Vec<Action>) {
        if !actions.is_empty() {
            self.store.error = None;
        }
        for action in actions {
            match action {
                Action::NewSession => self.state.navigate(View::NewSession),
                Action::OpenSession(id) => self.open_session(id),
                Action::SetKind(kind) => {
                    self.state.kind = kind;
                    let other_kind = self
                        .open_view_session()
                        .and_then(|id| self.store.session(id))
                        .is_some_and(|s| s.kind != kind);
                    if other_kind {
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
                Action::Delete(id) => self.request(ClientRequest::DeleteSession(id)),
                Action::ShowFolder(folder) => {
                    if !file_manager::show(folder.as_ref()) {
                        self.store.error = Some("This folder can't be opened.".into());
                    }
                }
                Action::History { forward } => {
                    if let Some(View::Session(id)) = self.state.step_history(forward) {
                        if self.store.session(id).is_some() {
                            self.open_session(id);
                        } else {
                            self.state.forget(id);
                        }
                    }
                }
                Action::ToggleSidebar => self.state.sidebar.open = !self.state.sidebar.open,
                Action::ToggleDetails => {
                    let window = ctx.content_rect().width();
                    let shown = details_shown(window, &self.state, self.preview_shown());
                    self.state.details.open = !shown;
                    if !shown && !details_shown(window, &self.state, self.preview_shown()) {
                        self.state.preview.open = false;
                    }
                }
                Action::TogglePreview => {
                    let Some(session) = self.code_session() else {
                        continue;
                    };
                    let preview = &mut self.state.preview;
                    if preview.active_of(session).is_none() {
                        preview.show(PreviewTab {
                            session,
                            kind: PreviewKind::Changes,
                        });
                    } else {
                        preview.open = !preview.open;
                    }
                }
                Action::OpenPreview(kind) => {
                    let Some(session) = self.code_session() else {
                        continue;
                    };
                    if let PreviewKind::File(path) = &kind {
                        self.request(ClientRequest::ReadFile {
                            session,
                            path: path.clone(),
                        });
                    }
                    self.state.preview.show(PreviewTab { session, kind });
                }
                Action::ClosePreview(tab) => self.state.preview.close(&tab),
                Action::OpenLink(address) => self.open_link(ctx, address),
                Action::OpenSite(address) => {
                    if let Some(session) = self.code_session() {
                        self.open_site(session, address);
                    }
                }
                Action::OpenOutside(address) => ctx.open_url(OpenUrl::new_tab(address)),
                Action::StepInSite(step) => self.step_in_site(step),
                Action::StopProcess(process) => {
                    if let Some(session) = self.code_session() {
                        self.request(ClientRequest::StopProcess { session, process });
                    }
                }
                Action::StopAgent(id) => self.request(ClientRequest::Interrupt(id)),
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
                    settings.usage_due = 0.0;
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
                Action::SetZoom(zoom) => ctx.set_zoom_factor(zoom),
                Action::Quit => self.quit(ctx),
                Action::SetMode(mode) => self.set_mode(mode),
                Action::UpdateProvider(update) => {
                    self.request(ClientRequest::UpdateProvider(update));
                }
                Action::ForgetProviderKey(kind) => {
                    self.request(ClientRequest::ForgetProviderKey(kind));
                }
                Action::TestProvider(kind) => self.request(ClientRequest::TestProvider(kind)),
                Action::Send => match self.typed_command() {
                    Some(command) => {
                        self.state.composer.text.clear();
                        let action = self.action_of(command);
                        self.handle(ctx, action.into_iter().collect());
                    }
                    None => self.send(),
                },
                Action::Run(command) => {
                    let action = self.action_of(command);
                    self.handle(ctx, action.into_iter().collect());
                }
                Action::ReadPrompts => self.read_prompts(),
                Action::ReadUsage => self.connection.send(ClientRequest::ReadUsage),
                Action::Compact(session) => self.compact(session),
                Action::Interrupt => {
                    if let Some(id) = self.open_view_session() {
                        self.request(ClientRequest::Interrupt(id));
                    }
                }
                Action::SendWaiting(message) => {
                    if let Some(session) = self.open_view_session() {
                        self.request(ClientRequest::SendWaiting { session, message });
                    }
                }
                Action::EditWaiting(message) => self.edit_waiting(ctx, message),
                Action::DropWaiting(message) => {
                    if let Some(session) = self.open_view_session() {
                        self.request(ClientRequest::DropWaiting { session, message });
                    }
                }
                Action::Reply {
                    session,
                    ask,
                    reply,
                } => {
                    if let Some(mode) = self.mode_after(ask, &reply) {
                        self.state.composer.mode = mode;
                    }
                    self.request(ClientRequest::Reply {
                        session,
                        ask,
                        reply,
                    });
                }
                Action::SelectModel(id) => {
                    self.state.composer.favourite_model.clone_from(&id);
                    self.state.composer.model = id;
                }
                Action::SetThinking(on) => self.state.composer.without_thinking = !on,
                Action::NotYet(what) => self.state.dialog = Some(Dialog::NotYet(what)),
                Action::CycleMode => self.set_mode(self.state.composer.mode.next()),
                Action::Browse(pick) => self.asked = Some(pick),
                Action::OpenFolder(workspace) => self.open_folder(workspace),
                Action::LeaveFolder => self.state.composer.leave_folder(),
                Action::TrustFolder(workspace) => self.trust_folder(workspace),
                Action::SelectBranch(name) => {
                    if let Some(workspace) = &mut self.state.composer.workspace {
                        workspace.branch = Some(name);
                    }
                }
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
                Action::Copy(text) => ctx.copy_text(text),
                Action::Retry => self.retry(),
            }
        }
    }

    pub(super) fn send(&mut self) {
        if !self.store.online() {
            return;
        }
        let kind = self.state.kind;
        match self.state.view {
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
                let folder = workspace.as_ref().map(|w| w.folder.as_str());
                let Some(text) = self.state.composer.take_message(folder) else {
                    return;
                };
                self.request(ClientRequest::NewSession {
                    kind,
                    workspace,
                    title: title_from(&text),
                });
                self.pending_prompt = Some(text);
            }
            View::Session(id) => {
                let folder = self
                    .store
                    .session(id)
                    .and_then(|s| s.workspace.as_ref())
                    .map(|w| w.folder.as_str());
                if let Some(text) = self.state.composer.take_message(folder) {
                    self.send_prompt(id, text);
                }
            }
        }
    }

    fn edit_waiting(&mut self, ctx: &egui::Context, message: WaitingId) {
        let open = self.store.open.as_ref();
        if let Some(text) = open.and_then(|open| open.waiting_text(message)) {
            self.state.composer.take_back(text);
            self.handle(ctx, vec![Action::DropWaiting(message)]);
        }
    }

    fn set_mode(&mut self, mode: PermissionMode) {
        self.state.composer.mode = mode;
        if let Some(session) = self.code_session().filter(|_| self.busy()) {
            self.connection
                .send(ClientRequest::SetMode { session, mode });
        }
    }

    fn mode_after(&self, ask: AskId, reply: &AskReply) -> Option<PermissionMode> {
        let mut asks = self.store.open.iter().flat_map(|open| &open.asks);
        let known = asks.find(|known| known.id == ask)?;
        known.about.mode_after(reply)
    }

    fn compact(&mut self, session: SessionId) {
        if self.busy() {
            let why = "Wait for the answer, then summarize.";
            self.store.error = Some(why.into());
            return;
        }
        let how = self.state.composer.how_to_answer();
        self.request(ClientRequest::Compact { session, how });
    }

    fn retry(&mut self) {
        if !self.store.online() {
            return;
        }
        if let Some(session) = self.open_view_session().filter(|_| !self.busy()) {
            let how = self.state.composer.how_to_answer();
            self.connection.send(ClientRequest::Retry { session, how });
        }
    }
}

fn title_from(text: &str) -> String {
    const MAX: usize = 48;
    let line = text.lines().next().unwrap_or_default();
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
        assert_eq!(title_from("Explain `Vec` **now**."), "Explain Vec now.");
        let long = "Write a streaming client for the Gemini API with retries and backoff please";
        let t = title_from(long);
        assert!(t.ends_with('…'));
        assert!(t.chars().count() <= 49);
    }
}
