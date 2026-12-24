use eframe::egui::{
    Context, CursorIcon, Pos2, Rect, Role, Sense, Shadow, Stroke, Ui, Vec2, WidgetInfo,
    emath::easing, pos2, vec2,
};

use crate::mascot::{Mascot, MascotState};
use crate::state::SharedNotices;
use crate::state::popups::notices::{News, Notice};
use crate::ui::icons::Icon;
use crate::ui::motion::frame_pacing;
use crate::ui::surfaces::glass;
use crate::ui::theme::{self, color};
use crate::ui::widgets::{self, IconButton};

pub(super) const WIDTH: f32 = 360.0;
pub(super) const HEIGHT: f32 = 84.0;
pub(super) const GAP: f32 = 10.0;

const HEIGHT_ALONE: f32 = 62.0;
const PAD: f32 = 16.0;
const FERRIS: f32 = 84.0;
const NOTES: f32 = 28.0;
const BADGE: f32 = 14.0;
const CLOSE: f32 = 26.0;
const SLIDE: f32 = 56.0;
const ROOM_FIRST: f32 = 0.35;

#[derive(Clone, Copy)]
pub(super) struct Look {
    pub ferris: bool,
    pub still: bool,
}

#[derive(Clone, Copy)]
pub(super) enum Choice {
    Open,
    Close,
}

pub(super) struct Card {
    pub notice: Notice,
    pub rect: Rect,
    here: f32,
}

fn stack(list: &[Notice], corner: Pos2, look: Look) -> Vec<Card> {
    let size = vec2(WIDTH, if look.ferris { HEIGHT } else { HEIGHT_ALONE });
    let mut bottom = corner.y;
    let mut cards: Vec<Card> = list
        .iter()
        .rev()
        .map(|notice| {
            let presence = notice.presence();
            let room = easing::cubic_out((presence / (1.0 - ROOM_FIRST)).min(1.0));
            let here = easing::cubic_out(((presence - ROOM_FIRST) / (1.0 - ROOM_FIRST)).max(0.0));
            let left = corner.x - size.x + SLIDE * (1.0 - here);
            let rect = Rect::from_min_size(pos2(left, bottom - size.y), size);
            bottom -= (size.y + GAP) * room;
            Card {
                notice: notice.clone(),
                rect,
                here,
            }
        })
        .collect();
    cards.reverse();
    cards
}

pub(super) fn touches(cards: &[Card], pointer: Option<Pos2>) -> bool {
    pointer.is_some_and(|at| cards.iter().any(|card| card.rect.contains(at)))
}

pub(super) fn stack_after(
    notices: &SharedNotices,
    now: f64,
    pointer: Option<Pos2>,
    corner: Pos2,
    look: Look,
) -> Vec<Card> {
    let mut notices = notices.lock();
    let held = touches(&stack(notices.list(), corner, look), pointer);
    notices.pass(now, held, look.still);
    stack(notices.list(), corner, look)
}

pub(super) fn answer(notices: &SharedNotices, card: &Card, choice: Choice) {
    let session = card.notice.session;
    match choice {
        Choice::Open => notices.lock().open(session),
        Choice::Close => notices.lock().close(session),
    }
}

pub(super) fn pace(ctx: &Context, cards: &[Card], look: Look) {
    let moves = (look.ferris && !look.still) || cards.iter().any(|c| !c.notice.settled());
    let fps = if moves {
        frame_pacing::LIVELY
    } else {
        frame_pacing::CALM
    };
    frame_pacing::next_frame(ctx, fps);
}

impl Card {
    pub(super) fn show(&self, ui: &mut Ui, look: Look) -> Option<Choice> {
        ui.push_id(self.notice.session.0, |ui| {
            ui.multiply_opacity(self.here);
            self.contents(ui, look)
        })
        .inner
    }

    fn contents(&self, ui: &mut Ui, look: Look) -> Option<Choice> {
        let rect = self.rect;
        let (news, title) = (self.notice.news.label(), &self.notice.title);
        let open = ui.allocate_rect(rect, Sense::click());
        open.widget_info(|| WidgetInfo::labeled(Role::Button, true, format!("{news}: {title}")));
        let middle = rect.center().y;
        let corner = pos2(
            rect.right() - PAD / 2.0 - CLOSE / 2.0,
            rect.top() + 8.0 + CLOSE / 2.0,
        );
        let close_rect = Rect::from_center_size(corner, Vec2::splat(CLOSE));

        let border = if open.contains_pointer() {
            color::accent()
        } else {
            color::input_border()
        };
        let frame = glass::menu()
            .inner_margin(0)
            .corner_radius(14)
            .stroke(Stroke::new(1.0, border))
            .shadow(Shadow {
                offset: [0, 5],
                blur: 18,
                spread: 0,
                color: theme::shadow(120),
            });
        ui.painter().add(frame.paint(rect.shrink(1.0)));

        let left = if look.ferris {
            let feet = pos2(rect.left() + PAD, rect.bottom() - 11.0 - FERRIS / 2.0);
            let stand = Rect::from_min_size(feet, vec2(FERRIS, FERRIS / 2.0));
            ui.put(stand, Mascot::new(MascotState::Announcing).size(FERRIS));
            stand.right() + NOTES
        } else {
            let badge = pos2(rect.left() + PAD + BADGE, middle);
            match self.notice.news {
                News::AnswerReady => widgets::check_badge(ui.painter(), badge, BADGE),
                News::AnswerNeeded => widgets::question_badge(ui.painter(), badge, BADGE),
            }
            badge.x + BADGE + PAD * 0.75
        };
        self.words(ui, left, close_rect.left() - 4.0);

        let close = IconButton::new(Icon::Close, "Dismiss")
            .size(CLOSE, 13.0)
            .color(color::muted());
        if ui.put(close_rect, close).clicked() {
            Some(Choice::Close)
        } else if open.on_hover_cursor(CursorIcon::PointingHand).clicked() {
            Some(Choice::Open)
        } else {
            None
        }
    }

    fn words(&self, ui: &Ui, left: f32, right: f32) {
        let p = ui.painter();
        let room = right - left;
        let news = self.notice.news.label();
        let title = widgets::truncated(p, news, theme::medium(14.5), color::text(), room);
        let session = widgets::truncated(
            p,
            &self.notice.title,
            theme::sans(13.0),
            color::secondary(),
            room,
        );
        let height = title.size().y + 3.0 + session.size().y;
        let top = self.rect.center().y - height / 2.0;
        let below = top + title.size().y + 3.0;
        p.galley(pos2(left, top), title, color::text());
        p.galley(pos2(left, below), session, color::secondary());
    }
}

#[cfg(test)]
mod tests {
    use common::SessionId;

    use super::*;
    use crate::state::popups::notices::Notices;

    const CORNER: Pos2 = pos2(1000.0, 800.0);

    fn look(ferris: bool) -> Look {
        Look {
            ferris,
            still: false,
        }
    }

    fn three(now: f64) -> Notices {
        let mut notices = Notices::default();
        for id in 1..=3 {
            notices.raise(SessionId(id), News::AnswerReady, "Session");
        }
        let frames = (now * 60.0) as usize;
        for i in 0..=frames {
            notices.pass(i as f64 / 60.0, false, false);
        }
        notices
    }

    #[test]
    fn the_newest_is_in_the_corner_and_none_overlap() {
        for ferris in [true, false] {
            let cards = stack(three(2.0).list(), CORNER, look(ferris));
            assert_eq!(cards.len(), 3);
            assert_eq!(cards[2].rect.max, CORNER);
            for pair in cards.windows(2) {
                assert_eq!(pair[1].rect.top() - pair[0].rect.bottom(), GAP);
            }
        }
    }

    #[test]
    fn a_leaving_card_goes_aside_before_the_others_move() {
        let mut notices = three(2.0);
        notices.close(SessionId(3));
        notices.pass(2.0, false, false);
        notices.pass(2.05, false, false);
        let cards = stack(notices.list(), CORNER, look(true));
        assert!(cards[2].rect.right() > CORNER.x);
        assert!(CORNER.y - HEIGHT - GAP - cards[1].rect.bottom() < 2.0);
        for i in 0..60 {
            notices.pass(2.05 + f64::from(i) / 60.0, false, false);
        }
        let cards = stack(notices.list(), CORNER, look(true));
        assert_eq!(cards.len(), 2);
        assert_eq!(cards[1].rect.max, CORNER);
    }

    #[test]
    fn the_pointer_is_felt_only_on_the_cards() {
        let cards = stack(three(2.0).list(), CORNER, look(true));
        assert!(touches(&cards, Some(CORNER - vec2(20.0, 20.0))));
        assert!(!touches(&cards, Some(CORNER - vec2(20.0, HEIGHT + 5.0))));
        assert!(!touches(&cards, None));
    }
}
