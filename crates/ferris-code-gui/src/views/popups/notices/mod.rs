mod card;
mod window;

use eframe::egui::{Area, Context, Id, Order, vec2};

use crate::state::popups::notices::Place;
use crate::ui::motion;
use crate::views::ViewContext;
use crate::views::popups::notices::card::{Look, answer, pace, stack_after};

pub use window::NoticeWindow;

const EDGE: f32 = 16.0;
const TOAST_GAP: f32 = 10.0;

pub fn show(ctx: &Context, cx: &ViewContext<'_>, toast: f32) {
    let notices = &cx.state.notices;
    {
        let notices = notices.lock();
        if notices.place() != Place::Inside || notices.is_empty() {
            return;
        }
    }
    let look = Look {
        ferris: cx.state.prefs.show_mascot,
        still: cx.state.reduce_motion,
    };
    let above = if toast > 0.0 { toast + TOAST_GAP } else { 0.0 };
    let secs = if look.still { 0.0 } else { motion::PANEL_SECS };
    let lift = ctx.animate_value_with_time(Id::unique("notices-lift"), above, secs);
    let corner = ctx.content_rect().max - vec2(EDGE, EDGE + lift);
    let pointer = ctx.input(|i| i.pointer.hover_pos());

    let cards = stack_after(notices, cx.time, pointer, corner, look);
    for card in &cards {
        let id = Id::unique(("notice", card.notice.session.0));
        let area = Area::new(id)
            .order(Order::Foreground)
            .fixed_pos(card.rect.min)
            .constrain(false)
            .fade_in(false)
            .show(ctx, |ui| card.show(ui, look));
        ctx.move_to_top(area.response.layer_id);
        if let Some(choice) = area.inner {
            answer(notices, card, choice);
            ctx.request_repaint();
        }
    }
    pace(ctx, &cards, look);
}
