//! Bucăți de UI refolosite peste tot: butoane cu iconiță, rânduri clicabile,
//! chip-uri, spinner, text trunchiat.

use std::f32::consts::TAU;
use std::sync::Arc;

use eframe::egui::{
    self, Color32, CursorIcon, FontId, Galley, Painter, Pos2, Rect, Response, Role, Sense, Shape,
    Stroke, StrokeKind, Ui, Vec2, Widget, WidgetInfo, text::LayoutJob,
};

use crate::icons::{self, Icon};
use crate::theme::{self, color};

/// Buton pătrat cu o iconiță: transparent, cu fundal la hover.
pub struct IconButton {
    icon: Icon,
    size: f32,
    icon_size: f32,
    color: Color32,
    active: bool,
    label: &'static str,
}

impl IconButton {
    /// `label` e textul pentru tooltip și cititoarele de ecran.
    pub fn new(icon: Icon, label: &'static str) -> Self {
        Self {
            icon,
            size: 36.0,
            icon_size: 18.0,
            color: color::SECONDARY,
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

    /// Butonul e "apăsat" (de ex. panoul din dreapta e deschis).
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
                color::SELECTED
            } else if hovered {
                color::SURFACE
            } else {
                Color32::TRANSPARENT
            };
            ui.painter().rect_filled(rect, 8, bg);
            let fg = if self.active {
                color::ACCENT_TEXT
            } else if hovered {
                color::TEXT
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

/// Un rând clicabil pe toată lățimea, cu fundal la hover. `paint` desenează conținutul.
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
            ui.painter().rect_filled(rect, 8, color::SURFACE);
        }
        paint(ui.painter(), rect, hovered);
    }
    resp.on_hover_cursor(CursorIcon::PointingHand)
}

/// Rândurile din sidebar ("New", "Search" ...): iconiță, text, poate o scurtătură în dreapta.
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
            color::TEXT,
        );
        if let Some(keys) = shortcut {
            p.text(
                Pos2::new(rect.right() - 10.0, rect.center().y),
                egui::Align2::RIGHT_CENTER,
                keys,
                theme::mono(11.5),
                color::MUTED,
            );
        }
    })
}

/// Chip-urile din composer (folder, branch): contur, iconiță mică, text mono.
pub fn chip(ui: &mut Ui, icon: Icon, text: &str, label: &str) -> Response {
    let galley = ui
        .painter()
        .layout_no_wrap(text.to_owned(), theme::mono(12.5), color::SECONDARY);
    let size = Vec2::new(8.0 + 14.0 + 6.0 + galley.size().x + 8.0, 30.0);
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
    resp.widget_info(|| WidgetInfo::labeled(Role::Button, ui.is_enabled(), label));
    if ui.is_rect_visible(rect) {
        let p = ui.painter();
        let fill = if resp.hovered() {
            color::SURFACE
        } else {
            color::BG
        };
        p.rect(
            rect,
            8,
            fill,
            Stroke::new(1.0, color::BORDER),
            StrokeKind::Inside,
        );
        let icon_rect = Rect::from_center_size(
            Pos2::new(rect.left() + 8.0 + 7.0, rect.center().y),
            Vec2::splat(14.0),
        );
        icons::paint(p, icon_rect, icon, color::SECONDARY);
        p.galley(
            Pos2::new(
                icon_rect.right() + 6.0,
                rect.center().y - galley.size().y / 2.0,
            ),
            galley,
            color::SECONDARY,
        );
    }
    resp.on_hover_cursor(CursorIcon::PointingHand)
        .on_hover_text(label)
}

/// Un buton doar cu text (de ex. modul de permisiuni din composer).
pub fn text_button(ui: &mut Ui, text: &str, font: FontId, color: Color32, label: &str) -> Response {
    let galley = ui.painter().layout_no_wrap(text.to_owned(), font, color);
    let size = Vec2::new(galley.size().x + 16.0, 30.0);
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
    resp.widget_info(|| WidgetInfo::labeled(Role::Button, ui.is_enabled(), label));
    if ui.is_rect_visible(rect) {
        if resp.hovered() {
            ui.painter().rect_filled(rect, 8, color::SELECTED);
        }
        ui.painter()
            .galley(rect.center() - galley.size() / 2.0, galley, color);
    }
    resp.on_hover_cursor(CursorIcon::PointingHand)
        .on_hover_text(label)
}

/// Un singur rând de text, tăiat cu "…" dacă nu încape în `max_width`.
pub fn truncated(
    painter: &Painter,
    text: &str,
    font: FontId,
    color: Color32,
    max_width: f32,
) -> Arc<Galley> {
    let mut job = LayoutJob::simple_singleline(text.to_owned(), font, color);
    job.wrap = egui::text::TextWrapping::truncate_at_width(max_width.max(1.0));
    painter.layout_job(job)
}

/// Un cerc care se învârte (pasul la care lucrează agentul).
pub fn spinner(painter: &Painter, center: Pos2, radius: f32, time: f64, reduce_motion: bool) {
    painter.circle_stroke(center, radius, Stroke::new(2.0, color::INPUT_BORDER));
    let start = if reduce_motion {
        0.0
    } else {
        (time as f32 * TAU) % TAU
    };
    let pts: Vec<Pos2> = (0..=12)
        .map(|i| {
            let a = start - TAU / 4.0 + (TAU / 4.0) * i as f32 / 12.0;
            center + Vec2::angled(a) * radius
        })
        .collect();
    painter.add(Shape::line(pts, Stroke::new(2.0, color::ACCENT_TEXT)));
}

/// Bulina verde cu bifă (pas terminat).
pub fn check_badge(painter: &Painter, center: Pos2, radius: f32) {
    painter.circle_filled(center, radius, color::GREEN_BADGE);
    let r = Rect::from_center_size(center, Vec2::splat(radius * 2.0));
    let p = |x: f32, y: f32| icons::grid_point(r, x, y);
    painter.add(Shape::line(
        vec![p(7.5, 12.5), p(10.5, 15.5), p(16.5, 9.0)],
        Stroke::new(radius * 0.22, color::GREEN),
    ));
}

/// O linie orizontală subțire (separator).
pub fn divider(ui: &mut Ui, inset: f32) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 1.0), Sense::hover());
    ui.painter().hline(
        (rect.left() + inset)..=(rect.right() - inset),
        rect.center().y,
        Stroke::new(1.0, color::DIVIDER),
    );
}
