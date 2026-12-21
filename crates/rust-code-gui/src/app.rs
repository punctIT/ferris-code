use eframe::egui::{
    self, Align2, CentralPanel, CursorIcon, Frame, Id, Key, KeyboardShortcut, Modifiers, Popup,
    Rect, ResizeDirection, RichText, Sense, ViewportCommand,
};

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use common::{ClientRequest, Role, SessionId, SessionKind};

use crate::anim::{self, Drawer, Edge, Padding};
use crate::backend::Backend;
use crate::backend::mock::MockBackend;
use crate::desktop::DesktopFerris;
use crate::mascot;
use crate::os;
use crate::single;
use crate::state::{Action, PreviewKind, PreviewState, PreviewTab, UiState, View};
use crate::store::{Applied, Store};
use crate::theme::{self, color};
use crate::tray::{Tray, TrayCommand};
use crate::views::titlebar::{self, Widths};
use crate::views::{self, Ctx, conversation, details, empty, preview, search, settings, sidebar};

pub struct RustCodeApp {
    backend: Box<dyn Backend>,
    store: Store,
    state: UiState,
    pending_prompt: Option<String>,
    tray: Option<Tray>,
    desktop: DesktopFerris,
    hidden: bool,
    quitting: bool,
    woken: Arc<AtomicBool>,
}

impl RustCodeApp {
    pub fn new(cc: &eframe::CreationContext<'_>, listener: Option<single::Listener>) -> Self {
        theme::install(&cc.egui_ctx);
        crate::text::syntax::warm_up();
        if !mascot::install(cc) {
            eprintln!("rust-code: no wgpu renderer, Ferris is drawn flat");
        }
        let ctx = cc.egui_ctx.clone();
        let backend = MockBackend::spawn(Box::new(move || ctx.request_repaint()));
        backend.send(ClientRequest::Hello);

        let woken = Arc::new(AtomicBool::new(false));
        if let Some(listener) = listener {
            let (flag, ctx) = (woken.clone(), cc.egui_ctx.clone());
            listener.serve(move || {
                flag.store(true, Ordering::Relaxed);
                ctx.request_repaint();
            });
        }
        let mut state = UiState::default();
        let tray = Tray::new(&cc.egui_ctx, state.prefs.desktop_ferris)
            .inspect_err(|err| eprintln!("rust-code: no tray icon: {err}"))
            .ok();
        state.tray = tray.is_some();

        Self {
            backend: Box::new(backend),
            store: Store::default(),
            state,
            pending_prompt: None,
            tray,
            desktop: DesktopFerris::default(),
            hidden: false,
            quitting: false,
            woken,
        }
    }

    fn quit(&mut self, ctx: &egui::Context) {
        self.quitting = true;
        ctx.send_viewport_cmd(ViewportCommand::Close);
    }

    fn hide_to_tray(&mut self, ctx: &egui::Context) {
        self.hidden = true;
        ctx.send_viewport_cmd(ViewportCommand::Visible(false));
    }

    fn show_window(&mut self, ctx: &egui::Context) {
        if self.hidden {
            self.hidden = false;
            ctx.send_viewport_cmd(ViewportCommand::Visible(true));
        }
        if ctx.input(|i| i.viewport().minimized == Some(true)) {
            ctx.send_viewport_cmd(ViewportCommand::Minimized(false));
        }
        bring_on_screen(ctx);
        ctx.send_viewport_cmd(ViewportCommand::Focus);
    }

    fn shell(&mut self, ctx: &egui::Context) {
        let mut show =
            self.woken.swap(false, Ordering::Relaxed) || self.desktop.take_open_request();
        let commands = self.tray.as_ref().map(Tray::poll).unwrap_or_default();
        for command in commands {
            match command {
                TrayCommand::Show => show = true,
                TrayCommand::NewSession => {
                    show = true;
                    self.state.navigate(View::NewSession);
                }
                TrayCommand::DesktopFerris(on) => self.state.prefs.desktop_ferris = on,
                TrayCommand::Quit => self.quit(ctx),
            }
        }
        let to_tray = self.tray.is_some() && self.state.prefs.close_to_tray;
        if to_tray && !self.quitting && ctx.input(|i| i.viewport().close_requested()) {
            ctx.send_viewport_cmd(ViewportCommand::CancelClose);
            self.hide_to_tray(ctx);
            show = false;
        }
        if show && !self.quitting {
            self.show_window(ctx);
        }
        if let Some(tray) = &self.tray {
            tray.sync_desktop_ferris(self.state.prefs.desktop_ferris);
        }
        if self.hidden && self.wants_desktop_ferris() && !self.desktop.is_shown() {
            ctx.send_viewport_cmd(ViewportCommand::RequestPaintWhileHidden);
        }
    }

    fn wants_desktop_ferris(&self) -> bool {
        let prefs = &self.state.prefs;
        self.tray.is_some() && prefs.close_to_tray && prefs.desktop_ferris
    }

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

    fn code_session(&self) -> Option<SessionId> {
        self.open_view_session().filter(|id| {
            self.store
                .session(*id)
                .is_some_and(|s| s.kind == SessionKind::Code)
        })
    }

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

    fn shortcuts(&self, ctx: &egui::Context, actions: &mut Vec<Action>) {
        let cmd = |key| KeyboardShortcut::new(Modifiers::COMMAND, key);
        ctx.input_mut(|i| {
            for (shortcut, action) in [
                (cmd(Key::K), Action::ToggleSearch),
                (cmd(Key::N), Action::NewSession),
                (cmd(Key::B), Action::ToggleSidebar),
                (cmd(Key::Comma), Action::OpenSettings(None)),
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
                actions.push(Action::Quit);
            }
        });
        if self.busy()
            && !self.state.settings.open
            && !self.state.search.open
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
                    self.backend.send(ClientRequest::UpdateProvider(update));
                }
                Action::ForgetProviderKey(kind) => {
                    self.backend.send(ClientRequest::ForgetProviderKey(kind));
                }
                Action::TestProvider(kind) => self.backend.send(ClientRequest::TestProvider(kind)),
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

fn bring_on_screen(ctx: &egui::Context) {
    let ppp = ctx.pixels_per_point();
    let (outer, monitor) = ctx.input(|i| (i.viewport().outer_rect, i.viewport().monitor_size));
    let Some(outer) = outer else {
        return;
    };
    let outer = egui::Rect::from_min_max(outer.min * ppp, outer.max * ppp);
    let grip = egui::Rect::from_center_size(
        egui::pos2(outer.center().x, outer.top() + 20.0 * ppp),
        egui::vec2(outer.width().min(240.0 * ppp), 24.0 * ppp),
    );
    if os::on_screen(grip) {
        return;
    }
    let area = os::work_area(monitor.map(|m| m * ppp));
    let size = outer.size().min(area.size());
    let min = (area.center() - size / 2.0).max(area.min);
    if size != outer.size() {
        ctx.send_viewport_cmd(ViewportCommand::InnerSize(size * 0.92 / ppp));
    }
    ctx.send_viewport_cmd(ViewportCommand::OuterPosition(min / ppp));
}

impl eframe::App for RustCodeApp {
    fn logic(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        crate::pace::begin(ctx);
        self.pump(ctx);
        mascot::set_reduce_motion(ctx, self.state.reduce_motion);
        self.shell(ctx);
    }

    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        [0.0; 4]
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        if self.hidden {
            if self.wants_desktop_ferris() {
                let prefs = &self.state.prefs;
                self.desktop
                    .show(&ctx, prefs.mascot_naps, self.state.reduce_motion);
            } else {
                self.desktop.hide();
            }
            return;
        }
        self.desktop.hide();
        ui.painter().rect_filled(ctx.content_rect(), 0, color::BG);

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
        search::show(&ctx, &mut cx);
        error_toast(&ctx, cx.store.error.as_deref());
        if let Some(cursor) = edge_cursor {
            ctx.set_cursor_icon(cursor);
        }

        self.handle(&ctx, actions);
    }
}

const CENTER_MIN: f32 = 560.0;

fn clamp_preview(width: f32, ctx: &egui::Context, used: f32) -> f32 {
    let max = (ctx.content_rect().width() - used - CENTER_MIN).min(PreviewState::MAX_WIDTH);
    width.min(max).max(PreviewState::MIN_WIDTH)
}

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
