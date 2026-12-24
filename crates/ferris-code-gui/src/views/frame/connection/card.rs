use eframe::egui::{
    Color32, CornerRadius, Frame, Margin, Painter, Rect, Sense, Shadow, Stroke, StrokeKind, Ui,
    Vec2, pos2, vec2,
};

use crate::state::store::Link;
use crate::ui::icons::{self, Icon};
use crate::ui::motion;
use crate::ui::theme::{self, color};
use crate::ui::widgets::{self};
use crate::views::ViewContext;
use crate::views::frame::connection::failed;

const CARD_HEIGHT: f32 = 103.0;

const TRAIL: f32 = 170.0;

const NODE: f32 = 40.0;

const DOTS: usize = 9;

const LINE_GAP: f32 = 4.0;

pub fn card(ui: &mut Ui, cx: &ViewContext<'_>) -> Rect {
    let waited = cx.time - cx.store.link_since;
    ui.scope(|ui| {
        ui.multiply_opacity(motion::ramp(0.2, 0.55, waited));
        Frame::new()
            .fill(color::surface())
            .stroke(Stroke::new(1.0, color::input_border()))
            .corner_radius(14)
            .inner_margin(Margin::symmetric(24, 14))
            .shadow(Shadow {
                offset: [0, 8],
                blur: 24,
                spread: 0,
                color: theme::shadow(90),
            })
            .show(ui, |ui| {
                let size = vec2(ui.available_width(), CARD_HEIGHT);
                let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
                let drawing = rect.with_max_x(rect.left() + TRAIL);
                let failed = failed(cx);
                trail(ui.painter(), cx, drawing, failed);
                let words = rect.with_min_x(drawing.right() + 30.0);
                message(ui.painter(), cx.store.link, words, failed);
            });
    })
    .response
    .rect
}

fn message(p: &Painter, link: Link, area: Rect, failed: f32) {
    let reason = if link == Link::Incompatible {
        "ferris-code is out of date. Please update it."
    } else {
        "Service unavailable, retrying…"
    };
    let connecting = ("Connecting…", "Getting your sessions and models.");
    for ((title, text), shown) in [
        (connecting, 1.0 - failed),
        (("Something went wrong", reason), failed),
    ] {
        let line = |text, font, tint| widgets::truncated(p, text, font, tint, area.width());
        let title = line(title, theme::medium(17.0), color::text());
        let text = line(text, theme::sans(14.0), color::secondary());
        let height = title.size().y + LINE_GAP + text.size().y;
        let top = pos2(area.left(), area.center().y - height / 2.0);
        let below = top + vec2(0.0, height - text.size().y);
        let mut p = p.clone();
        p.multiply_opacity(shown);
        p.galley(top, title, color::text());
        p.galley(below, text, color::secondary());
    }
}

fn trail(p: &Painter, cx: &ViewContext<'_>, area: Rect, failed: f32) {
    let y = area.center().y;
    let node = |x: f32| Rect::from_center_size(pos2(x, y), Vec2::splat(NODE));
    let app = node(area.left() + NODE / 2.0);
    let service = node(area.right() - NODE / 2.0);
    let time = if cx.state.reduce_motion {
        0.35
    } else {
        cx.time
    };

    let (from, to) = (app.right() + 9.0, service.left() - 9.0);
    let head = (time * 0.62).fract() as f32 * 1.35 - 0.1;
    for i in 0..DOTS {
        let at = i as f32 / (DOTS - 1) as f32;
        let behind = head - at;
        let lit = if behind < 0.0 {
            (1.0 + behind / 0.07).max(0.0)
        } else {
            (1.0 - behind / 0.42).max(0.0)
        };
        let tint = color::input_border().lerp_to_gamma(color::accent(), lit * lit);
        let center = pos2(from + (to - from) * at, y);
        p.circle_filled(center, 1.7 + 1.1 * lit * lit, tint);
    }

    let trouble = color::muted().lerp_to_gamma(color::yellow(), failed);
    ping(p, service, time, trouble);
    plate(p, app, Icon::Code, color::accent_text());
    plate(p, service, Icon::Terminal, trouble);
}

fn ping(p: &Painter, node: Rect, time: f64, tint: Color32) {
    for shift in [0.0, 0.5] {
        let grown = (time * 0.62 + shift).fract() as f32;
        let ring = node.expand(1.0 + 11.0 * grown);
        let fade = (1.0 - grown) * (grown / 0.15).min(1.0);
        let line = Stroke::new(1.2, tint.gamma_multiply(0.5 * fade));
        let round = CornerRadius::same((12.0 + 10.0 * grown) as u8);
        p.rect_stroke(ring, round, line, StrokeKind::Middle);
    }
}

fn plate(p: &Painter, node: Rect, icon: Icon, tint: Color32) {
    let border = Stroke::new(1.0, color::input_border());
    p.rect(node, 12, color::bg(), border, StrokeKind::Inside);
    let area = Rect::from_center_size(node.center(), Vec2::splat(18.0));
    icons::paint(p, area, icon, tint);
}
