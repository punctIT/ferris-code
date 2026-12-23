use eframe::egui::{
    Align2, Color32, CursorIcon, Frame, Painter, Pos2, Rect, Role, Sense, Stroke, Ui, Vec2,
    WidgetInfo, pos2,
};

use crate::ui::icons::{self, Icon};
use crate::ui::theme::{self, color};
use crate::ui::widgets;

const ROW: f32 = 56.0;
const INSET: f32 = 14.0;
const ICON: f32 = 17.0;
const CHEVRON: f32 = 12.0;

pub(super) fn card(ui: &mut Ui, rows: impl FnOnce(&mut Ui)) {
    Frame::new()
        .fill(color::tasks_bg())
        .stroke(Stroke::new(1.0, color::border()))
        .corner_radius(12)
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.spacing_mut().item_spacing.y = 0.0;
            rows(ui);
        });
}

pub(super) fn between(ui: &mut Ui) {
    widgets::divider(ui, INSET);
}

pub(super) struct Reference<'a> {
    pub(super) icon: Option<(Icon, Color32)>,
    pub(super) title: &'a str,
    pub(super) about: &'a str,
    pub(super) label: String,
}

impl Reference<'_> {
    pub(super) fn show(self, ui: &mut Ui, status: impl FnOnce(&Painter, Pos2) -> f32) -> bool {
        let size = Vec2::new(ui.available_width(), ROW);
        let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
        resp.widget_info(|| WidgetInfo::labeled(Role::Button, true, &self.label));
        if ui.is_rect_visible(rect) {
            let p = ui.painter();
            if resp.hovered() {
                p.rect_filled(rect.shrink(4.0), 9, color::surface());
            }
            self.paint(p, rect, resp.hovered(), status);
        }
        resp.on_hover_cursor(CursorIcon::PointingHand).clicked()
    }

    fn paint(
        &self,
        p: &Painter,
        rect: Rect,
        hovered: bool,
        status: impl FnOnce(&Painter, Pos2) -> f32,
    ) {
        let middle = rect.center().y;
        let chevron = Rect::from_center_size(
            pos2(rect.right() - INSET - CHEVRON / 2.0, middle),
            Vec2::splat(CHEVRON),
        );
        let tint = if hovered {
            color::text()
        } else {
            color::muted()
        };
        icons::paint(p, chevron, Icon::ChevronRight, tint);
        let right = status(p, pos2(chevron.left() - 10.0, middle));

        let mut left = rect.left() + INSET;
        if let Some((icon, tint)) = self.icon {
            let center = pos2(left + ICON / 2.0, middle);
            icons::paint(
                p,
                Rect::from_center_size(center, Vec2::splat(ICON)),
                icon,
                tint,
            );
            left += ICON + 12.0;
        }
        let room = right - 12.0 - left;
        let line = |text: &str, font, tint, at: f32| {
            let text = widgets::truncated(p, text, font, tint, room);
            let top = middle + at - text.size().y / 2.0;
            p.galley(pos2(left, top), text, tint);
        };
        line(self.title, theme::medium(14.0), color::text(), -9.5);
        line(self.about, theme::sans(12.5), color::muted(), 10.5);
    }
}

pub(super) fn state(p: &Painter, end: Pos2, text: &str, tint: Color32, mark: Option<Icon>) -> f32 {
    let area = p.text(end, Align2::RIGHT_CENTER, text, theme::sans(12.5), tint);
    let Some(icon) = mark else {
        return area.left();
    };
    let center = pos2(area.left() - 12.0, end.y);
    icons::paint(
        p,
        Rect::from_center_size(center, Vec2::splat(13.0)),
        icon,
        tint,
    );
    center.x - 8.0
}
