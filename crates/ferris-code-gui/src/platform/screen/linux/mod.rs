mod cover;
mod overlay;
mod session;

use eframe::egui::{Pos2, Rect, ViewportBuilder, X11WindowType, pos2, vec2};
use x11rb::NONE;
use x11rb::protocol::randr::{ConnectionExt as _, MonitorInfo};
use x11rb::protocol::xproto::{ConnectionExt as _, KeyButMask, QueryPointerReply};

use crate::platform::screen::linux::session::{Session, session};

pub use cover::is_covered;
pub use overlay::Overlay;

pub fn floating(window: ViewportBuilder) -> ViewportBuilder {
    window
        .with_override_redirect(true)
        .with_window_type(X11WindowType::Notification)
}

pub fn can_float() -> bool {
    session().is_some_and(Session::is_see_through)
}

pub fn let_others_take_focus() {}

fn pointer() -> Option<QueryPointerReply> {
    let session = session()?;
    let asked = session.wire.query_pointer(session.root).ok()?;
    asked.reply().ok()
}

pub fn cursor() -> Option<Pos2> {
    let pointer = pointer()?;
    let is_known = pointer.child != NONE || !session::is_inside_wayland();
    is_known.then(|| pos2(f32::from(pointer.root_x), f32::from(pointer.root_y)))
}

pub fn primary_down() -> bool {
    pointer().is_some_and(|pointer| pointer.mask.contains(KeyButMask::BUTTON1))
}

pub fn refresh_rate() -> Option<f32> {
    let session = session()?;
    let asked = session.wire.randr_get_screen_info(session.root).ok()?;
    let rate = asked.reply().ok()?.rate;
    (rate > 1).then(|| f32::from(rate))
}

fn monitors() -> Vec<MonitorInfo> {
    let known = session().and_then(|session| {
        let asked = session.wire.randr_get_monitors(session.root, true).ok()?;
        asked.reply().ok()
    });
    known.map(|known| known.monitors).unwrap_or_default()
}

fn bounds(monitor: &MonitorInfo) -> Rect {
    Rect::from_min_size(
        pos2(f32::from(monitor.x), f32::from(monitor.y)),
        vec2(f32::from(monitor.width), f32::from(monitor.height)),
    )
}

pub fn on_screen(place: Rect) -> bool {
    let monitors = monitors();
    monitors.is_empty() || monitors.iter().any(|one| bounds(one).intersects(place))
}

pub fn work_area() -> Option<Rect> {
    let session = session()?;
    let monitors = monitors();
    let main = monitors.iter().find(|one| one.primary);
    let main = bounds(main.or(monitors.first())?);
    let desktop = session.number(session.root, session.atoms._NET_CURRENT_DESKTOP);
    let start = 4 * desktop.unwrap_or(0) as usize;
    let areas = session.numbers(session.root, session.atoms._NET_WORKAREA);
    let free = areas.get(start..start + 4).map(|area| {
        let [left, top, width, height] = [0, 1, 2, 3].map(|i| area[i] as f32);
        Rect::from_min_size(pos2(left, top), vec2(width, height)).intersect(main)
    });
    Some(free.filter(Rect::is_positive).unwrap_or(main))
}
