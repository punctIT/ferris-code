use eframe::egui::{
    EventFilter, Frame, Id, Key, Margin, Modifiers, Rect, RichText, Role, ScrollArea, Stroke,
    TextEdit, Ui, UiBuilder, Vec2, WidgetInfo,
};

use common::SessionId;

use crate::state::Action;
use crate::ui::theme::{self, color};
use crate::views::ViewContext;
use crate::views::session::composer::send_mark;

const SEND: f32 = 30.0;
const ROOM_TO_SEND: i8 = 38;
const MOST_HEIGHT: f32 = 160.0;

pub(super) struct Input {
    pub to: SessionId,
    pub label: &'static str,
    pub hint: &'static str,
    pub can_stop: bool,
    pub is_shown: bool,
    pub takes_focus: bool,
}

pub fn side_input(id: SessionId) -> Id {
    Id::unique(("side-input", id.0))
}

impl Input {
    pub fn show(self, ui: &mut Ui, cx: &mut ViewContext<'_>) {
        let input = side_input(self.to);
        let focused = ui.memory(|m| m.has_focus(input));
        let send = if cx.state.prefs.send_with_enter {
            Modifiers::NONE
        } else {
            Modifiers::COMMAND
        };
        if focused && ui.input_mut(|i| i.consume_key(send, Key::Enter)) {
            cx.act(Action::SendInSide(self.to));
        }
        let online = cx.store.online();
        let draft = cx.state.preview.drafts.entry(self.to).or_default();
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
                top: 6,
                bottom: 6,
            });
        let mut pressed = false;
        frame.show(ui, |ui| {
            let edit = TextEdit::multiline(&mut draft.text)
                .id(input)
                .frame(Frame::new().inner_margin(Margin {
                    left: 0,
                    right: ROOM_TO_SEND,
                    top: 6,
                    bottom: 6,
                }))
                .hint_text(RichText::new(self.hint).color(color::muted()))
                .font(theme::sans(14.0))
                .text_color(color::text())
                .desired_rows(1)
                .desired_width(f32::INFINITY)
                .event_filter(EventFilter {
                    tab: false,
                    horizontal_arrows: true,
                    vertical_arrows: true,
                    escape: true,
                });
            let area = ScrollArea::vertical()
                .id_salt(input)
                .max_height(MOST_HEIGHT)
                .min_scrolled_height(MOST_HEIGHT)
                .show(ui, |ui| ui.add(edit));
            let written = area.inner;
            written.widget_info(|| WidgetInfo::labeled(Role::TextInput, true, self.label));
            if self.takes_focus && !draft.was_shown {
                written.request_focus();
            }
            draft.was_shown |= self.is_shown;
            let ready = online && !draft.text.trim().is_empty();
            let corner = ui.min_rect().right_bottom();
            let spot = Rect::from_min_max(corner - Vec2::splat(SEND), corner);
            let mut spot = ui.new_child(UiBuilder::new().max_rect(spot));
            pressed = send_mark(&mut spot, SEND, self.can_stop, ready).clicked();
        });
        if pressed {
            cx.act(match self.can_stop {
                true => Action::StopAgent(self.to),
                false => Action::SendInSide(self.to),
            });
        }
    }
}
