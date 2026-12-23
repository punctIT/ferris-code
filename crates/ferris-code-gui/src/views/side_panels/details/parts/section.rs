use eframe::egui::{Align2, Id, Rect, Response, Ui, Vec2, pos2};

use crate::state::{Action, DetailsList};
use crate::ui::theme::{self, color};
use crate::ui::{icons, motion, widgets};
use crate::views::ViewContext;

pub(in crate::views::side_panels::details) fn section(
    ui: &mut Ui,
    cx: &mut ViewContext<'_>,
    list: DetailsList,
    note: &str,
    body: impl FnOnce(&mut Ui, &mut ViewContext<'_>),
) {
    let id = Id::unique(("details-list", list));
    let open = !cx.state.hidden_lists.contains(&list);
    let openness = motion::unfolded(ui.ctx(), id, open, cx.state.reduce_motion);
    ui.add_space(18.0);
    if header(ui, title(list), note, openness).clicked() {
        cx.act(Action::ToggleList(list));
    }
    ui.add_space(4.0);
    widgets::fold(ui, id.with("rows"), openness, |ui| body(ui, cx));
}

fn title(list: DetailsList) -> &'static str {
    match list {
        DetailsList::Agents => "Agents",
        DetailsList::Servers => "MCP servers",
        DetailsList::Processes => "Processes",
        DetailsList::Changes => "Changes",
    }
}

fn header(ui: &mut Ui, title: &str, note: &str, openness: f32) -> Response {
    widgets::row(ui, 30.0, title, |p, rect, hovered| {
        let middle = rect.center().y;
        let left = pos2(rect.left() + 8.0, middle);
        let font = theme::medium(14.0);
        let title = p.text(left, Align2::LEFT_CENTER, title, font, color::text());
        let chevron = pos2(title.right() + 12.0, middle);
        let chevron = Rect::from_center_size(chevron, Vec2::splat(12.0));
        let tint = if hovered {
            color::secondary()
        } else {
            color::muted()
        };
        icons::chevron(p, chevron, openness, tint);
        let right = pos2(rect.right() - 8.0, middle);
        let font = theme::mono(12.5);
        p.text(right, Align2::RIGHT_CENTER, note, font, color::muted());
    })
}
