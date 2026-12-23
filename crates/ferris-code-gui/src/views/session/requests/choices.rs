use eframe::egui::{
    CursorIcon, Frame, Id, Key, Margin, Modifiers, Rect, Response, RichText, Role, Sense, Stroke,
    StrokeKind, TextEdit, Ui, UiBuilder, Vec2, WidgetInfo, pos2, vec2,
};

use crate::state::ReplyState;
use crate::ui::theme::{self, color};
use crate::ui::widgets;

const ROW: f32 = 38.0;
const GAP: f32 = 4.0;
const NUMBER: f32 = 20.0;
const DIGITS: [Key; 9] = [
    Key::Num1,
    Key::Num2,
    Key::Num3,
    Key::Num4,
    Key::Num5,
    Key::Num6,
    Key::Num7,
    Key::Num8,
    Key::Num9,
];

pub(super) enum Picked {
    Option(usize),
    Words(String),
}

pub(super) fn choices(
    ui: &mut Ui,
    reply: &mut ReplyState,
    options: &[&str],
    own_words: &str,
    listens: bool,
) -> Option<Picked> {
    let writing = reply.selected == options.len();
    let mut picked = None;
    if listens {
        picked = keys(ui, reply, options.len(), writing);
    }
    ui.spacing_mut().item_spacing.y = GAP;
    for (i, option) in options.iter().enumerate() {
        let row = row(ui, i, reply.selected == i, option);
        let text = widgets::truncated(
            ui.painter(),
            option,
            theme::sans(14.0),
            color::text(),
            row.rect.width() - NUMBER - 36.0,
        );
        let left = row.rect.left() + 12.0 + NUMBER + 12.0;
        let at = pos2(left, row.rect.center().y - text.size().y / 2.0);
        let cut = text.elided;
        ui.painter().galley(at, text, color::text());
        let row = if cut { row.on_hover_text(*option) } else { row };
        if row.clicked() {
            reply.selected = i;
            picked = Some(Picked::Option(i));
        }
    }
    let own = own_row(ui, reply, options.len(), own_words);
    if own && picked.is_none() && listens && !reply.text.trim().is_empty() {
        picked = Some(Picked::Words(reply.text.trim().to_owned()));
    }
    ui.add_space(8.0);
    let hint = "↑ ↓ to choose · enter to confirm · esc to stop";
    ui.label(
        RichText::new(hint)
            .font(theme::mono(11.5))
            .color(color::muted()),
    );
    picked
}

fn keys(ui: &Ui, reply: &mut ReplyState, options: usize, writing: bool) -> Option<Picked> {
    let (down, up, enter, digit) = ui.input_mut(|i| {
        let down = i.consume_key(Modifiers::NONE, Key::ArrowDown);
        let up = i.consume_key(Modifiers::NONE, Key::ArrowUp);
        let enter = !writing && i.consume_key(Modifiers::NONE, Key::Enter);
        let mut digits = DIGITS.iter().take(options + 1);
        let digit = digits.position(|key| !writing && i.consume_key(Modifiers::NONE, *key));
        (down, up, enter, digit)
    });
    if enter {
        return Some(Picked::Option(reply.selected));
    }
    if down || up {
        reply.step(down, options + 1);
    }
    let digit = digit?;
    reply.selected = digit;
    (digit < options).then_some(Picked::Option(digit))
}

fn row(ui: &mut Ui, index: usize, selected: bool, label: &str) -> Response {
    let size = vec2(ui.available_width(), ROW);
    let (rect, row) = ui.allocate_exact_size(size, Sense::click());
    row.widget_info(|| WidgetInfo::selected(Role::RadioButton, true, selected, label));
    let p = ui.painter();
    let fill = if selected {
        color::selected()
    } else if row.hovered() {
        color::selected().gamma_multiply(0.6)
    } else {
        color::bg()
    };
    let border = if selected {
        color::accent()
    } else {
        color::border()
    };
    p.rect(rect, 9, fill, Stroke::new(1.0, border), StrokeKind::Inside);
    let number = Rect::from_center_size(
        pos2(rect.left() + 12.0 + NUMBER / 2.0, rect.center().y),
        Vec2::splat(NUMBER),
    );
    let tint = if selected {
        color::accent_text()
    } else {
        color::muted()
    };
    let digit = p.layout_no_wrap((index + 1).to_string(), theme::mono(12.5), tint);
    p.galley(number.center() - digit.size() / 2.0, digit, tint);
    row.on_hover_cursor(CursorIcon::PointingHand)
}

fn own_row(ui: &mut Ui, reply: &mut ReplyState, index: usize, hint: &str) -> bool {
    let selected = reply.selected == index;
    let row = row(ui, index, selected, hint);
    if row.clicked() {
        reply.selected = index;
    }
    let inner = Rect::from_min_max(
        pos2(
            row.rect.left() + 12.0 + NUMBER + 12.0,
            row.rect.center().y - 10.0,
        ),
        pos2(row.rect.right() - 12.0, row.rect.center().y + 10.0),
    );
    let mut line = ui.new_child(UiBuilder::new().max_rect(inner));
    line.spacing_mut().interact_size.y = 0.0;
    let hint = RichText::new(hint)
        .font(theme::sans(14.0))
        .color(color::muted());
    let field = line.add(
        TextEdit::singleline(&mut reply.text)
            .id(Id::unique("own-words"))
            .frame(Frame::NONE)
            .margin(Margin::ZERO)
            .hint_text(hint)
            .font(theme::sans(14.0))
            .text_color(color::text())
            .desired_width(inner.width()),
    );
    let entered = widgets::submitted(ui, &field);
    if field.gained_focus() || field.clicked() {
        reply.selected = index;
    } else if reply.selected == index && !field.has_focus() {
        field.request_focus();
    } else if reply.selected != index && field.has_focus() {
        field.surrender_focus();
    }
    entered
}
