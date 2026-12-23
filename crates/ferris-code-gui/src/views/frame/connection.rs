use std::f64::consts::TAU;

use eframe::egui::{
    self, Align2, Area, Color32, CornerRadius, FontId, Frame, Id, Margin, Painter, Pos2, Rect,
    Sense, Shadow, Stroke, StrokeKind, Ui, Vec2, pos2, vec2,
};

use crate::mascot::{Mascot, MascotState};
use crate::state::View;
use crate::state::store::Link;
use crate::ui::icons::{self, Icon};
use crate::ui::motion;
use crate::ui::motion::frame_pacing;
use crate::ui::surfaces::glass;
use crate::ui::theme::{self, color};
use crate::ui::widgets::{self, Shimmer};
use crate::views::ViewContext;
use crate::views::frame::titlebar;

const CARD_HEIGHT: f32 = 103.0;
const TRAIL: f32 = 170.0;
const NODE: f32 = 40.0;
const DOTS: usize = 9;
const FAILED_AFTER: f64 = 1.6;
const LINE_GAP: f32 = 4.0;
const CELEBRATE: f64 = 1.8;
const NOTICE_ROOM: f32 = 52.0;
const FERRIS_ROOM: f32 = 95.0;

pub fn arrived(ui: &Ui, cx: &ViewContext<'_>) -> f32 {
    let ready = cx.store.ready();
    if !ready {
        frame_pacing::next_frame(ui.ctx(), frame_pacing::LIVELY);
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

fn notice_shown(ctx: &egui::Context, cx: &ViewContext<'_>) -> f32 {
    let celebrating = cx.store.recovered && cx.time - cx.store.link_since < CELEBRATE;
    let shown = cx.store.link == Link::Lost || celebrating;
    let id = Id::unique("anim-service-notice");
    motion::arrival(ctx, id, shown, cx.state.reduce_motion)
}

pub fn room_for_notice(ui: &mut Ui, cx: &ViewContext<'_>) {
    let shown = notice_shown(ui.ctx(), cx);
    if shown > 0.0 {
        let room = if with_ferris(cx) {
            FERRIS_ROOM
        } else {
            NOTICE_ROOM
        };
        ui.add_space(room * shown);
    }
}

pub fn notice(ctx: &egui::Context, cx: &ViewContext<'_>) {
    let t = notice_shown(ctx, cx);
    if t <= 0.0 {
        return;
    }
    let lost = cx.store.link == Link::Lost;
    if lost {
        frame_pacing::next_frame(ctx, frame_pacing::LIVELY);
    } else {
        ctx.request_repaint_after(std::time::Duration::from_millis(100));
    }
    let ferris = with_ferris(cx);
    let y = titlebar::HEIGHT + 12.0 - 14.0 * (1.0 - t);
    Area::new(Id::unique("service-notice"))
        .anchor(Align2::CENTER_TOP, vec2(0.0, y))
        .interactable(false)
        .order(egui::Order::Foreground)
        .show(ctx, |ui| {
            ui.multiply_opacity(t);
            glass::menu()
                .corner_radius(18)
                .inner_margin(if ferris {
                    Margin {
                        left: 16,
                        right: 22,
                        top: 25,
                        bottom: 10,
                    }
                } else {
                    Margin::symmetric(14, 8)
                })
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        if ferris {
                            ferris_news(ui, lost);
                        } else {
                            short_news(ui, cx, lost);
                        }
                    });
                });
        });
}

fn with_ferris(cx: &ViewContext<'_>) -> bool {
    cx.state.prefs.show_mascot && matches!(cx.state.view, View::Session(_))
}

fn ferris_news(ui: &mut Ui, lost: bool) {
    let (state, title, text) = if lost {
        (MascotState::Offline, "Service unavailable", "Retrying…")
    } else {
        (MascotState::Done, "Connected again", "Everything is back.")
    };
    ui.spacing_mut().item_spacing.x = 18.0;
    ui.add(Mascot::new(state).size(84.0));
    ui.vertical(|ui| {
        ui.spacing_mut().item_spacing.y = 2.0;
        words(ui, title, theme::medium(14.5), color::text());
        words(ui, text, theme::sans(13.0), color::muted());
    });
}

fn short_news(ui: &mut Ui, cx: &ViewContext<'_>, lost: bool) {
    ui.spacing_mut().item_spacing.x = 9.0;
    let (mark, _) = ui.allocate_exact_size(Vec2::splat(14.0), Sense::hover());
    let font = theme::sans(13.5);
    if lost {
        beacon(ui.painter(), mark.center(), cx);
        words(ui, "Service unavailable", font.clone(), color::text());
        words(ui, "Retrying…", font, color::muted());
    } else {
        widgets::check_badge(ui.painter(), mark.center(), 7.0);
        words(ui, "Connected again", font, color::text());
    }
}

fn words(ui: &mut Ui, text: &str, font: FontId, tint: Color32) {
    let galley = ui.painter().layout_no_wrap(text.to_owned(), font, tint);
    let (rect, _) = ui.allocate_exact_size(galley.size(), Sense::hover());
    ui.painter().galley(rect.min, galley, tint);
}

fn beacon(p: &Painter, at: Pos2, cx: &ViewContext<'_>) {
    let beat = if cx.state.reduce_motion {
        0.5
    } else {
        ((cx.time * TAU / 1.4).sin() * 0.5 + 0.5) as f32
    };
    let halo = color::yellow().gamma_multiply(0.28 * (1.0 - beat));
    p.circle_filled(at, 4.0 + 4.0 * beat, halo);
    p.circle_filled(at, 3.8, color::yellow());
}
