use std::sync::{Arc, Mutex, PoisonError};

use eframe::egui::{
    Context, Pos2, Rect, Ui, Vec2, ViewportBuilder, ViewportClass, ViewportCommand, ViewportId,
    vec2,
};

use crate::platform::screen::{self, Overlay};
use crate::state::SharedNotices;
use crate::state::popups::notices::MOST;
use crate::ui::motion::frame_pacing;
use crate::views::popups::notices::EDGE;
use crate::views::popups::notices::card::{
    GAP, HEIGHT, Look, WIDTH, answer, pace, stack_after, touches,
};

const TITLE: &str = "ferris-code: answer ready";
const SHADOW: f32 = 24.0;
const SIZE: Vec2 = vec2(
    SHADOW + WIDTH + EDGE,
    SHADOW + (MOST + 1) as f32 * (HEIGHT + GAP) + EDGE,
);

pub struct NoticeWindow {
    board: Arc<Mutex<Board>>,
    spawned_at: Option<Pos2>,
}

struct Board {
    notices: SharedNotices,
    look: Look,
    overlay: Overlay,
    sent: Option<Pos2>,
    through: Option<bool>,
}

fn viewport_id() -> ViewportId {
    ViewportId::from_hash_of("ferris-code-notices")
}

fn place(ctx: &Context) -> Pos2 {
    let ppp = ctx.pixels_per_point();
    let monitor = ctx.input(|i| i.viewport().monitor_size);
    let area: Rect = screen::work_area(monitor.map(|size| size * ppp));
    (area.max - SIZE * ppp).round()
}

impl NoticeWindow {
    pub fn new(notices: SharedNotices) -> Self {
        Self {
            board: Arc::new(Mutex::new(Board {
                notices,
                look: Look {
                    ferris: true,
                    still: false,
                },
                overlay: Overlay::default(),
                sent: None,
                through: None,
            })),
            spawned_at: None,
        }
    }

    pub fn show(&mut self, ctx: &Context, ferris: bool, still: bool) {
        self.with_board(|board| board.look = Look { ferris, still });
        let start = *self
            .spawned_at
            .get_or_insert_with(|| place(ctx) / ctx.pixels_per_point());
        let board = self.board.clone();
        ctx.show_viewport_deferred(viewport_id(), builder(start), move |ui, class| {
            if class != ViewportClass::EmbeddedWindow {
                board
                    .lock()
                    .unwrap_or_else(PoisonError::into_inner)
                    .frame(ui);
            }
        });
    }

    pub fn hide(&mut self) {
        if self.spawned_at.take().is_some() {
            self.with_board(|board| {
                board.overlay = Overlay::default();
                board.sent = None;
                board.through = None;
            });
        }
    }

    pub fn is_shown(&self) -> bool {
        self.spawned_at.is_some()
    }

    fn with_board(&self, change: impl FnOnce(&mut Board)) {
        change(&mut self.board.lock().unwrap_or_else(PoisonError::into_inner));
    }
}

fn builder(start: Pos2) -> ViewportBuilder {
    let window = ViewportBuilder::default()
        .with_title(TITLE)
        .with_inner_size(SIZE)
        .with_position(start)
        .with_decorations(false)
        .with_transparent(true)
        .with_resizable(false)
        .with_always_on_top()
        .with_taskbar(false)
        .with_active(false);
    screen::floating(window)
}

impl Board {
    fn frame(&mut self, ui: &mut Ui) {
        let ctx = ui.ctx().clone();
        frame_pacing::begin(&ctx);
        self.overlay.keep(TITLE);
        let ppp = ctx.pixels_per_point();
        let at = place(&ctx);
        if self.sent != Some(at) {
            if !self.overlay.move_to(at) {
                ctx.send_viewport_cmd(ViewportCommand::OuterPosition(at / ppp));
            }
            self.sent = Some(at);
        }

        let screen = ui.max_rect();
        let pointer = screen::cursor()
            .map(|cursor| screen.min + (cursor - at) / ppp)
            .or_else(|| ctx.input(|i| i.pointer.hover_pos()));
        let corner = screen.max - Vec2::splat(EDGE);
        let now = ctx.input(|i| i.time);
        let cards = stack_after(&self.notices, now, pointer, corner, self.look);

        let parts: Vec<Rect> = cards
            .iter()
            .map(|card| (card.rect.translate(-screen.min.to_vec2())) * ppp)
            .collect();
        self.overlay.catch_at(&parts);
        let through = !touches(&cards, pointer);
        if self.through != Some(through) {
            self.overlay.click_through(through);
            self.through = Some(through);
        }
        for card in &cards {
            if let Some(choice) = card.show(ui, self.look) {
                answer(&self.notices, card, choice);
                ctx.request_repaint_of(ViewportId::ROOT);
            }
        }
        if cards.is_empty() {
            ctx.request_repaint_of(ViewportId::ROOT);
        } else {
            pace(&ctx, &cards, self.look);
        }
    }
}
