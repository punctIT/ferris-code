use eframe::egui::{
    self, Align2, Color32, CursorIcon, FontId, Painter, Pos2, Rect, Response, Role, Sense, Stroke,
    StrokeKind, Ui, Vec2, Widget, WidgetInfo,
};

use crate::ui::icons::{self, Icon};
use crate::ui::theme::{self, color};
use crate::ui::widgets::truncated;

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

pub fn chip(
    ui: &mut Ui,
    icon: Icon,
    text: &str,
    label: &str,
    open: bool,
    max_width: f32,
) -> Response {
    let around = 8.0 + 14.0 + 6.0 + 8.0;
    let galley = truncated(
        ui.painter(),
        text,
        theme::mono(12.5),
        color::secondary(),
        max_width - around,
    );
    let size = Vec2::new(around + galley.size().x, 30.0);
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

pub fn picker(
    ui: &mut Ui,
    icon: Option<(Icon, Color32)>,
    text: &str,
    label: &str,
    open: bool,
) -> Response {
    let galley =
        ui.painter()
            .layout_no_wrap(text.to_owned(), theme::mono(12.5), color::secondary());
    let icon_w = if icon.is_some() { 15.0 } else { 0.0 };
    let text_w = galley.size().x;
    let gap = if icon.is_some() && text_w > 0.0 {
        7.0
    } else {
        0.0
    };
    let size = Vec2::new(10.0 + icon_w + gap + text_w + 5.0 + 11.0 + 8.0, 30.0);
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
            let at = Pos2::new(x + icon_w / 2.0, y);
            icons::paint(
                p,
                Rect::from_center_size(at, Vec2::splat(icon_w)),
                icon,
                tint,
            );
            x += icon_w + gap;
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

pub fn text_button(ui: &mut Ui, text: &str, font: FontId, color: Color32, label: &str) -> Response {
    let galley = ui.painter().layout_no_wrap(text.to_owned(), font, color);
    let size = Vec2::new(galley.size().x + 16.0, 30.0);
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
    resp.widget_info(|| WidgetInfo::labeled(Role::Button, ui.is_enabled(), label));
    if ui.is_rect_visible(rect) {
        if resp.hovered() {
            ui.painter().rect_filled(rect, 8, color::selected());
        }
        ui.painter()
            .galley(rect.center() - galley.size() / 2.0, galley, color);
    }
    resp.on_hover_cursor(CursorIcon::PointingHand)
        .on_hover_text(label)
}

#[derive(Clone, Copy)]
enum Tone {
    Strong,
    Quiet,
    Accent,
    Danger,
}

struct Paint {
    fill: Color32,
    border: Color32,
    text: Color32,
}

impl Paint {
    fn plain(fill: Color32, text: Color32) -> Self {
        Self {
            fill,
            border: fill,
            text,
        }
    }
}

impl Tone {
    fn paint(self, enabled: bool, hovered: bool) -> Paint {
        let quiet = |fill, border, text| Paint { fill, border, text };
        let clear = Color32::TRANSPARENT;
        match self {
            Self::Quiet if !enabled => quiet(clear, color::border(), color::disabled()),
            Self::Quiet => {
                let tint = color::strong();
                let fill = tint.gamma_multiply(if hovered { 0.1 } else { 0.04 });
                quiet(fill, tint.gamma_multiply(0.12), color::text())
            }
            _ if !enabled => Paint::plain(color::selected(), color::disabled()),
            Self::Strong if hovered => Paint::plain(color::strong(), color::bg()),
            Self::Strong => Paint::plain(color::text(), color::bg()),
            Self::Accent if hovered => Paint::plain(color::accent_hover(), color::on_accent()),
            Self::Accent => Paint::plain(color::accent(), color::on_accent()),
            Self::Danger if hovered => Paint::plain(color::red().gamma_multiply(0.85), color::bg()),
            Self::Danger => Paint::plain(color::red(), color::bg()),
        }
    }
}

pub struct Button<'a> {
    text: &'a str,
    tone: Tone,
    enabled: bool,
    size: Option<Vec2>,
}

impl<'a> Button<'a> {
    fn new(text: &'a str, tone: Tone) -> Self {
        Self {
            text,
            tone,
            enabled: true,
            size: None,
        }
    }

    pub fn strong(text: &'a str) -> Self {
        Self::new(text, Tone::Strong)
    }

    pub fn quiet(text: &'a str) -> Self {
        Self::new(text, Tone::Quiet)
    }

    pub fn accent(text: &'a str) -> Self {
        Self::new(text, Tone::Accent)
    }

    pub fn danger(text: &'a str) -> Self {
        Self::new(text, Tone::Danger)
    }

    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    pub fn size(mut self, size: Vec2) -> Self {
        self.size = Some(size);
        self
    }

    pub fn show(self, ui: &mut Ui) -> Response {
        let font = theme::medium(13.0);
        let measure = |p: &Painter| p.layout_no_wrap(self.text.into(), font.clone(), color::text());
        let size = self
            .size
            .unwrap_or_else(|| Vec2::new(measure(ui.painter()).size().x + 28.0, 34.0));
        let sense = if self.enabled {
            Sense::click()
        } else {
            Sense::hover()
        };
        let (rect, resp) = ui.allocate_exact_size(size, sense);
        resp.widget_info(|| WidgetInfo::labeled(Role::Button, self.enabled, self.text));
        let paint = self.tone.paint(self.enabled, resp.hovered());
        let border = Stroke::new(1.0, paint.border);
        let round = (size.y * 0.27).round();
        let p = ui.painter();
        p.rect(rect, round, paint.fill, border, StrokeKind::Inside);
        let middle = rect.center();
        p.text(middle, Align2::CENTER_CENTER, self.text, font, paint.text);
        if self.enabled {
            resp.on_hover_cursor(CursorIcon::PointingHand)
        } else {
            resp
        }
    }
}
