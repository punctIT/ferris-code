use eframe::egui::{
    Align, Align2, Color32, CursorIcon, Frame, Key, Layout, Margin, Rect, Response, RichText, Role,
    Sense, Stroke, StrokeKind, TextEdit, Ui, UiBuilder, WidgetInfo, pos2, vec2,
};

use crate::ui::theme::{self, color};

pub(super) fn submitted(ui: &Ui, resp: &Response) -> bool {
    resp.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter))
}

pub(super) fn field(
    ui: &mut Ui,
    text: &mut String,
    hint: &str,
    label: &str,
    password: bool,
    reserved: f32,
) -> Response {
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 40.0), Sense::hover());
    ui.painter().rect_filled(rect, 9, color::bg());
    let inner = Rect::from_min_max(
        pos2(rect.left() + 13.0, rect.center().y - 10.0),
        pos2(rect.right() - 13.0 - reserved, rect.center().y + 10.0),
    );
    let mut line = ui.new_child(
        UiBuilder::new()
            .max_rect(inner)
            .layout(Layout::left_to_right(Align::Center)),
    );
    line.spacing_mut().interact_size.y = 0.0;
    let resp = line.add(
        TextEdit::singleline(text)
            .frame(Frame::NONE)
            .margin(Margin::ZERO)
            .password(password)
            .hint_text(
                RichText::new(hint)
                    .font(theme::sans(13.5))
                    .color(color::disabled()),
            )
            .font(theme::mono(13.0))
            .text_color(color::text())
            .desired_width(inner.width()),
    );
    resp.widget_info(|| WidgetInfo::labeled(Role::TextInput, true, label));
    let border = if resp.has_focus() {
        color::muted()
    } else {
        color::input_border()
    };
    ui.painter()
        .rect_stroke(rect, 9, Stroke::new(1.0, border), StrokeKind::Inside);
    resp
}

pub(super) fn button(ui: &mut Ui, text: &str, primary: bool, enabled: bool) -> Response {
    let font = theme::medium(13.0);
    let width = ui
        .painter()
        .layout_no_wrap(text.to_owned(), font.clone(), color::text())
        .size()
        .x;
    let sense = if enabled {
        Sense::click()
    } else {
        Sense::hover()
    };
    let (rect, resp) = ui.allocate_exact_size(vec2(width + 28.0, 34.0), sense);
    resp.widget_info(|| WidgetInfo::labeled(Role::Button, enabled, text));
    let hovered = enabled && resp.hovered();
    let (fill, border, fg) = match (primary, enabled) {
        (true, true) if hovered => (color::strong(), color::strong(), color::bg()),
        (true, true) => (color::text(), color::text(), color::bg()),
        (true, false) => (color::selected(), color::selected(), color::disabled()),
        (false, true) if hovered => (color::selected(), color::input_border(), color::text()),
        (false, true) => (Color32::TRANSPARENT, color::input_border(), color::text()),
        (false, false) => (Color32::TRANSPARENT, color::border(), color::disabled()),
    };
    let p = ui.painter();
    p.rect(rect, 9, fill, Stroke::new(1.0, border), StrokeKind::Inside);
    p.text(rect.center(), Align2::CENTER_CENTER, text, font, fg);
    if enabled {
        resp.on_hover_cursor(CursorIcon::PointingHand)
    } else {
        resp
    }
}
