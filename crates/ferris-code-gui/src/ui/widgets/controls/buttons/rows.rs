use eframe::egui::{
    self, Color32, CursorIcon, Painter, Pos2, Rect, Response, Role, Sense, Ui, Vec2, WidgetInfo,
};

use crate::ui::icons::{self, Icon};
use crate::ui::theme::{self, color};

pub fn row(
    ui: &mut Ui,
    height: f32,
    label: &str,
    paint: impl FnOnce(&Painter, Rect, bool),
) -> Response {
    let (rect, resp) =
        ui.allocate_exact_size(Vec2::new(ui.available_width(), height), Sense::click());
    resp.widget_info(|| WidgetInfo::labeled(Role::Button, ui.is_enabled(), label));
    if ui.is_rect_visible(rect) {
        let hovered = resp.hovered();
        if hovered {
            ui.painter().rect_filled(rect, 8, color::surface());
        }
        paint(ui.painter(), rect, hovered);
    }
    resp.on_hover_cursor(CursorIcon::PointingHand)
}

pub fn nav_row(
    ui: &mut Ui,
    icon: Icon,
    icon_color: Color32,
    label: &str,
    shortcut: Option<&str>,
) -> Response {
    row(ui, 40.0, label, |p, rect, _| {
        let icon_rect = Rect::from_center_size(
            Pos2::new(rect.left() + 10.0 + 9.0, rect.center().y),
            Vec2::splat(18.0),
        );
        icons::paint(p, icon_rect, icon, icon_color);
        p.text(
            Pos2::new(icon_rect.right() + 12.0, rect.center().y),
            egui::Align2::LEFT_CENTER,
            label,
            theme::sans(14.5),
            color::text(),
        );
        if let Some(keys) = shortcut {
            p.text(
                Pos2::new(rect.right() - 10.0, rect.center().y),
                egui::Align2::RIGHT_CENTER,
                keys,
                theme::mono(11.5),
                color::muted(),
            );
        }
    })
}
