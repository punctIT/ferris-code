use eframe::egui::{
    Align2, Color32, CursorIcon, Frame, Id, Margin, Popup, PopupCloseBehavior, Pos2, Rect,
    RectAlign, Response, RichText, Role, ScrollArea, Sense, Shadow, Stroke, Ui, Vec2, WidgetInfo,
    vec2,
};

use crate::ui::icons::{self, Icon};
use crate::ui::theme::{self, color};
use crate::ui::widgets::truncated;

const PAD: f32 = 10.0;
const ICON: f32 = 16.0;
const LIST_HEIGHT: f32 = 320.0;

pub fn popup_frame() -> Frame {
    Frame::new()
        .fill(color::surface())
        .stroke(Stroke::new(1.0, color::input_border()))
        .corner_radius(12)
        .inner_margin(Margin::same(6))
        .shadow(Shadow {
            offset: [0, 16],
            blur: 44,
            spread: 0,
            color: theme::shadow(150),
        })
}

pub fn dropdown(
    button: &Response,
    id: Id,
    place: RectAlign,
    width: f32,
    add: impl FnOnce(&mut Ui),
) {
    Popup::from_toggle_button_response(button)
        .id(id)
        .close_behavior(PopupCloseBehavior::CloseOnClickOutside)
        .align(place)
        .gap(8.0)
        .width(width)
        .frame(popup_frame())
        .show(|ui| {
            ui.spacing_mut().item_spacing.y = 1.0;
            add(ui);
        });
}

pub fn menu_list(ui: &mut Ui, add: impl FnOnce(&mut Ui)) {
    ScrollArea::vertical()
        .max_height(LIST_HEIGHT)
        .min_scrolled_height(LIST_HEIGHT)
        .auto_shrink([false, true])
        .show(ui, add);
}

pub fn menu_label(ui: &mut Ui, text: &str) {
    ui.add_space(6.0);
    ui.horizontal(|ui| {
        ui.add_space(PAD);
        ui.label(
            RichText::new(text)
                .font(theme::mono(11.5))
                .color(color::muted()),
        );
    });
    ui.add_space(2.0);
}

pub fn menu_divider(ui: &mut Ui) {
    ui.add_space(5.0);
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 1.0), Sense::hover());
    let across = rect.x_range().shrink(PAD);
    ui.painter()
        .hline(across, rect.center().y, Stroke::new(1.0, color::border()));
    ui.add_space(5.0);
}

pub fn menu_item(ui: &mut Ui, text: &str, note: Option<&str>) -> Response {
    let row = MenuRow::new(text);
    match note {
        Some(note) => row.note(note).show(ui),
        None => row.show(ui),
    }
}

pub struct MenuRow<'a> {
    title: &'a str,
    icon: Option<(Icon, Color32)>,
    detail: Option<&'a str>,
    note: Option<&'a str>,
    selected: Option<bool>,
    enabled: bool,
}

impl<'a> MenuRow<'a> {
    pub fn new(title: &'a str) -> Self {
        Self {
            title,
            icon: None,
            detail: None,
            note: None,
            selected: None,
            enabled: true,
        }
    }

    pub fn icon(mut self, icon: Icon, color: Color32) -> Self {
        self.icon = Some((icon, color));
        self
    }

    pub fn detail(mut self, detail: &'a str) -> Self {
        self.detail = Some(detail);
        self
    }

    pub fn note(mut self, note: &'a str) -> Self {
        self.note = Some(note);
        self
    }

    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = Some(selected);
        self
    }

    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    pub fn show(self, ui: &mut Ui) -> Response {
        let height = if self.detail.is_some() { 50.0 } else { 36.0 };
        let sense = if self.enabled {
            Sense::click()
        } else {
            Sense::hover()
        };
        let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), height), sense);
        resp.widget_info(|| match self.selected {
            Some(on) => WidgetInfo::selected(Role::RadioButton, self.enabled, on, self.title),
            None => WidgetInfo::labeled(Role::Button, self.enabled, self.title),
        });
        if ui.is_rect_visible(rect) {
            self.paint(ui, rect, self.enabled && resp.hovered());
        }
        if self.enabled {
            resp.on_hover_cursor(CursorIcon::PointingHand)
        } else {
            resp
        }
    }

    fn paint(&self, ui: &Ui, rect: Rect, hovered: bool) {
        let p = ui.painter();
        let selected = self.selected == Some(true);
        if selected {
            p.rect_filled(rect, 8, color::selected());
        } else if hovered {
            p.rect_filled(rect, 8, color::selected().gamma_multiply(0.6));
        }

        let mut left = rect.left() + PAD;
        if let Some((icon, tint)) = self.icon {
            let at = Pos2::new(left + ICON / 2.0, rect.center().y);
            icons::paint(p, Rect::from_center_size(at, Vec2::splat(ICON)), icon, tint);
            left += ICON + 11.0;
        }
        let mut right = rect.right() - PAD;
        if selected {
            let at = Pos2::new(right - 7.5, rect.center().y);
            icons::paint(
                p,
                Rect::from_center_size(at, Vec2::splat(15.0)),
                Icon::Check,
                color::accent_text(),
            );
            right -= 15.0 + PAD;
        }
        if let Some(note) = self.note {
            let at = Pos2::new(right, rect.center().y);
            let font = theme::mono(11.5);
            let drawn = p.text(at, Align2::RIGHT_CENTER, note, font, color::muted());
            right = drawn.left() - PAD;
        }

        let fg = if self.enabled {
            color::text()
        } else {
            color::disabled()
        };
        let title = truncated(p, self.title, theme::sans(13.5), fg, right - left);
        let Some(detail) = self.detail else {
            let top = rect.center().y - title.size().y / 2.0;
            p.galley(Pos2::new(left, top), title, fg);
            return;
        };
        let detail = truncated(p, detail, theme::sans(12.0), color::muted(), right - left);
        let top = rect.center().y - (title.size().y + 1.0 + detail.size().y) / 2.0;
        let below = top + title.size().y + 1.0;
        p.galley(Pos2::new(left, top), title, fg);
        p.galley(Pos2::new(left, below), detail, color::muted());
    }
}
