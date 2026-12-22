use eframe::egui;

use common::{ClientRequest, Role, SessionId, SessionKind};

use crate::app::RustCodeApp;
use crate::app::panels::details_have_room;
use crate::state::{Action, PreviewKind, PreviewTab, View};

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

    pub(super) fn send_prompt(&self, session: SessionId, text: String) {
        let c = &self.state.composer;
        self.connection.send(ClientRequest::SendPrompt {
            session,
            text,
            model: c.model.clone(),
            mode: c.mode,
        });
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
                    let shown = self.state.details.open
                        && details_have_room(window, &self.state, self.preview_shown());
                    self.state.details.open = !shown;
                    if self.state.details.open && !self.both_fit(ctx) {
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
                    if self.state.preview.open && !self.both_fit(ctx) {
                        self.state.details.open = false;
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
                    if !self.both_fit(ctx) {
                        self.state.details.open = false;
                    }
                }
                Action::ClosePreview(tab) => self.state.preview.close(&tab),
                Action::StopProcess(process) => {
                    if let Some(session) = self.code_session() {
                        self.request(ClientRequest::StopProcess { session, process });
                    }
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
                    if let Some(page) = page {
                        settings.page = page;
                        settings.edit(None, "");
                    }
                }
                Action::SetZoom(zoom) => ctx.set_zoom_factor(zoom),
                Action::Quit => self.quit(ctx),
                Action::SetMode(mode) => self.state.composer.mode = mode,
                Action::UpdateProvider(update) => {
                    self.request(ClientRequest::UpdateProvider(update));
                }
                Action::ForgetProviderKey(kind) => {
                    self.request(ClientRequest::ForgetProviderKey(kind));
                }
                Action::TestProvider(kind) => self.request(ClientRequest::TestProvider(kind)),
                Action::Send => self.send(),
                Action::Interrupt => {
                    if let Some(id) = self.open_view_session() {
                        self.request(ClientRequest::Interrupt(id));
                    }
                }
                Action::SelectModel(id) => self.state.composer.model = id,
                Action::CycleMode => self.state.composer.mode = self.state.composer.mode.next(),
                Action::Browse(pick) => self.asked = Some(pick),
                Action::OpenFolder(workspace) => self.open_folder(workspace),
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
                if self.busy() {
                    return;
                }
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

    fn retry(&mut self) {
        if !self.store.online() {
            return;
        }
        let Some(open) = self.store.open.as_ref() else {
            return;
        };
        if open.is_busy() {
            return;
        }
        if let Some(last) = open.messages.iter().rev().find(|m| m.role == Role::User) {
            self.send_prompt(open.summary.id, last.plain_text());
        }
    }
}

fn title_from(text: &str) -> String {
    const MAX: usize = 48;
    let line = text.lines().next().unwrap_or_default().trim();
    if line.chars().count() <= MAX {
        return line.to_owned();
    }
    let mut cut: String = line.chars().take(MAX).collect();
    if let Some(space) = cut.rfind(' ').filter(|&i| i > MAX / 2) {
        cut.truncate(space);
    }
    format!("{}…", cut.trim_end())
}

#[cfg(test)]
mod tests {
    use super::title_from;

    #[test]
    fn titles_are_short() {
        assert_eq!(title_from("Fix the bug\nmore details"), "Fix the bug");
        let long = "Write a streaming client for the Gemini API with retries and backoff please";
        let t = title_from(long);
        assert!(t.ends_with('…'));
        assert!(t.chars().count() <= 49);
    }
}
