//! Aplicația: ține backend-ul, datele și starea interfeței, așază panourile și execută
//! acțiunile cerute de ecrane.

use eframe::egui::{
    self, Align2, CentralPanel, CursorIcon, Frame, Id, Key, KeyboardShortcut, Modifiers, Popup,
    Rect, ResizeDirection, RichText, Sense, ViewportCommand,
};

use common::{ClientRequest, Role, SessionId, SessionKind};

use crate::anim::{self, Drawer, Edge, Padding};
use crate::backend::Backend;
use crate::backend::mock::MockBackend;
use crate::mascot;
use crate::state::{Action, PreviewKind, PreviewState, PreviewTab, UiState, View};
use crate::store::{Applied, Store};
use crate::theme::{self, color};
use crate::views::titlebar::{self, Widths};
use crate::views::{self, Ctx, conversation, details, empty, preview, settings, sidebar};

pub struct RustCodeApp {
    backend: Box<dyn Backend>,
    store: Store,
    state: UiState,
    /// Primul mesaj al unei sesiuni noi, trimis după ce backend-ul confirmă sesiunea.
    pending_prompt: Option<String>,
}

impl RustCodeApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        theme::install(&cc.egui_ctx);
        if !mascot::install(cc) {
            eprintln!("rust-code: no wgpu renderer, Ferris is drawn flat");
        }
        let ctx = cc.egui_ctx.clone();
        let backend = MockBackend::spawn(Box::new(move || ctx.request_repaint()));
        backend.send(ClientRequest::Hello);
        Self {
            backend: Box::new(backend),
            store: Store::default(),
            state: UiState::default(),
            pending_prompt: None,
        }
    }

    /// Citește tot ce a trimis backend-ul.
    fn pump(&mut self, ctx: &egui::Context) {
        let now = ctx.input(|i| i.time);
        while let Some(event) = self.backend.try_recv() {
            if let Applied::SessionCreated(id) = self.store.apply(event, now) {
                self.open_session(id);
                if let Some(text) = self.pending_prompt.take() {
                    self.send_prompt(id, text);
                }
            }
        }
    }

    fn open_session(&mut self, id: SessionId) {
        if self.store.open_id() != Some(id) {
            self.backend.send(ClientRequest::OpenSession(id));
        }
        if let Some(s) = self.store.session(id) {
            self.state.kind = s.kind;
        }
        self.state.navigate(View::Session(id));
    }

    fn send_prompt(&self, session: SessionId, text: String) {
        let c = &self.state.composer;
        self.backend.send(ClientRequest::SendPrompt {
            session,
            text,
            model: c.model.clone(),
            mode: c.mode,
        });
    }

    fn open_view_session(&self) -> Option<SessionId> {
        match self.state.view {
            View::Session(id) => Some(id),
            View::NewSession => None,
        }
    }

    /// Sesiunea de cod deschisă acum (panourile din dreapta sunt doar pentru ele).
    fn code_session(&self) -> Option<SessionId> {
        self.open_view_session().filter(|id| {
            self.store
                .session(*id)
                .is_some_and(|s| s.kind == SessionKind::Code)
        })
    }

    /// Încap și detaliile, și previzualizarea, lăsând loc conversației? Dacă nu,
    /// deschiderea unuia îl închide pe celălalt.
    fn both_fit(&self, ctx: &egui::Context) -> bool {
        let sidebar = if self.state.sidebar_open {
            sidebar::WIDTH
        } else {
            0.0
        };
        let need = sidebar + details::WIDTH + PreviewState::MIN_WIDTH + CENTER_MIN;
        ctx.content_rect().width() >= need
    }

    fn busy(&self) -> bool {
        self.store
            .open
            .as_ref()
            .is_some_and(|o| Some(o.summary.id) == self.open_view_session() && o.is_busy())
    }

    /// Scurtăturile de tastatură, transformate în acțiuni.
    fn shortcuts(&self, ctx: &egui::Context, actions: &mut Vec<Action>) {
        let cmd = |key| KeyboardShortcut::new(Modifiers::COMMAND, key);
        ctx.input_mut(|i| {
            for (shortcut, action) in [
                (cmd(Key::K), Action::ToggleSearch),
                (cmd(Key::N), Action::NewSession),
                (cmd(Key::B), Action::ToggleSidebar),
                (cmd(Key::Comma), Action::OpenSettings),
                (
                    KeyboardShortcut::new(Modifiers::SHIFT, Key::Tab),
                    Action::CycleMode,
                ),
            ] {
                if i.consume_shortcut(&shortcut) {
                    actions.push(action);
                }
            }
            if i.consume_shortcut(&cmd(Key::Q)) {
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }
        });
        // Esc oprește agentul doar dacă nu închide altceva (un meniu, setările)
        if self.busy()
            && !self.state.settings_open
            && !Popup::is_any_open(ctx)
            && ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape))
        {
            actions.push(Action::Interrupt);
        }
    }

    fn handle(&mut self, ctx: &egui::Context, actions: Vec<Action>) {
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
                Action::ToggleSidebar => self.state.sidebar_open = !self.state.sidebar_open,
                Action::ToggleDetails => {
                    self.state.details_open = !self.state.details_open;
                    if self.state.details_open && !self.both_fit(ctx) {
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
                        self.state.details_open = false;
                    }
                }
                Action::OpenPreview(kind) => {
                    let Some(session) = self.code_session() else {
                        continue;
                    };
                    if let PreviewKind::File(path) = &kind {
                        // mereu din nou: fișierul se poate fi schimbat între timp
                        self.backend.send(ClientRequest::ReadFile {
                            session,
                            path: path.clone(),
                        });
                    }
                    self.state.preview.show(PreviewTab { session, kind });
                    if !self.both_fit(ctx) {
                        self.state.details_open = false;
                    }
                }
                Action::ClosePreview(tab) => self.state.preview.close(&tab),
                Action::StopProcess(process) => {
                    if let Some(session) = self.code_session() {
                        self.backend
                            .send(ClientRequest::StopProcess { session, process });
                    }
                }
                Action::ToggleSearch => {
                    self.state.search_open = !self.state.search_open;
                    if self.state.search_open {
                        self.state.sidebar_open = true;
                    } else {
                        self.state.search.clear();
                    }
                }
                Action::OpenSettings => self.state.settings_open = true,
                Action::Send => self.send(),
                Action::Interrupt => {
                    if let Some(id) = self.open_view_session() {
                        self.backend.send(ClientRequest::Interrupt(id));
                    }
                }
                Action::SelectModel(id) => self.state.composer.model = id,
                Action::CycleMode => self.state.composer.mode = self.state.composer.mode.next(),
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

    /// Trimite textul din composer: într-o sesiune nouă sau în cea deschisă.
    fn send(&mut self) {
        let text = self.state.composer.text.trim().to_owned();
        if text.is_empty() {
            return;
        }
        match self.state.view {
            View::NewSession => {
                if self.pending_prompt.is_some() {
                    return;
                }
                let kind = self.state.kind;
                self.backend.send(ClientRequest::NewSession {
                    kind,
                    workspace: (kind == SessionKind::Code)
                        .then(|| self.state.composer.workspace.clone()),
                    title: title_from(&text),
                });
                self.pending_prompt = Some(text);
            }
            View::Session(id) => {
                if self.busy() {
                    return;
                }
                self.send_prompt(id, text);
            }
        }
        self.state.composer.text.clear();
    }

    /// Trimite din nou ultimul mesaj al utilizatorului.
    fn retry(&mut self) {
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

/// Titlul unei sesiuni noi: prima linie a mesajului, scurtată.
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

impl eframe::App for RustCodeApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        self.pump(&ctx);
        mascot::set_reduce_motion(&ctx, self.state.reduce_motion);

        let mut actions = Vec::new();
        self.shortcuts(&ctx, &mut actions);
        let time = ctx.input(|i| i.time);
        if ctx.input(|i| !i.events.is_empty() || i.pointer.is_moving()) {
            self.state.last_input = time;
        }
        let edge_cursor = window_edges(&ctx);
        let mut cx = Ctx {
            store: &self.store,
            state: &mut self.state,
            actions: &mut actions,
            time,
        };

        // cât de deschis e fiecare panou (0..1), ca să alunece în loc să apară brusc
        let reduce = cx.state.reduce_motion;
        let code = cx.store.open.as_ref().filter(|o| {
            cx.state.view == View::Session(o.summary.id) && o.summary.kind == SessionKind::Code
        });
        let preview_shown = cx.state.preview.open
            && code.is_some_and(|o| cx.state.preview.active_of(o.summary.id).is_some());
        let t_sidebar = anim::openness(
            &ctx,
            Id::unique("anim-sidebar"),
            cx.state.sidebar_open,
            reduce,
        );
        let t_details = anim::openness(
            &ctx,
            Id::unique("anim-details"),
            cx.state.details_open && code.is_some(),
            reduce,
        );
        let t_preview = anim::openness(&ctx, Id::unique("anim-preview"), preview_shown, reduce);
        let used = sidebar::WIDTH * t_sidebar + details::WIDTH * t_details;
        let preview_width = clamp_preview(cx.state.preview.width, &ctx, used);

        titlebar::show(
            ui,
            &mut cx,
            Widths {
                sidebar: anim::shown_width(sidebar::WIDTH, t_sidebar),
                preview: anim::shown_width(preview_width, t_preview),
            },
        );

        Drawer {
            id: "sidebar",
            edge: Edge::Left,
            width: sidebar::WIDTH,
            fill: color::SIDEBAR,
            padding: Padding(8.0, 8.0, 6.0, 8.0),
        }
        .show(ui, t_sidebar, |ui| sidebar::show(ui, &mut cx));

        let preview_rect = Drawer {
            id: "preview",
            edge: Edge::Right,
            width: preview_width,
            fill: color::PREVIEW_BG,
            padding: Padding(0.0, 0.0, 0.0, 0.0),
        }
        .show(ui, t_preview, |ui| {
            if let Some(open) = code {
                preview::show(ui, &mut cx, open);
            }
        });
        if let Some(rect) = preview_rect.filter(|_| t_preview >= 1.0) {
            resize_preview(ui, &mut cx.state.preview, rect);
        }

        Drawer {
            id: "details",
            edge: Edge::Right,
            width: details::WIDTH,
            fill: color::BG,
            padding: Padding(8.0, 8.0, 12.0, 12.0),
        }
        .show(ui, t_details, |ui| {
            if let Some(open) = code {
                details::show(ui, &mut cx, open);
            }
        });

        CentralPanel::no_frame()
            .frame(Frame::new().fill(color::BG))
            .show(ui, |ui| match cx.state.view {
                View::NewSession => empty::show(ui, &mut cx),
                View::Session(id) => conversation::show(ui, &mut cx, id),
            });

        settings::show(&ctx, &mut cx);
        error_toast(&ctx, cx.store.error.as_deref());
        if let Some(cursor) = edge_cursor {
            ctx.set_cursor_icon(cursor);
        }

        self.handle(&ctx, actions);
    }
}

/// Cât loc lăsăm cel puțin conversației din mijloc.
const CENTER_MIN: f32 = 560.0;

/// Lățimea previzualizării, ca să rămână loc și pentru conversație
/// (`used`: cât ocupă acum sidebar-ul și detaliile).
fn clamp_preview(width: f32, ctx: &egui::Context, used: f32) -> f32 {
    let max = (ctx.content_rect().width() - used - CENTER_MIN).min(PreviewState::MAX_WIDTH);
    width.min(max).max(PreviewState::MIN_WIDTH)
}

/// Marginea din stânga a previzualizării se poate trage, ca să schimbi lățimea.
fn resize_preview(ui: &mut egui::Ui, preview: &mut PreviewState, panel: Rect) {
    let handle = Rect::from_x_y_ranges(panel.left() - 3.0..=panel.left() + 3.0, panel.y_range());
    let resp = ui.interact(handle, Id::unique("preview-resize"), Sense::drag());
    if resp.hovered() || resp.dragged() {
        ui.ctx().set_cursor_icon(CursorIcon::ResizeHorizontal);
    }
    if resp.dragged() {
        preview.width = (panel.width() - resp.drag_delta().x)
            .clamp(PreviewState::MIN_WIDTH, PreviewState::MAX_WIDTH);
    }
}

/// Fereastra nu are ramă (bara de sus e a noastră), deci redimensionarea de la margini o facem
/// noi: lângă margine arătăm cursorul potrivit și, la apăsare, îi cerem sistemului să preia.
fn window_edges(ctx: &egui::Context) -> Option<CursorIcon> {
    const EDGE: f32 = 5.0;
    if cfg!(target_os = "macos") || ctx.input(|i| i.viewport().maximized.unwrap_or(false)) {
        return None;
    }
    let screen = ctx.content_rect();
    let pos = ctx.input(|i| i.pointer.hover_pos())?;
    let left = pos.x - screen.left() <= EDGE;
    let right = screen.right() - pos.x <= EDGE;
    let top = pos.y - screen.top() <= EDGE;
    let bottom = screen.bottom() - pos.y <= EDGE;
    use CursorIcon as C;
    use ResizeDirection as D;
    let (dir, cursor) = match (left, right, top, bottom) {
        (true, _, true, _) => (D::NorthWest, C::ResizeNorthWest),
        (_, true, true, _) => (D::NorthEast, C::ResizeNorthEast),
        (true, _, _, true) => (D::SouthWest, C::ResizeSouthWest),
        (_, true, _, true) => (D::SouthEast, C::ResizeSouthEast),
        (true, ..) => (D::West, C::ResizeWest),
        (_, true, ..) => (D::East, C::ResizeEast),
        (_, _, true, _) => (D::North, C::ResizeNorth),
        (.., true) => (D::South, C::ResizeSouth),
        _ => return None,
    };
    if ctx.input(|i| i.pointer.primary_pressed()) {
        ctx.send_viewport_cmd(ViewportCommand::BeginResize(dir));
    }
    Some(cursor)
}

/// O eroare de la backend, jos în dreapta.
fn error_toast(ctx: &egui::Context, error: Option<&str>) {
    let Some(error) = error else {
        return;
    };
    egui::Area::new(egui::Id::unique("error-toast"))
        .anchor(Align2::RIGHT_BOTTOM, [-16.0, -16.0])
        .show(ctx, |ui| {
            views::popup_frame().show(ui, |ui| {
                ui.set_max_width(360.0);
                ui.label(
                    RichText::new(error)
                        .font(theme::sans(13.0))
                        .color(color::RED),
                );
            });
        });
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
