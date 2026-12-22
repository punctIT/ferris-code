use eframe::egui::{Context, Id, emath::easing};

pub const PANEL_SECS: f32 = 0.22;
pub const SCENERY_SECS: f32 = 0.9;

pub fn openness(ctx: &Context, id: Id, open: bool, reduce_motion: bool) -> f32 {
    let secs = if reduce_motion { 0.0 } else { PANEL_SECS };
    ctx.animate_bool_with_time_and_easing(id, open, secs, easing::cubic_out)
}

pub fn presence(ctx: &Context, id: Id, shown: bool, reduce_motion: bool) -> f32 {
    let secs = if reduce_motion { 0.0 } else { SCENERY_SECS };
    ctx.animate_value_with_time(id, if shown { 1.0 } else { 0.0 }, secs)
}

pub fn eased(t: f32) -> f32 {
    t * t * (3.0 - 2.0 * t)
}
