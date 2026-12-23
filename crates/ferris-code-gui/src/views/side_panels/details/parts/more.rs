use eframe::egui::{Align2, Id, Response, Ui, pos2};

use common::SessionId;

use crate::state::DetailsList;
use crate::ui::theme::{self, color};
use crate::ui::widgets;

const FIRST: usize = 6;

pub(in crate::views::side_panels::details) struct More {
    id: Id,
    count: usize,
}

impl More {
    pub(in crate::views::side_panels::details) fn new(
        list: DetailsList,
        session: SessionId,
        count: usize,
    ) -> Self {
        Self {
            id: Id::unique(("details-show-all", list, session.0)),
            count,
        }
    }

    fn all(&self, ui: &Ui) -> bool {
        ui.data(|data| data.get_temp(self.id)).unwrap_or(false)
    }

    pub(in crate::views::side_panels::details) fn shown(&self, ui: &Ui) -> usize {
        if self.all(ui) {
            self.count
        } else {
            self.count.min(FIRST)
        }
    }

    pub(in crate::views::side_panels::details) fn show(&self, ui: &mut Ui) {
        if self.count <= FIRST {
            return;
        }
        let all = self.all(ui);
        let label = if all { "Show less" } else { "Show more" };
        if link(ui, label).clicked() {
            ui.data_mut(|data| data.insert_temp(self.id, !all));
        }
    }
}

pub(in crate::views::side_panels::details) fn link(ui: &mut Ui, label: &str) -> Response {
    widgets::row(ui, 36.0, label, |p, rect, _| {
        let at = pos2(rect.left() + 8.0, rect.center().y);
        let font = theme::sans(13.5);
        p.text(at, Align2::LEFT_CENTER, label, font, color::secondary());
    })
}
