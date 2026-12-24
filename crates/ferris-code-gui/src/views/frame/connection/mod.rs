mod card;
mod notice;

use eframe::egui::{Id, Ui};

use crate::state::store::Link;
use crate::ui::motion;
use crate::ui::motion::frame_pacing;
use crate::ui::widgets::Shimmer;
use crate::views::ViewContext;

pub use card::card;
pub use notice::{notice, room_for_notice};

const FAILED_AFTER: f64 = 1.6;
pub fn arrived(ui: &Ui, cx: &ViewContext<'_>) -> f32 {
    let ready = cx.store.ready();
    if !ready {
        frame_pacing::next_frame(ui.ctx(), frame_pacing::CALM);
    }
    let still = cx.state.reduce_motion;
    motion::arrival(ui.ctx(), Id::unique("anim-arrival"), ready, still)
}

pub fn shimmer(cx: &ViewContext<'_>, arrived: f32) -> Shimmer {
    let shown = motion::ramp(0.2, 0.55, cx.time - cx.store.link_since);
    let shown = if cx.store.ready() { 1.0 } else { shown };
    Shimmer::new(cx.time, cx.state.reduce_motion, shown * (1.0 - arrived))
}

pub fn in_trouble(cx: &ViewContext<'_>) -> bool {
    match cx.store.link {
        Link::Online => false,
        Link::Searching => failed(cx) > 0.5,
        Link::Incompatible | Link::Lost => true,
    }
}

fn failed(cx: &ViewContext<'_>) -> f32 {
    if cx.store.link == Link::Incompatible {
        return 1.0;
    }
    let waited = cx.time - cx.store.link_since;
    motion::ramp(FAILED_AFTER, FAILED_AFTER + 0.5, waited)
}
