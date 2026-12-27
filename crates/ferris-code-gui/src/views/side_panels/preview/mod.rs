mod code;
mod document;
mod site;
mod studio;
mod talks;
mod top;

use eframe::egui::{Align2, Sense, Ui, pos2, vec2};

use crate::state::PreviewKind;
use crate::state::store::OpenSession;
use crate::ui::theme::{self, color};
use crate::ui::widgets;
use crate::views::ViewContext;
use crate::views::side_panels::preview::code::changes::changes;
use crate::views::side_panels::preview::code::git::git;
use crate::views::side_panels::preview::code::process::process;
use crate::views::side_panels::preview::document::document;
use crate::views::side_panels::preview::document::plan::plan;
use crate::views::side_panels::preview::site::site;
use crate::views::side_panels::preview::studio::studio;
use crate::views::side_panels::preview::talks::agents::agent::agent;
use crate::views::side_panels::preview::talks::agents::agents;
use crate::views::side_panels::preview::talks::aside::aside;
use crate::views::side_panels::preview::talks::team::team;
use crate::views::side_panels::preview::top::tabs::tabs;

pub use crate::views::side_panels::preview::document::line_note_input;
pub use crate::views::side_panels::preview::site::{
    ROUNDING as SITE_ROUNDING, view_id as site_view,
};
pub use crate::views::side_panels::preview::studio::view_id as design_view;
pub use crate::views::side_panels::preview::talks::input::side_input;

pub(super) use crate::views::side_panels::preview::top::header::{HEADER, header, right_text};

pub(super) const ROW: f32 = 20.0;
const SIDE: f32 = 8.0;
const ABOVE: f32 = 11.0;

pub fn show(ui: &mut Ui, cx: &mut ViewContext<'_>, open: &OpenSession) {
    let Some(tab) = cx.state.preview.active_of(open.summary.id).cloned() else {
        return;
    };
    tabs(ui, cx, open);
    match &tab.kind {
        PreviewKind::Changes => changes(ui, cx, open),
        PreviewKind::File(path) => document(ui, cx, open, path),
        PreviewKind::Plan(id) => plan(ui, cx, open, *id),
        PreviewKind::Process(id) => match open.process(*id) {
            Some(p) => process(ui, cx, open, p),
            None => note(ui, "This command is no longer listed."),
        },
        PreviewKind::Agent(id) => agent(ui, cx, open, *id),
        PreviewKind::Agents => agents(ui, cx, open),
        PreviewKind::Team => team(ui, cx, open),
        PreviewKind::Aside(id) => aside(ui, cx, open, *id),
        PreviewKind::Git => git(ui, cx, open),
        PreviewKind::Site => site(ui, cx, open),
        PreviewKind::Board => studio(ui, cx, open),
    }
}

pub(super) fn note(ui: &mut Ui, text: &str) {
    let width = ui.available_width();
    let font = theme::sans(13.5);
    let text = ui
        .painter()
        .layout(text.to_owned(), font, color::note(), width - 2.0 * SIDE);
    let size = vec2(width, text.size().y + 2.0 * ABOVE);
    let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
    let at = rect.min + vec2(SIDE, ABOVE);
    ui.painter().galley(at, text, color::note());
}

pub(super) fn loading(ui: &mut Ui, cx: &ViewContext<'_>) {
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 48.0), Sense::hover());
    let middle = rect.center().y;
    let turning = pos2(rect.left() + 16.0, middle);
    widgets::pulse(ui.painter(), turning, cx.time, cx.state.reduce_motion);
    ui.painter().text(
        pos2(rect.left() + 32.0, middle),
        Align2::LEFT_CENTER,
        "Loading…",
        theme::sans(13.5),
        color::note(),
    );
}
