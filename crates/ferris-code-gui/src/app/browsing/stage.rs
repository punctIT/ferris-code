use std::time::{Duration, Instant};

use eframe::egui::{self, EmbeddedViewOutput, ViewportId};

use common::{ClientRequest, FileContent, SessionId, data};

use crate::app::FerrisCodeApp;
use crate::app::browsing::{LISTEN_AGAIN, Page, Rest};
use crate::platform::web::{Browser, Content, HOST, News, Place, Start, Trouble};
use crate::state::side_panels::studio::stage::{Colors, Heard, Said};
use crate::state::{PreviewKind, PreviewTab};
use crate::ui::theme::{self, color};
use crate::views::side_panels::preview::{SITE_ROUNDING, design_view};

const STUDIO: &str = "studio";

pub(super) struct Stage {
    pub(super) page: Page,
    is_ready: bool,
}

fn colors() -> Colors {
    let shown = [
        ("accent", color::accent()),
        ("paper", color::bg()),
        ("dots", color::disabled()),
        ("text", color::text()),
        ("muted", color::muted()),
        ("surface", color::surface()),
        ("border", color::border()),
    ];
    let written = shown.map(|(name, c)| {
        let [red, green, blue, _] = c.to_array();
        (name, format!("#{red:02x}{green:02x}{blue:02x}"))
    });
    written.into()
}

impl FerrisCodeApp {
    pub(super) fn keep_staging(&mut self, ctx: &egui::Context) {
        self.save_designs(ctx);
        let Some(stage) = &mut self.browsing.stage else {
            return;
        };
        let preview = &mut self.state.preview;
        let Some(board) = preview.boards.get_mut(&stage.page.session) else {
            self.browsing.stage = None;
            return;
        };
        let now = ctx.input(|input| input.time);
        for news in stage.page.browser.news() {
            match news {
                News::Said(said) => {
                    if let Ok(heard) = serde_json::from_str::<Heard>(&said) {
                        stage.is_ready = true;
                        preview.whole_window &= heard.said != Said::Escaped;
                        if let Said::Arranged(habits) = heard.said {
                            self.state.prefs.studio = habits;
                        }
                        board.hear(now, heard);
                    }
                }
                News::Broken(trouble) => {
                    board.trouble = Some(trouble);
                    self.browsing.stage = None;
                    return;
                }
                _ => {}
            }
        }
        if board.question.is_some() {
            stage.page.browser.give_focus_back();
            ctx.request_repaint();
        }
        if stage.is_ready {
            board.wear(colors());
            board.arrange(self.state.prefs.studio);
            for order in board.orders() {
                if let Ok(order) = serde_json::to_string(&order) {
                    stage.page.browser.tell(&order);
                }
            }
        }
        if self.hidden || ctx.input(|i| i.viewport().minimized == Some(true)) {
            stage.page.hide();
        }
        let next = stage.page.rest(Instant::now());
        if stage.page.rest == Rest::Over {
            self.browsing.stage = None;
            return;
        }
        if let Some(next) = next {
            ctx.request_repaint_after_for(next, ViewportId::ROOT);
        }
        stage.page.keep(ctx);
    }

    fn save_designs(&mut self, ctx: &egui::Context) {
        let now = ctx.input(|input| input.time);
        let preview = &mut self.state.preview;
        let tabs = &preview.tabs;
        preview.boards.retain(|session, board| {
            let is_its =
                |tab: &PreviewTab| (tab.session, &tab.kind) == (*session, &PreviewKind::Board);
            tabs.iter().any(is_its) || !board.is_saved()
        });
        if !self.store.online() {
            return;
        }
        for (&session, board) in &mut preview.boards {
            board.follow(|path| match self.store.file(session, path) {
                Some(Ok(file)) => match &file.content {
                    FileContent::Page(text) => Some((file.version, text)),
                    _ => None,
                },
                _ => None,
            });
            for (path, at) in board.moves() {
                self.connection
                    .send(ClientRequest::PlaceDesign { session, path, at });
            }
            for (path, design) in board.designs() {
                match design.save_in(now) {
                    Some(0.0) => {
                        let (text, version) = design.save(now);
                        self.connection.send(ClientRequest::SavePage {
                            session,
                            path: path.to_owned(),
                            text,
                            version,
                        });
                    }
                    Some(wait) => {
                        let wait = Duration::from_secs_f64(wait);
                        ctx.request_repaint_after_for(wait, ViewportId::ROOT);
                    }
                    None => {}
                }
            }
        }
    }

    pub(super) fn place_stage(&mut self, ctx: &egui::Context, views: &[EmbeddedViewOutput]) {
        let view = views.iter().find(|view| view.id == design_view());
        let place = view.and_then(|view| Self::place_in(ctx, view, SITE_ROUNDING));
        let session = self.code_session();
        let tab = session.and_then(|session| self.state.preview.active_of(session));
        let is_shown = tab.is_some_and(|tab| tab.kind == PreviewKind::Board);
        let (Some(place), Some(session), true) = (place, session, is_shown) else {
            if let Some(stage) = &mut self.browsing.stage {
                stage.page.hide();
                let next = stage.page.rest(Instant::now()).unwrap_or(LISTEN_AGAIN);
                ctx.request_repaint_after(next);
            }
            return;
        };
        let running = self.browsing.stage.as_ref();
        let is_it = running.is_some_and(|it| it.page.session == session);
        if !is_it {
            self.browsing.stage = None;
            self.start_stage(ctx, session, place.clone());
        }
        if let Some(stage) = &mut self.browsing.stage {
            stage.page.stand(ctx, place);
        }
    }

    fn start_stage(&mut self, ctx: &egui::Context, session: SessionId, place: Place) {
        let wake = ctx.clone();
        let browser = data::local_folder().and_then(|folder| {
            let start = Start {
                content: Content::Stage(HOST),
                folder: &folder.join(STUDIO),
                place,
                light: theme::is_light(),
                wake: Box::new(move || wake.request_repaint_of(ViewportId::ROOT)),
            };
            Browser::start(&self.browsing.window, start)
        });
        match browser {
            Some(browser) => {
                self.browsing.stage = Some(Stage {
                    page: Page::new(session, browser),
                    is_ready: false,
                });
            }
            None => {
                if let Some(board) = self.state.preview.boards.get_mut(&session) {
                    board.trouble = Some(Trouble::NoEngine);
                    ctx.request_repaint();
                }
            }
        }
    }
}
