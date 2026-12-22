use std::f32::consts::TAU;

use eframe::egui::{Painter, Pos2, Rect, Sense, Shape, Stroke, Ui, Vec2};

use crate::ui::icons::{self};
use crate::ui::theme::color;

pub fn spinner(painter: &Painter, center: Pos2, radius: f32, time: f64, reduce_motion: bool) {
    painter.circle_stroke(center, radius, Stroke::new(2.0, color::input_border()));
    let start = if reduce_motion {
        0.0
    } else {
        (time as f32 * TAU) % TAU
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

pub fn divider(ui: &mut Ui, inset: f32) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 1.0), Sense::hover());
    ui.painter().hline(
        (rect.left() + inset)..=(rect.right() - inset),
        rect.center().y,
        Stroke::new(1.0, color::divider()),
    );
}
