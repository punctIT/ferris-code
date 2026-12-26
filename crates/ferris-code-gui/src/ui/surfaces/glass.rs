use eframe::egui::{self, Color32, Frame, LayerId, Margin, Rect, Shadow, Stroke, StrokeKind, lerp};

use crate::ui::theme::{self, color, lightness};

pub const DIALOG_ROUND: u8 = 22;

const OVER_THE_BEACH: f32 = 0.52;
const OVER_A_PAGE: f32 = 0.84;
const BOX_AT_NIGHT: f32 = 0.5;
const BOX_BY_DAY: f32 = 0.74;
const OVER_A_PANE: f32 = 0.95;
const LARGE: f32 = 0.88;
const MENU: f32 = 0.93;
const CALM: f32 = 0.74;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Behind {
    Beach,
    Page,
    Pane,
}

pub fn dialog(behind: Behind, t: f32) -> Frame {
    let thickness = match behind {
        Behind::Beach => OVER_THE_BEACH,
        Behind::Page => OVER_A_PAGE,
        Behind::Pane => OVER_A_PANE,
    };
    Frame::new()
        .fill(tinted(thickness * t))
        .corner_radius(DIALOG_ROUND)
        .shadow(Shadow {
            offset: [0, 18],
            blur: 60,
            spread: 0,
            color: theme::shadow(70).gamma_multiply(t),
        })
}

pub fn text_box(behind: Behind) -> Frame {
    let (thickness, dark) = match behind {
        Behind::Beach => (lerp(BOX_AT_NIGHT..=BOX_BY_DAY, lightness()), 36),
        Behind::Page | Behind::Pane => (1.0, 90),
    };
    Frame::new()
        .fill(tinted(thickness))
        .stroke(Stroke::new(1.0, color::input_border()))
        .corner_radius(14)
        .shadow(Shadow {
            offset: [0, 8],
            blur: 24,
            spread: 0,
            color: theme::shadow(dark),
        })
}

pub fn large(round: u8) -> Frame {
    menu()
        .fill(tinted(LARGE))
        .inner_margin(Margin::ZERO)
        .corner_radius(round)
}

pub fn menu() -> Frame {
    Frame::new()
        .fill(tinted(MENU))
        .stroke(Stroke::new(1.0, color::input_border()))
        .corner_radius(12)
        .inner_margin(Margin::same(6))
        .shadow(Shadow {
            offset: [0, 16],
            blur: 44,
            spread: 0,
            color: theme::shadow(150),
        })
}

pub fn inset() -> Frame {
    let tint = color::strong();
    Frame::new()
        .fill(tint.gamma_multiply(0.06))
        .stroke(Stroke::new(1.0, tint.gamma_multiply(0.07)))
        .corner_radius(13)
}

pub fn scrim(scenic: bool, t: f32) -> Color32 {
    theme::scrim(if scenic { 60.0 } else { 100.0 } * t)
}

pub fn shine(ctx: &egui::Context, layer: LayerId, pane: Rect, t: f32) {
    let edge = lerp(0.13..=0.55, lightness());
    let edge = Color32::WHITE.gamma_multiply(edge * t);
    let painter = ctx.layer_painter(layer);
    let line = Stroke::new(1.0, edge);
    painter.rect_stroke(pane, DIALOG_ROUND, line, StrokeKind::Inside);
}

pub fn behind(open: f32) -> f32 {
    1.0 - CALM * open
}

fn tinted(thickness: f32) -> Color32 {
    color::surface().gamma_multiply(thickness)
}
