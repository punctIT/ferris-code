pub mod frame_pacing;

use eframe::egui::{Context, Id, emath::easing};

pub const PANEL_SECS: f32 = 0.22;
pub const SCENERY_SECS: f32 = 0.9;
pub const ARRIVAL_SECS: f32 = 0.45;
pub const FOLD_SECS: f32 = 0.32;

pub fn openness(ctx: &Context, id: Id, open: bool, reduce_motion: bool) -> f32 {
    let secs = if reduce_motion { 0.0 } else { PANEL_SECS };
    ctx.animate_bool_with_time_and_easing(id, open, secs, easing::cubic_out)
}

pub fn presence(ctx: &Context, id: Id, shown: bool, reduce_motion: bool) -> f32 {
    let secs = if reduce_motion { 0.0 } else { SCENERY_SECS };
    ctx.animate_value_with_time(id, if shown { 1.0 } else { 0.0 }, secs)
}

pub fn arrival(ctx: &Context, id: Id, here: bool, reduce_motion: bool) -> f32 {
    let secs = if reduce_motion { 0.0 } else { ARRIVAL_SECS };
    ctx.animate_bool_with_time_and_easing(id, here, secs, easing::cubic_out)
}

pub fn unfolded(ctx: &Context, id: Id, open: bool, reduce_motion: bool) -> f32 {
    let secs = if reduce_motion { 0.0 } else { FOLD_SECS };
    ctx.animate_bool_with_time_and_easing(id, open, secs, easing::cubic_in_out)
}

pub fn ramp(from: f64, to: f64, at: f64) -> f32 {
    eased(((at - from) / (to - from)).clamp(0.0, 1.0) as f32)
}

pub fn eased(t: f32) -> f32 {
    t * t * (3.0 - 2.0 * t)
}
