use eframe::egui::{
    Color32, CursorIcon, Pos2, Rect, Response, Role, Sense, Stroke, StrokeKind, Ui, Vec2,
    WidgetInfo,
};

use crate::ui::icons::{self, Icon};
use crate::ui::theme::{self, color};
use crate::ui::widgets::truncated;

const AROUND_CHIP: f32 = 8.0 + 14.0 + 6.0 + 8.0;

pub fn chip_width(ui: &Ui, text: &str) -> f32 {
    let font = theme::mono(12.5);
    let galley = (ui.painter()).layout_no_wrap(text.to_owned(), font, Color32::PLACEHOLDER);
    (AROUND_CHIP + galley.size().x).ceil()
}

pub fn chip(
    ui: &mut Ui,
    icon: Icon,
    text: &str,
    label: &str,
    open: bool,
    max_width: f32,
) -> Response {
    let galley = truncated(
        ui.painter(),
        text,
        theme::mono(12.5),
        color::secondary(),
        max_width - AROUND_CHIP,
    );
    let size = Vec2::new(AROUND_CHIP + galley.size().x, 30.0);
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
    resp.widget_info(|| WidgetInfo::labeled(Role::Button, ui.is_enabled(), label));
    if ui.is_rect_visible(rect) {
        let p = ui.painter();
        let fill = if open || resp.hovered() {
            color::selected()
        } else {
            color::bg()
        };
        p.rect(
            rect,
            8,
            fill,
            Stroke::new(1.0, color::border()),
            StrokeKind::Inside,
        );
        let icon_rect = Rect::from_center_size(
            Pos2::new(rect.left() + 8.0 + 7.0, rect.center().y),
            Vec2::splat(14.0),
        );
        icons::paint(p, icon_rect, icon, color::secondary());
        p.galley(
            Pos2::new(
                icon_rect.right() + 6.0,
                rect.center().y - galley.size().y / 2.0,
            ),
            galley,
            color::secondary(),
        );
    }
    let resp = resp.on_hover_cursor(CursorIcon::PointingHand);
    if open {
        resp
    } else {
        resp.on_hover_text(label)
    }
}

const PICKER_ICON: f32 = 15.0;

fn around_picker(icon: bool, text: &str) -> f32 {
    let icon = match (icon, text.is_empty()) {
        (false, _) => 0.0,
        (true, true) => PICKER_ICON,
        (true, false) => PICKER_ICON + 7.0,
    };
    10.0 + icon + 5.0 + 11.0 + 8.0
}

pub fn picker_width(ui: &Ui, icon: bool, text: &str) -> f32 {
    let font = theme::mono(12.5);
    let galley = (ui.painter()).layout_no_wrap(text.to_owned(), font, Color32::PLACEHOLDER);
    (around_picker(icon, text) + galley.size().x).ceil()
}

pub fn picker(
    ui: &mut Ui,
    icon: Option<(Icon, Color32)>,
    text: &str,
    label: &str,
    open: bool,
    max_width: f32,
) -> Response {
    let around = around_picker(icon.is_some(), text);
    let font = theme::mono(12.5);
    let tint = color::secondary();
    let galley = truncated(ui.painter(), text, font, tint, max_width - around);
    let text_w = galley.size().x;
    let size = Vec2::new((around + text_w).ceil().min(max_width), 30.0);
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
    resp.widget_info(|| WidgetInfo::labeled(Role::Button, ui.is_enabled(), label));
    if ui.is_rect_visible(rect) {
        let p = ui.painter();
        if open || resp.hovered() {
            p.rect_filled(rect, 8, color::selected());
        }
        let y = rect.center().y;
        let mut x = rect.left() + 10.0;
        if let Some((icon, tint)) = icon {
            let at = Pos2::new(x + PICKER_ICON / 2.0, y);
            let area = Rect::from_center_size(at, Vec2::splat(PICKER_ICON));
            icons::paint(p, area, icon, tint);
            x += PICKER_ICON + if text.is_empty() { 0.0 } else { 7.0 };
        }
        p.galley(
            Pos2::new(x, y - galley.size().y / 2.0),
            galley,
            color::secondary(),
        );
        let chevron = Pos2::new(x + text_w + 5.0 + 5.5, y);
        icons::paint(
            p,
            Rect::from_center_size(chevron, Vec2::splat(11.0)),
            Icon::ChevronDown,
            color::secondary(),
        );
    }
    let resp = resp.on_hover_cursor(CursorIcon::PointingHand);
    if open {
        resp
    } else {
        resp.on_hover_text(label)
    }
}
