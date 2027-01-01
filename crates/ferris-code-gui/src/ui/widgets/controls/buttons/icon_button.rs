use eframe::egui::{
    Color32, CursorIcon, Rect, Response, Role, Sense, Ui, Vec2, Widget, WidgetInfo,
};

use crate::ui::icons::{self, Icon};
use crate::ui::theme::color;

pub struct IconButton {
    icon: Icon,
    size: f32,
    icon_size: f32,
    color: Color32,
    active: bool,
    label: &'static str,
}

impl IconButton {
    pub fn new(icon: Icon, label: &'static str) -> Self {
        Self {
            icon,
            size: 36.0,
            icon_size: 18.0,
            color: color::secondary(),
            active: false,
            label,
        }
    }

    pub fn size(mut self, size: f32, icon_size: f32) -> Self {
        self.size = size;
        self.icon_size = icon_size;
        self
    }

    pub fn color(mut self, color: Color32) -> Self {
        self.color = color;
        self
    }

    pub fn active(mut self, active: bool) -> Self {
        self.active = active;
        self
    }
}

impl Widget for IconButton {
    fn ui(self, ui: &mut Ui) -> Response {
        let (rect, resp) = ui.allocate_exact_size(Vec2::splat(self.size), Sense::click());
        resp.widget_info(|| WidgetInfo::labeled(Role::Button, ui.is_enabled(), self.label));
        if ui.is_rect_visible(rect) {
            let hovered = resp.hovered();
            let bg = if self.active {
                color::selected()
            } else if hovered {
                color::surface()
            } else {
                Color32::TRANSPARENT
            };
            ui.painter().rect_filled(rect, 8, bg);
            let fg = if self.active {
                color::accent_text()
            } else if hovered {
                color::text()
            } else {
                self.color
            };
            let icon_rect = Rect::from_center_size(rect.center(), Vec2::splat(self.icon_size));
            icons::paint(ui.painter(), icon_rect, self.icon, fg);
        }
        resp.on_hover_cursor(CursorIcon::PointingHand)
            .on_hover_text(self.label)
    }
}
