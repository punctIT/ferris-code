mod actions;
mod appearance;
mod browsing;
mod service;
pub mod startup;
mod window;

use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use eframe::egui::{self, Context, ViewportId};

use common::connection::pipe;
use common::{Picture, SessionId, SessionKind, Workspace, data};

use crate::app::actions::folders::file_picker::{Answer, FilePicker};
use crate::app::appearance::Wardrobe;
use crate::app::browsing::Browsing;
use crate::app::service::connection::Connection;
use crate::app::startup::settings_file::SettingsFile;
use crate::app::window::Cover;
use crate::mascot;
use crate::mascot::desktop_pet::DesktopFerris;
use crate::platform::desktop::tray::Tray;
use crate::platform::process::service_process::ServiceProcess;
use crate::platform::process::single_instance;
use crate::state::store::Store;
use crate::state::{Pick, Saved, UiState, View, Written};
use crate::themes::Library;
use crate::ui::images::{film, pdf, pictures};
use crate::views::home;
use crate::views::popups::notices::NoticeWindow;

pub struct FerrisCodeApp {
    connection: Connection,
    store: Store,
    state: UiState,
    pending_prompt: Option<Written>,
    agent_asked_for: Option<SessionId>,
    files_asked_for: Option<SessionId>,
    copying: Option<SessionId>,
    servers_asked_for: Option<Option<String>>,
    git_asked_for: Option<String>,
    picker: FilePicker,
    asked: Option<Pick>,
    saving: Option<Picture>,
    settings: SettingsFile,
    wardrobe: Wardrobe,
    tray: Option<Tray>,
    desktop: DesktopFerris,
    notice_window: NoticeWindow,
    cover: Cover,
    browsing: Browsing,
    hidden: bool,
    quitting: bool,
    woken: Arc<AtomicBool>,
}

impl FerrisCodeApp {
    pub fn new(
        cc: &eframe::CreationContext<'_>,
        listener: Option<single_instance::Listener>,
    ) -> Self {
        pictures::install(&cc.egui_ctx, data::folder());
        crate::ui::text::syntax::install(&cc.egui_ctx);
        if !mascot::install(cc) {
            eprintln!("ferris-code: no wgpu renderer, Ferris is drawn flat");
        }
        home::install(cc);
        let ctx = cc.egui_ctx.clone();
        let wake = move |within| ctx.request_repaint_after_for(within, ViewportId::ROOT);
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
        state.appearance.library = Library::open(data::folder().as_deref());
        let mut wardrobe = Wardrobe::default();
        let _ = wardrobe.follow(&cc.egui_ctx, &mut state);
        cc.egui_ctx.set_zoom_factor(settings.saved().zoom());
        let tray = Tray::new(&cc.egui_ctx, state.prefs.desktop_ferris)
            .inspect_err(|err| eprintln!("ferris-code: no tray icon: {err}"))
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
            files_asked_for: None,
            copying: None,
            servers_asked_for: None,
            git_asked_for: None,
            picker: FilePicker::default(),
            asked: None,
            saving: None,
            settings,
            wardrobe,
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

    fn collect_answers(&mut self, ctx: &Context) {
        while let Some(answer) = self.picker.answer() {
            let (pick, paths) = match answer {
                Answer::Picked(pick, paths) => (pick, paths),
                Answer::Pasted(path) => (Pick::Files, vec![path]),
                Answer::Copied(picture) => {
                    ctx.copy_image(picture);
                    continue;
                }
                Answer::Failed(why) => {
                    self.store.error = Some(why.into());
                    continue;
                }
                Answer::Saved => continue,
            };
            for path in paths {
                self.use_picked(ctx, pick, path);
            }
        }
    }

    fn use_picked(&mut self, ctx: &Context, pick: Pick, path: PathBuf) {
        let written = path.to_string_lossy().into_owned();
        match pick {
            Pick::Workspace => {
                if self.state.view == View::Workspaces {
                    self.state.navigate(View::NewSession);
                }
                self.open_folder(Workspace {
                    folder: written,
                    branch: None,
                });
            }
            Pick::Preview => {
                if let Some(session) = self.code_session() {
                    self.open_file(session, written);
                }
            }
            Pick::Files | Pick::Images | Pick::Folder => self.state.composer.attach(written),
            Pick::Theme => self.add_theme(ctx, path),
            Pick::Background => self.use_background(path),
            Pick::Mascot | Pick::MascotFolder => self.use_mascot(path),
        }
    }

    pub(super) fn open_view_session(&self) -> Option<SessionId> {
        match self.state.view {
            View::Session(id) => Some(id),
            View::NewSession | View::Workspaces => None,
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
        let session = self.open_view_session();
        session.is_some_and(|session| self.state.preview.is_shown_in(session))
    }

    pub(super) fn busy(&self) -> bool {
        self.store
            .open
            .as_ref()
            .is_some_and(|o| Some(o.summary.id) == self.open_view_session() && o.is_busy())
    }
}

impl eframe::App for FerrisCodeApp {
    fn on_exit(&mut self) {
        self.browsing.close();
        self.connection.close();
    }

    fn logic(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        crate::ui::motion::frame_pacing::begin(ctx);
        self.pace(ctx);
        self.follow_look(ctx);
        pictures::tidy(ctx);
        film::tidy(ctx);
        pdf::tidy(ctx);
        self.collect_answers(ctx);
        self.pump(ctx);
        self.keep_notices(ctx);
        mascot::set_reduce_motion(ctx, self.state.reduce_motion);
        self.keep_settings(ctx);
        self.shell(ctx);
        self.keep_browsing(ctx);
        self.keep_git(ctx);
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
            let folder = self.state.folder(&self.store).unwrap_or_default();
            self.picker.open(&ctx, frame, pick, folder.as_ref());
        }
        if let Some(picture) = self.saving.take()
            && let Some(from) = pictures::path_of(&ctx, &picture)
        {
            self.picker.save(&ctx, frame, from, &picture.name);
        }
    }
}
