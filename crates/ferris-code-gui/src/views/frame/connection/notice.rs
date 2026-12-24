use std::f64::consts::TAU;

use eframe::egui::{
    self, Align2, Area, Color32, FontId, Id, Margin, Painter, Pos2, Sense, Ui, Vec2, vec2,
};

use crate::mascot::{Mascot, MascotState};
use crate::state::View;
use crate::state::store::Link;
use crate::ui::motion;
use crate::ui::motion::frame_pacing;
use crate::ui::surfaces::glass;
use crate::ui::theme::{self, color};
use crate::ui::widgets::{self};
use crate::views::ViewContext;
use crate::views::frame::titlebar;

const CELEBRATE: f64 = 1.8;

const NOTICE_ROOM: f32 = 52.0;

const FERRIS_ROOM: f32 = 95.0;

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
        frame_pacing::next_frame(ctx, frame_pacing::CALM);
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
