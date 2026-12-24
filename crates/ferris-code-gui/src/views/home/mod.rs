mod backdrop;
mod ferris;
mod tide;

use eframe::egui::{Frame, Margin, Pos2, Rect, Sense, Ui, Vec2};

use common::{SessionKind, Workspace};

use crate::mascot::MascotState;
use crate::ui::motion::frame_pacing;
use crate::ui::theme::{self, color};
use crate::ui::widgets;
use crate::views::ViewContext;
use crate::views::frame::connection;
use crate::views::home::ferris::toy;
use crate::views::home::tide::Tide;
use crate::views::session::composer;

pub use backdrop::{Look, install};

const COLUMN: f32 = 720.0;
const MASCOT: f32 = 150.0;
const GAP: f32 = 20.0;
const CONTENT: f32 = MASCOT / 2.0 + GAP + 127.0;

pub fn scenery(ui: &Ui, cx: &ViewContext<'_>, stage: Rect, look: Look) {
    let tide = if cx.state.reduce_motion {
        Tide::default()
    } else {
        Tide::of(ui, cx.time, cx.state.last_input)
    };
    let canvas = ui.ctx().content_rect();
    backdrop::paint(ui.painter(), canvas, stage, tide.time, look);
    if tide.moves {
        frame_pacing::next_frame(ui.ctx(), frame_pacing::QUIET);
    }
}

pub fn show(ui: &mut Ui, cx: &mut ViewContext<'_>) {
    let top = ((ui.available_height() - CONTENT) / 2.0).max(48.0);
    ui.add_space(top);

    Frame::new()
        .inner_margin(Margin::symmetric(24, 0))
        .show(ui, |ui| {
            widgets::centered(ui, COLUMN, |ui| {
                ui.spacing_mut().item_spacing.y = GAP;
                let ferris = cx.state.prefs.show_mascot.then(|| ferris_state(cx));
                let (title, home) = title_row(ui, cx.state.greeting.text(), ferris.is_some());
                let kind = cx.state.kind;
                let composer = if cx.store.ready() {
                    let arrived = connection::arrived(ui, cx);
                    let workspace = cx.state.composer.workspace.clone().unwrap_or(Workspace {
                        folder: String::new(),
                        branch: None,
                    });
                    ui.scope(|ui| {
                        ui.multiply_opacity(arrived);
                        composer::show(
                            ui,
                            cx,
                            composer::Options {
                                kind,
                                rows: 3,
                                menu_down: true,
                                busy: false,
                                workspace: (kind == SessionKind::Code).then_some(&workspace),
                                fixed_workspace: false,
                            },
                        )
                    })
                    .inner
                } else {
                    connection::card(ui, cx)
                };
                if let Some(state) = ferris {
                    let id = ui.scope_id().with("ferris");
                    toy(ui, home, &[title, composer], state, id);
                }
            });
        });
}

fn ferris_state(cx: &ViewContext<'_>) -> MascotState {
    const SLEEP_AFTER: f64 = 60.0;
    if connection::in_trouble(cx) {
        MascotState::Offline
    } else if !cx.store.online() {
        MascotState::Thinking
    } else if cx.state.notices.lock().news() {
        MascotState::Announcing
    } else if cx.state.prefs.mascot_naps && cx.time - cx.state.last_input > SLEEP_AFTER {
        MascotState::Sleeping
    } else {
        MascotState::Idle
    }
}

fn title_row(ui: &mut Ui, greeting: &str, with_mascot: bool) -> (Rect, Rect) {
    let galley = ui
        .painter()
        .layout_no_wrap(greeting.into(), theme::medium(32.0), color::text());
    let mascot_w = if with_mascot { GAP + MASCOT } else { 0.0 };
    let total = galley.size().x + mascot_w;
    let (row, _) = ui.allocate_exact_size(
        Vec2::new(ui.available_width(), MASCOT / 2.0),
        Sense::hover(),
    );
    let left = row.center().x - total / 2.0;
    let title = Rect::from_min_size(
        Pos2::new(left, row.center().y - galley.size().y / 2.0),
        galley.size(),
    );
    ui.painter().galley(title.min, galley, color::text());
    let home = Rect::from_min_size(
        Pos2::new(title.right() + GAP, row.top()),
        Vec2::new(MASCOT, MASCOT / 2.0),
    );
    (title, home)
}
