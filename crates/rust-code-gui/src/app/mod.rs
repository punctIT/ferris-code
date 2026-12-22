mod actions;
mod dialogs;
pub mod launch;
mod layout;
mod panels;
mod service;
mod settings_file;
mod shortcuts;
mod window;

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use eframe::egui;

use common::{SessionId, SessionKind, Workspace, wire};

use crate::app::dialogs::Dialogs;
use crate::app::settings_file::SettingsFile;
use crate::connection::Connection;
use crate::mascot;
use crate::mascot::desktop_pet::DesktopFerris;
use crate::platform::tray::Tray;
use crate::platform::{self, single_instance};
use crate::state::store::Store;
use crate::state::{Pick, Saved, ThemeChoice, UiState, View};
use crate::ui::theme;
use crate::views::home;

pub struct RustCodeApp {
    connection: Connection,
    store: Store,
    state: UiState,
    pending_prompt: Option<String>,
    dialogs: Dialogs,
    asked: Option<Pick>,
    settings: SettingsFile,
    tray: Option<Tray>,
    desktop: DesktopFerris,
    hidden: bool,
    quitting: bool,
    woken: Arc<AtomicBool>,
}

impl RustCodeApp {
    pub fn new(
        cc: &eframe::CreationContext<'_>,
        listener: Option<single_instance::Listener>,
    ) -> Self {
        theme::install(&cc.egui_ctx);
        crate::ui::text::syntax::warm_up();
        if !mascot::install(cc) {
            eprintln!("rust-code: no wgpu renderer, Ferris is drawn flat");
        }
        home::install(cc);
        let ctx = cc.egui_ctx.clone();
        let connection =
            Connection::open(wire::address(), Box::new(move || ctx.request_repaint()));

        let woken = Arc::new(AtomicBool::new(false));
        if let Some(listener) = listener {
            let (flag, ctx) = (woken.clone(), cc.egui_ctx.clone());
            listener.serve(move || {
                flag.store(true, Ordering::Relaxed);
                ctx.request_repaint();
            });
        }
        let mut state = UiState::default();
        let settings =
            SettingsFile::open(platform::settings_dir().map(|dir| dir.join("settings.toml")));
        settings.saved().restore(&mut state);
        cc.egui_ctx.set_zoom_factor(settings.saved().zoom());
        let tray = Tray::new(&cc.egui_ctx, state.prefs.desktop_ferris)
            .inspect_err(|err| eprintln!("rust-code: no tray icon: {err}"))
            .ok();
        state.tray = tray.is_some();

        Self {
            connection,
            store: Store::default(),
            state,
            pending_prompt: None,
            dialogs: Dialogs::default(),
            asked: None,
            settings,
            tray,
            desktop: DesktopFerris::default(),
            hidden: false,
            quitting: false,
            woken,
        }
    }

    fn follow_theme(&self, ctx: &egui::Context) {
        let light = match self.state.prefs.theme {
            ThemeChoice::Dark => false,
            ThemeChoice::Light => true,
            ThemeChoice::System => ctx.system_theme() == Some(egui::Theme::Light),
        };
        theme::follow(ctx, light, self.state.reduce_motion);
    }

    fn keep_settings(&mut self, ctx: &egui::Context) {
        let current = Saved::of(&self.state, ctx.zoom_factor());
        if let Some(wait) = self.settings.keep(current, ctx.input(|i| i.time)) {
            ctx.request_repaint_after(wait);
        }
    }

    pub(super) fn write_settings(&mut self, ctx: &egui::Context) {
        self.settings
            .write(Saved::of(&self.state, ctx.zoom_factor()));
    }

    fn collect_answers(&mut self) {
        while let Some(answer) = self.dialogs.answer() {
            for path in answer.paths {
                let path = path.to_string_lossy().into_owned();
                if answer.pick == Pick::Workspace {
                    self.open_folder(Workspace {
                        folder: path,
                        branch: None,
                    });
                } else {
                    self.state.composer.attach(path);
                }
            }
        }
    }

    pub(super) fn open_view_session(&self) -> Option<SessionId> {
        match self.state.view {
            View::Session(id) => Some(id),
            View::NewSession => None,
        }
    }

    pub(super) fn code_session(&self) -> Option<SessionId> {
        self.open_view_session().filter(|id| {
            self.store
                .session(*id)
                .is_some_and(|s| s.kind == SessionKind::Code)
        })
    }

    pub(super) fn preview_shown(&self) -> bool {
        let preview = &self.state.preview;
        preview.open
            && self
                .code_session()
                .is_some_and(|session| preview.active_of(session).is_some())
    }

    pub(super) fn busy(&self) -> bool {
        self.store
            .open
            .as_ref()
            .is_some_and(|o| Some(o.summary.id) == self.open_view_session() && o.is_busy())
    }
}

impl eframe::App for RustCodeApp {
    fn logic(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        crate::ui::frame_pacing::begin(ctx);
        self.follow_theme(ctx);
        self.collect_answers();
        self.pump(ctx);
        mascot::set_reduce_motion(ctx, self.state.reduce_motion);
        self.keep_settings(ctx);
        self.shell(ctx);
    }

    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        [0.0; 4]
    }

    fn ui(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame) {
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
        self.main_window(ui, &ctx);
        if let Some(pick) = self.asked.take() {
            let workspace = self.state.composer.workspace.as_ref();
            let folder = workspace.map_or("", |w| w.folder.as_str());
            self.dialogs.open(&ctx, frame, pick, folder.as_ref());
        }
    }
}
