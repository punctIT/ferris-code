use std::sync::OnceLock;
use std::time::{Duration, Instant};

use eframe::egui::{Context, Id};

pub const LIVELY: f32 = 60.0;
pub const CALM: f32 = 30.0;
pub const QUIET: f32 = 15.0;
pub const RARE: f32 = 2.0;

fn refresh_hz() -> f32 {
    static HZ: OnceLock<f32> = OnceLock::new();
    *HZ.get_or_init(|| {
        crate::platform::screen::refresh_rate()
            .unwrap_or(60.0)
            .clamp(24.0, 500.0)
    })
}

fn vblanks(hz: f32, fps: f32) -> f32 {
    (hz / fps).round().max(1.0)
}

pub fn interval(fps: f32) -> Duration {
    let hz = refresh_hz();
    Duration::from_secs_f32(vblanks(hz, fps) / hz)
}

fn key(ctx: &Context) -> Id {
    Id::unique("ferris-code-pace").with(ctx.viewport_id())
}

pub fn begin(ctx: &Context) {
    let (key, now) = (key(ctx), Instant::now());
    ctx.data_mut(|d| d.insert_temp(key, now));
}

fn ceiling(ctx: &Context) -> Id {
    Id::unique("ferris-code-pace-ceiling").with(ctx.viewport_id())
}

pub fn at_most(ctx: &Context, fps: f32) {
    let id = ceiling(ctx);
    ctx.data_mut(|d| d.insert_temp(id, fps));
}

pub fn next_frame(ctx: &Context, fps: f32) {
    let (key, ceiling) = (key(ctx), ceiling(ctx));
    let ceiling = ctx.data(|d| d.get_temp(ceiling)).unwrap_or(f32::INFINITY);
    let fps = fps.min(ceiling);
    let spent = ctx
        .data(|d| d.get_temp::<Instant>(key))
        .map_or(Duration::ZERO, |start| start.elapsed());
    ctx.request_repaint_after(interval(fps).saturating_sub(spent));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pacing_inside_a_pass_does_not_lock_up() {
        let ctx = Context::default();
        let mut out = ctx.run_ui(Default::default(), |ui| {
            begin(ui.ctx());
            next_frame(ui.ctx(), LIVELY);
        });
        out.textures_delta.clear();
    }

    #[test]
    fn frames_land_on_whole_refreshes() {
        assert_eq!(vblanks(60.0, LIVELY), 1.0);
        assert_eq!(vblanks(120.0, LIVELY), 2.0);
        assert_eq!(vblanks(144.0, LIVELY), 2.0);
        assert_eq!(vblanks(165.0, LIVELY), 3.0);
        assert_eq!(vblanks(144.0, CALM), 5.0);
        assert_eq!(vblanks(144.0, QUIET), 10.0);
        assert_eq!(vblanks(30.0, LIVELY), 1.0);
    }
}
