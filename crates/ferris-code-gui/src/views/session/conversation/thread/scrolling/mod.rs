mod nearby;
mod place;

use eframe::egui::scroll_area::ScrollAreaOutput;
use eframe::egui::{Id, ScrollArea, Sense, Ui, vec2};

use common::{Message, MessageId, Role, Wanted};

use crate::state::EarlierWish;
use crate::state::store::OpenSession;
use crate::ui::text::selection;
use crate::ui::widgets;
use crate::views::ViewContext;

pub(in crate::views::session::conversation) use nearby::Nearby;
use place::Seen;

const SCREENS_AHEAD: f32 = 1.5;

#[derive(Clone, Copy, Default)]
struct Place {
    offset: f32,
    is_the_end: bool,
}

pub(in crate::views::session::conversation) fn scroll_area(ui: &Ui, place: Id) -> ScrollArea {
    let area = ScrollArea::vertical();
    match ui.data_mut(|d| d.remove_temp::<Place>(place)) {
        Some(place) => area
            .vertical_scroll_offset(place.offset)
            .stick_to_bottom(place.is_the_end),
        None => area.stick_to_bottom(true),
    }
}

pub(in crate::views::session::conversation) fn keep_the_place(
    ui: &Ui,
    cx: &mut ViewContext<'_>,
    open: &OpenSession,
    place: Id,
    shown: &ScrollAreaOutput<Nearby>,
) {
    let nearby = &shown.inner;
    let offset = shown.state.unclamped_offset().y;
    let now = Seen {
        width: shown.inner_rect.width(),
        height: shown.content_size.y,
        room: shown.inner_rect.height(),
        offset,
        first: open.messages.first().map(|message| message.id),
        question: newest_question(open),
        reading: nearby.at(offset, &open.messages),
    };
    let known = Id::unique(("seen of the conversation", open.summary.id.0));
    let before = ui.data_mut(|d| {
        let before = d.get_temp::<Seen>(known);
        d.insert_temp(known, now);
        before
    });
    let place_now = |reading| nearby.place_of(reading, &open.messages);
    if let Some(offset) = before.and_then(|before| now.goes_to(&before, place_now)) {
        let to = Place {
            offset,
            is_the_end: offset >= now.end() - 1.0,
        };
        ui.data_mut(|d| d.insert_temp(place, to));
        ui.ctx().request_discard("the conversation changed");
        return;
    }
    if before.is_none() {
        ui.ctx().request_repaint();
        return;
    }
    let wish = if now.offset < SCREENS_AHEAD * now.room {
        Some(EarlierWish::Read(Wanted::OnePage))
    } else if selection::is_held(ui.ctx()) {
        None
    } else {
        let first = nearby.nothing_needed_before(&open.messages);
        first.map(EarlierWish::LetGoBefore)
    };
    if let Some(wish) = wish {
        cx.state.earlier.add(open.summary.id, wish);
    }
}

fn newest_question(open: &OpenSession) -> Option<MessageId> {
    let asks = |message: &&Message| message.role == Role::User;
    let newest = open.messages.iter().rev().find(asks);
    newest.map(|message| message.id)
}

pub(in crate::views::session::conversation) fn more_above(ui: &mut Ui, cx: &ViewContext<'_>) {
    let room = vec2(ui.available_width(), 12.0);
    let (rect, _) = ui.allocate_exact_size(room, Sense::hover());
    widgets::pulse(ui.painter(), rect.center(), cx.time, cx.state.reduce_motion);
}

#[cfg(test)]
mod tests {
    use eframe::egui::{Context, RawInput, Rect, pos2};

    use super::*;

    #[test]
    fn a_place_is_kept_also_after_the_end_was_seen() {
        let ctx = Context::default();
        let place = Id::unique("place");
        let offset = |height: f32| {
            let screen = Rect::from_min_size(pos2(0.0, 0.0), vec2(400.0, 300.0));
            let input = RawInput {
                screen_rect: Some(screen),
                ..Default::default()
            };
            let mut offset = 0.0;
            let mut output = ctx.run_ui(input, |ui| {
                let shown = scroll_area(ui, place).show(ui, |ui| {
                    ui.allocate_exact_size(vec2(200.0, height), Sense::hover());
                });
                offset = shown.content_size.y - shown.state.unclamped_offset().y;
            });
            output.textures_delta.clear();
            offset
        };
        let goes_to = |offset: f32, is_the_end: bool| {
            let to = Place { offset, is_the_end };
            ctx.data_mut(|d| d.insert_temp(place, to));
        };
        offset(3000.0);
        let room = offset(3000.0);
        assert!(room <= 300.0);
        goes_to(1000.0, false);
        assert_eq!([offset(3000.0), offset(3000.0)], [2000.0; 2]);
        goes_to(3000.0 - room, true);
        assert_eq!([offset(3000.0), offset(3500.0)], [room; 2]);
    }
}
