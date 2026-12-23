mod actions;
mod browsing;
mod commands;
mod file_picker;
pub mod launch;
mod layout;
mod notices;
mod panels;
mod service;
mod settings_file;
mod shortcuts;
mod window;

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use eframe::egui::{self, ViewportId};

use common::connection::pipe;
use common::{SessionId, SessionKind, Workspace, data};

use crate::app::browsing::Browsing;
use crate::app::file_picker::FilePicker;
use crate::app::settings_file::SettingsFile;
use crate::app::window::Cover;
use crate::connection::Connection;
use crate::mascot;
use crate::mascot::desktop_pet::DesktopFerris;
use crate::platform::service_process::ServiceProcess;
use crate::platform::single_instance;
use crate::platform::tray::Tray;
use crate::state::store::Store;
use crate::state::{Pick, Saved, ThemeChoice, UiState, View};
use crate::ui::theme;
use crate::views::home;
use crate::views::notices::NoticeWindow;

pub struct RustCodeApp {
    connection: Connection,
    store: Store,
    state: UiState,
    pending_prompt: Option<String>,
    agent_asked_for: Option<SessionId>,
    servers_asked_for: Option<Option<String>>,
    picker: FilePicker,
    asked: Option<Pick>,
    settings: SettingsFile,
    tray: Option<Tray>,
    desktop: DesktopFerris,
    notice_window: NoticeWindow,
    cover: Cover,
    browsing: Browsing,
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
        let wake = move || ctx.request_repaint_of(ViewportId::ROOT);
        let connection = Connection::open(
            pipe::service(),
            ServiceProcess::of_this_app(),
            Box::new(wake),
        );

        let woken = Arc::new(AtomicBool::new(false));
        if let Some(listener) = listener {
            let (flag, ctx) = (woken.clone(), cc.egui_ctx.clone());
            listener.serve(move || {
                flag.store(true, Ordering::Relaxed);
                ctx.request_repaint_of(ViewportId::ROOT);
            });
        }
        let mut state = UiState::default();
        let settings = SettingsFile::open(data::folder().map(|dir| dir.join("settings.toml")));
        settings.saved().restore(&mut state);
        cc.egui_ctx.set_zoom_factor(settings.saved().zoom());
        let tray = Tray::new(&cc.egui_ctx, state.prefs.desktop_ferris)
            .inspect_err(|err| eprintln!("rust-code: no tray icon: {err}"))
            .ok();
        state.tray = tray.is_some();
        let desktop = DesktopFerris::new(state.notices.clone());
        let notice_window = NoticeWindow::new(state.notices.clone());

        Self {
            connection,
            store: Store::default(),
            state,
            pending_prompt: None,
            agent_asked_for: None,
            servers_asked_for: None,
            picker: FilePicker::default(),
            asked: None,
            settings,
            tray,
            desktop,
            notice_window,
            cover: Cover::default(),
            browsing: Browsing::new(cc.embedded_views().clone()),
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
        while let Some(answer) = self.picker.answer() {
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
    fn on_exit(&mut self) {
        self.browsing.close();
        self.connection.close();
    }

    fn logic(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        crate::ui::frame_pacing::begin(ctx);
        self.pace(ctx);
        self.follow_theme(ctx);
        self.collect_answers();
        self.pump(ctx);
        self.keep_notices(ctx);
        mascot::set_reduce_motion(ctx, self.state.reduce_motion);
        self.keep_settings(ctx);
        self.shell(ctx);
        self.keep_browsing(ctx);
    }

    fn output_hook(&mut self, ctx: &egui::Context, output: &mut egui::FullOutput) {
        self.place_page(ctx, &output.platform_output.embedded_views);
    }

    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        [0.0; 4]
    }

    fn ui(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        self.show_notices(&ctx);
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
            self.picker.open(&ctx, frame, pick, folder.as_ref());
        }
    }
}
