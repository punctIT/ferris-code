use eframe::egui::text::{CCursor, CCursorRange};
use eframe::egui::{
    Align, FontId, Frame, Id, Key, Layout, Margin, Rect, Response, RichText, Role, Sense, Stroke,
    StrokeKind, TextEdit, Ui, UiBuilder, WidgetInfo, pos2, vec2,
};

use crate::ui::theme::{self, color};

const HEIGHT: f32 = 40.0;
const PAD: f32 = 13.0;

pub struct TextField<'a> {
    label: &'a str,
    hint: &'a str,
    font: FontId,
    id: Option<Id>,
    password: bool,
    reserved: f32,
    longest: usize,
    height: f32,
    select_all: bool,
}

impl<'a> TextField<'a> {
    pub fn new(label: &'a str) -> Self {
        Self {
            label,
            hint: "",
            font: theme::sans(14.0),
            id: None,
            password: false,
            reserved: 0.0,
            longest: usize::MAX,
            height: HEIGHT,
            select_all: false,
        }
    }

    pub fn hint(mut self, hint: &'a str) -> Self {
        self.hint = hint;
        self
    }

    pub fn font(mut self, font: FontId) -> Self {
        self.font = font;
        self
    }

    pub fn id(mut self, id: Id) -> Self {
        self.id = Some(id);
        self
    }

    pub fn password(mut self, password: bool) -> Self {
        self.password = password;
        self
    }

    pub fn reserved(mut self, width: f32) -> Self {
        self.reserved = width;
        self
    }

    pub fn longest(mut self, chars: usize) -> Self {
        self.longest = chars;
        self
    }

    pub fn height(mut self, height: f32) -> Self {
        self.height = height;
        self
    }

    pub fn select_all(mut self, select: bool) -> Self {
        self.select_all = select;
        self
    }

    pub fn show(self, ui: &mut Ui, text: &mut String) -> Response {
        let (rect, _) =
            ui.allocate_exact_size(vec2(ui.available_width(), self.height), Sense::hover());
        ui.painter().rect_filled(rect, 9, color::bg());
        let inner = Rect::from_min_max(
            pos2(rect.left() + PAD, rect.center().y - 10.0),
            pos2(rect.right() - PAD - self.reserved, rect.center().y + 10.0),
        );
        let mut line = ui.new_child(
            UiBuilder::new()
                .max_rect(inner)
                .layout(Layout::left_to_right(Align::Center)),
        );
        line.spacing_mut().interact_size.y = 0.0;
        let hint = RichText::new(self.hint)
            .font(theme::sans(13.5))
            .color(color::disabled());
        let mut edit = TextEdit::singleline(text)
            .frame(Frame::NONE)
            .margin(Margin::ZERO)
            .password(self.password)
            .char_limit(self.longest)
            .hint_text(hint)
            .font(self.font)
            .text_color(color::text())
            .desired_width(inner.width());
        if let Some(id) = self.id {
            edit = edit.id(id);
        }
        let mut output = edit.show(&mut line);
        let resp = output.response.response;
        resp.widget_info(|| WidgetInfo::labeled(Role::TextInput, true, self.label));
        if self.select_all {
            resp.request_focus();
            let end = CCursor::new(text.chars().count());
            let everything = CCursorRange::two(CCursor::new(0), end);
            output.state.cursor.set_char_range(Some(everything));
            output.state.store(ui.ctx(), resp.id);
        }
        let border = if resp.has_focus() {
            color::muted()
        } else {
            color::input_border()
        };
        ui.painter()
            .rect_stroke(rect, 9, Stroke::new(1.0, border), StrokeKind::Inside);
        resp
    }
}

pub fn submitted(ui: &Ui, field: &Response) -> bool {
    field.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter))
}
