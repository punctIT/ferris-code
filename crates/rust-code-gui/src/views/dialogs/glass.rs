use eframe::egui::{self, Color32, Frame, LayerId, Rect, Shadow, Stroke, StrokeKind, lerp};

use crate::ui::theme::{self, color, lightness};

pub(super) const ROUND: u8 = 22;

const OVER_THE_BEACH: f32 = 0.52;
const OVER_TEXT: f32 = 0.97;

pub(super) fn pane(scenic: bool, t: f32) -> Frame {
    let thickness = if scenic { OVER_THE_BEACH } else { OVER_TEXT };
    Frame::new()
        .fill(color::surface().gamma_multiply(thickness * t))
        .corner_radius(ROUND)
        .shadow(Shadow {
            offset: [0, 18],
            blur: 60,
            spread: 0,
            color: theme::shadow(70).gamma_multiply(t),
        })
}

pub(super) fn scrim(scenic: bool, t: f32) -> Color32 {
    theme::scrim(if scenic { 60.0 } else { 140.0 } * t)
}

pub(super) fn shine(ctx: &egui::Context, layer: LayerId, pane: Rect, t: f32) {
    let edge = lerp(0.13..=0.55, lightness());
    let edge = Color32::WHITE.gamma_multiply(edge * t);
    let painter = ctx.layer_painter(layer);
    painter.rect_stroke(pane, ROUND, Stroke::new(1.0, edge), StrokeKind::Inside);
}

pub(super) fn inset() -> Frame {
    let tint = color::strong();
    Frame::new()
        .fill(tint.gamma_multiply(0.06))
        .stroke(Stroke::new(1.0, tint.gamma_multiply(0.07)))
        .corner_radius(13)
}
