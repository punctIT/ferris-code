use std::f32::consts::TAU;
use std::sync::Arc;

use eframe::egui::{
    self, Color32, CursorIcon, FontId, Galley, Painter, Pos2, Rect, Response, Role, Sense, Shape,
    Stroke, StrokeKind, Ui, Vec2, Widget, WidgetInfo, text::LayoutJob,
};

use crate::icons::{self, Icon};
use crate::theme::{self, color};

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

pub fn check_badge(painter: &Painter, center: Pos2, radius: f32) {
    painter.circle_filled(center, radius, color::GREEN_BADGE);
    let r = Rect::from_center_size(center, Vec2::splat(radius * 2.0));
    let p = |x: f32, y: f32| icons::grid_point(r, x, y);
    painter.add(Shape::line(
        vec![p(7.5, 12.5), p(10.5, 15.5), p(16.5, 9.0)],
        Stroke::new(radius * 0.22, color::GREEN),
    ));
}

pub fn divider(ui: &mut Ui, inset: f32) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 1.0), Sense::hover());
    ui.painter().hline(
        (rect.left() + inset)..=(rect.right() - inset),
        rect.center().y,
        Stroke::new(1.0, color::DIVIDER),
    );
}

pub fn toggle(ui: &mut Ui, on: bool, label: &str) -> Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(38.0, 22.0), Sense::click());
    resp.widget_info(|| WidgetInfo::selected(Role::CheckBox, ui.is_enabled(), on, label));
    let t = ui
        .ctx()
        .animate_bool_with_time(resp.id, on, if ui.is_enabled() { 0.16 } else { 0.0 });
    if ui.is_rect_visible(rect) {
        let off_bg = if resp.hovered() {
            color::INPUT_BORDER
        } else {
            color::SELECTED
        };
        let bg = lerp_color(off_bg, color::ACCENT, t);
        let p = ui.painter();
        p.rect_filled(rect, 11, bg);
        p.rect_stroke(
            rect,
            11,
            Stroke::new(1.0, lerp_color(color::INPUT_BORDER, color::ACCENT, t)),
            StrokeKind::Inside,
        );
        let x = egui::lerp(rect.left() + 11.0..=rect.right() - 11.0, t);
        let knob = lerp_color(color::SECONDARY, Color32::WHITE, t);
        p.circle_filled(Pos2::new(x, rect.center().y), 8.0, knob);
    }
    resp.on_hover_cursor(CursorIcon::PointingHand)
}

pub fn choice(ui: &mut Ui, id_salt: &str, options: &[&str], selected: usize) -> Option<usize> {
    let font = theme::sans(13.0);
    let widths: Vec<f32> = options
        .iter()
        .map(|o| {
            ui.painter()
                .layout_no_wrap((*o).to_owned(), font.clone(), color::TEXT)
                .size()
                .x
                + 24.0
        })
        .collect();
    let total: f32 = widths.iter().sum::<f32>() + 6.0;
    let (rect, _) = ui.allocate_exact_size(Vec2::new(total, 32.0), Sense::hover());
    let id = ui.make_persistent_id(("choice", id_salt));
    let at = ui.ctx().animate_value_with_time(id, selected as f32, 0.16);
    let p = ui.painter().clone();
    p.rect_filled(rect, 9, color::SIDEBAR);
    p.rect_stroke(rect, 9, Stroke::new(1.0, color::BORDER), StrokeKind::Inside);
    let mut lefts = Vec::with_capacity(widths.len());
    let mut x = rect.left() + 3.0;
    for w in &widths {
        lefts.push(x);
        x += w;
    }
    let lo = (at.floor() as usize).min(widths.len() - 1);
    let hi = (lo + 1).min(widths.len() - 1);
    let f = at - lo as f32;
    let hl_left = egui::lerp(lefts[lo]..=lefts[hi], f);
    let hl_w = egui::lerp(widths[lo]..=widths[hi], f);
    p.rect_filled(
        Rect::from_min_size(
            Pos2::new(hl_left, rect.top() + 3.0),
            Vec2::new(hl_w, rect.height() - 6.0),
        ),
        7,
        color::SEGMENT_ON,
    );
    let mut picked = None;
    for (i, option) in options.iter().enumerate() {
        let r = Rect::from_min_size(
            Pos2::new(lefts[i], rect.top()),
            Vec2::new(widths[i], rect.height()),
        );
        let resp = ui.interact(r, id.with(i), Sense::click());
        resp.widget_info(|| WidgetInfo::selected(Role::RadioButton, true, i == selected, *option));
        let fg = if i == selected {
            color::TEXT
        } else if resp.hovered() {
            color::SECONDARY
        } else {
            color::MUTED
        };
        p.text(
            r.center(),
            egui::Align2::CENTER_CENTER,
            *option,
            font.clone(),
            fg,
        );
        if resp.on_hover_cursor(CursorIcon::PointingHand).clicked() && i != selected {
            picked = Some(i);
        }
    }
    picked
}

pub fn lerp_color(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let mix = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).round() as u8;
    Color32::from_rgba_unmultiplied(
        mix(a.r(), b.r()),
        mix(a.g(), b.g()),
        mix(a.b(), b.b()),
        mix(a.a(), b.a()),
    )
}
