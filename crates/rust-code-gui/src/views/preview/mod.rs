mod agent;
mod agents;
mod changes;
mod file;
mod plan;
mod process;
mod site;
mod tabs;

use eframe::egui::{Align2, Color32, Rect, Sense, Ui, Vec2, pos2, vec2};

use crate::state::PreviewKind;
use crate::state::store::OpenSession;
use crate::ui::icons::{self, Icon};
use crate::ui::theme::{self, color};
use crate::ui::widgets::{self};
use crate::views::ViewContext;
use crate::views::preview::agent::agent;
use crate::views::preview::agents::agents;
use crate::views::preview::changes::changes;
use crate::views::preview::file::file;
use crate::views::preview::plan::plan;
use crate::views::preview::process::process;
use crate::views::preview::site::site;
use crate::views::preview::tabs::tabs;

pub use crate::views::preview::site::{ROUNDING as SITE_ROUNDING, view_id as site_view};

pub(super) const ROW: f32 = 20.0;
const HEADER: f32 = 44.0;
const SIDE: f32 = 8.0;
const ABOVE: f32 = 11.0;

pub fn show(ui: &mut Ui, cx: &mut ViewContext<'_>, open: &OpenSession) {
    let Some(tab) = cx.state.preview.active_of(open.summary.id).cloned() else {
        return;
    };
    tabs(ui, cx, open);
    match &tab.kind {
        PreviewKind::Changes => changes(ui, cx, open),
        PreviewKind::File(path) => file(ui, cx, open, path),
        PreviewKind::Plan(id) => plan(ui, cx, open, *id),
        PreviewKind::Process(id) => match open.process(*id) {
            Some(p) => process(ui, cx, open, p),
            None => note(ui, "This command is no longer listed."),
        },
        PreviewKind::Agent(id) => agent(ui, cx, open, *id),
        PreviewKind::Agents => agents(ui, cx, open),
        PreviewKind::Site => site(ui, cx, open),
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

pub(super) fn header(
    ui: &mut Ui,
    icon: Option<Icon>,
    title: &str,
    right: impl FnOnce(&mut Ui, Rect) -> f32,
) {
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), HEADER), Sense::hover());
    let right_start = right(ui, rect);
    let p = ui.painter();
    let mut x = rect.left() + 14.0;
    if let Some(icon) = icon {
        let area =
            Rect::from_center_size(pos2(rect.left() + 16.0, rect.center().y), Vec2::splat(16.0));
        icons::paint(p, area, icon, color::muted());
        x = area.right() + 10.0;
    }
    let g = widgets::truncated(
        p,
        title,
        theme::mono(12.5),
        color::text(),
        right_start - 12.0 - x,
    );
    p.galley(
        pos2(x, rect.center().y - g.size().y / 2.0),
        g,
        color::text(),
    );
    p.hline(rect.x_range(), rect.bottom() - 0.5, egui_stroke());
}

fn egui_stroke() -> eframe::egui::Stroke {
    eframe::egui::Stroke::new(1.0, color::border())
}

pub(super) fn right_text(ui: &Ui, right: f32, cy: f32, text: &str, fg: Color32) -> f32 {
    ui.painter()
        .text(
            pos2(right, cy),
            Align2::RIGHT_CENTER,
            text,
            theme::mono(12.5),
            fg,
        )
        .left()
}
