use std::f32::consts::TAU;

use eframe::egui::{Align2, Painter, Pos2, Rect, Sense, Shape, Stroke, Ui, Vec2};

use crate::ui::icons::{self, Icon};
use crate::ui::motion::frame_pacing;
use crate::ui::theme::{self, color};

pub fn spinner(painter: &Painter, center: Pos2, radius: f32, time: f64, reduce_motion: bool) {
    let area = Rect::from_center_size(center, Vec2::splat(radius * 2.0));
    if !painter.clip_rect().intersects(area) {
        return;
    }
    if !reduce_motion {
        frame_pacing::next_frame(painter.ctx(), frame_pacing::LIVELY);
    }
    painter.circle_stroke(center, radius, Stroke::new(2.0, color::input_border()));
    let start = if reduce_motion {
        0.0
    } else {
        (time.fract() as f32) * TAU
    };
    let pts: Vec<Pos2> = (0..=12)
        .map(|i| {
            let a = start - TAU / 4.0 + (TAU / 4.0) * i as f32 / 12.0;
            center + Vec2::angled(a) * radius
        })
        .collect();
    painter.add(Shape::line(pts, Stroke::new(2.0, color::accent_text())));
}

pub fn check_badge(painter: &Painter, center: Pos2, radius: f32) {
    painter.circle_filled(center, radius, color::green_badge());
    let r = Rect::from_center_size(center, Vec2::splat(radius * 2.0));
    let p = |x: f32, y: f32| icons::grid_point(r, x, y);
    painter.add(Shape::line(
        vec![p(7.5, 12.5), p(10.5, 15.5), p(16.5, 9.0)],
        Stroke::new(radius * 0.22, color::green()),
    ));
}

pub fn failed_badge(painter: &Painter, center: Pos2, radius: f32) {
    painter.circle_filled(center, radius, color::diff_del_bg());
    let cross = Rect::from_center_size(center, Vec2::splat(radius * 1.43));
    icons::paint(painter, cross, Icon::Close, color::red());
}

pub fn stopped_badge(painter: &Painter, center: Pos2) {
    let square = Rect::from_center_size(center, Vec2::splat(8.0));
    painter.rect_filled(square, 2, color::muted());
}

pub fn waiting_badge(painter: &Painter, center: Pos2, radius: f32) {
    painter.circle_stroke(center, radius, Stroke::new(1.5, color::muted()));
}

pub fn question_badge(painter: &Painter, center: Pos2, radius: f32) {
    painter.circle_filled(center, radius, color::selected());
    let font = theme::medium(radius * 1.25);
    painter.text(center, Align2::CENTER_CENTER, "?", font, color::yellow());
}

pub fn divider(ui: &mut Ui, inset: f32) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 1.0), Sense::hover());
    ui.painter().hline(
        (rect.left() + inset)..=(rect.right() - inset),
        rect.center().y,
        Stroke::new(1.0, color::divider()),
    );
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use eframe::egui::{Context, RawInput, ViewportId, pos2};

    use super::*;

    fn next_frame_after(center: Pos2, reduce_motion: bool) -> Duration {
        let ctx = Context::default();
        let screen = Rect::from_min_size(Pos2::ZERO, Vec2::splat(400.0));
        let mut wait = Duration::ZERO;
        for _ in 0..4 {
            let input = RawInput {
                screen_rect: Some(screen),
                ..Default::default()
            };
            let mut out = ctx.run_ui(input, |ui| {
                frame_pacing::begin(ui.ctx());
                spinner(ui.painter(), center, 5.0, 0.3, reduce_motion);
            });
            out.textures_delta.clear();
            wait = out.viewport_output[&ViewportId::ROOT].repaint_delay;
        }
        wait
    }

    #[test]
    fn a_spinner_keeps_itself_turning_only_while_it_is_seen() {
        let (seen, outside) = (pos2(50.0, 50.0), pos2(50.0, 900.0));
        assert!(next_frame_after(seen, false) < Duration::from_millis(45));
        assert!(next_frame_after(outside, false) > Duration::from_secs(1));
        assert!(next_frame_after(seen, true) > Duration::from_secs(1));
    }
}
