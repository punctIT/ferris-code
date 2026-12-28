use eframe::egui::{
    EventFilter, Frame, Id, Margin, Rect, RichText, Role, Stroke, TextEdit, Ui, UiBuilder,
    WidgetInfo, vec2,
};

use common::SessionId;

use crate::state::LineNotes;
use crate::ui::icons::Icon;
use crate::ui::theme::{self, color};
use crate::ui::widgets::{self, IconButton, keys::wants_to_send};
use crate::views::session::composer::send_mark;

const HINT: &str = "What should change here?";
const MOST_WIDTH: f32 = 620.0;
const LEAST_WIDTH: f32 = 180.0;
const BUTTON: f32 = 28.0;
const BETWEEN: f32 = 4.0;
const AROUND: f32 = 8.0;
const MOST_HEIGHT: f32 = 140.0;

pub fn line_note_input(session: SessionId, path: &str) -> Id {
    Id::unique(("line-note", session.0, path))
}

pub fn line_note(
    ui: &mut Ui,
    notes: &mut LineNotes,
    input: Id,
    gutter: f32,
    online: bool,
    with_enter: bool,
) -> bool {
    let Some(note) = &mut notes.open else {
        return false;
    };
    let focused = ui.memory(|m| m.has_focus(input));
    let mut sends = focused && wants_to_send(ui, with_enter);
    let mut closes = false;
    let seen = ui.clip_rect();
    let left = seen.left().max(ui.cursor().left()) + gutter;
    let width = (seen.right() - left - 2.0 * AROUND).clamp(LEAST_WIDTH, MOST_WIDTH);
    let place = Rect::from_min_size(
        ui.cursor().min.max(vec2(left, 0.0).to_pos2()) + vec2(0.0, AROUND),
        vec2(width, f32::INFINITY),
    );
    let line = if focused {
        color::accent()
    } else {
        color::input_border()
    };
    let frame = Frame::new()
        .fill(color::surface())
        .stroke(Stroke::new(1.0, line))
        .corner_radius(12)
        .inner_margin(Margin {
            left: 12,
            right: 6,
            top: 5,
            bottom: 5,
        });
    let was_just_opened = note.is_new;
    let mut inside = ui.new_child(UiBuilder::new().max_rect(place));
    let shown = frame.show(&mut inside, |ui| {
        ui.set_width(ui.available_width());
        let room = (2.0 * BUTTON + 2.0 * BETWEEN) as i8;
        let edit = TextEdit::multiline(&mut note.text)
            .id(input)
            .frame(Frame::new().inner_margin(Margin {
                left: 0,
                right: room,
                top: 5,
                bottom: 5,
            }))
            .hint_text(RichText::new(HINT).color(color::muted()))
            .font(theme::sans(13.5))
            .text_color(color::text())
            .desired_rows(1)
            .desired_width(f32::INFINITY)
            .event_filter(EventFilter {
                tab: false,
                horizontal_arrows: true,
                vertical_arrows: true,
                escape: true,
            });
        let written = widgets::scrolled_text(ui, input, MOST_HEIGHT, |ui| ui.add(edit));
        written.widget_info(|| WidgetInfo::labeled(Role::TextInput, true, HINT));
        if std::mem::take(&mut note.is_new) {
            written.request_focus();
        }
        let ready = online && !note.text.trim().is_empty();
        let corner = ui.min_rect().right_bottom();
        let buttons = vec2(2.0 * BUTTON + BETWEEN, BUTTON);
        let spot = Rect::from_min_max(corner - buttons, corner);
        ui.scope_builder(UiBuilder::new().max_rect(spot), |ui| {
            ui.spacing_mut().item_spacing.x = BETWEEN;
            ui.horizontal(|ui| {
                closes = ui
                    .add(IconButton::new(Icon::Close, "Close").size(BUTTON, 13.0))
                    .clicked();
                sends |= send_mark(ui, BUTTON, false, ready).clicked();
            });
        });
        sends &= ready;
    });
    let height = shown.response.rect.height() + 2.0 * AROUND;
    ui.advance_cursor_after_rect(Rect::from_min_size(ui.cursor().min, vec2(width, height)));
    if was_just_opened {
        let middle = seen.center().x;
        let whole = shown.response.rect.expand(AROUND);
        ui.scroll_to_rect(whole.with_min_x(middle).with_max_x(middle), None);
    }
    if closes {
        notes.open = None;
    }
    sends
}
