mod message;
mod task_list;
mod tool_call;

use std::time::Duration;

use eframe::egui::{
    CentralPanel, Frame, Id, Margin, Panel, Rect, RichText, ScrollArea, Ui, pos2, vec2,
};

use common::{Role, SessionId, SessionKind};

use crate::mascot::{Mascot, MascotState};
use crate::state::Action;
use crate::state::store::OpenSession;
use crate::ui::icons::Icon;
use crate::ui::theme::{self, color};
use crate::ui::widgets::{self, IconButton, Shimmer};
use crate::views::{ViewContext, composer};

pub const COLUMN: f32 = 760.0;

const VERBS: &[&str] = &[
    "Scuttling…",
    "Borrow-checking…",
    "Pinching bugs…",
    "Clawing through crates…",
    "Sidestepping lifetimes…",
    "Molting…",
];

pub fn show(ui: &mut Ui, cx: &mut ViewContext<'_>, id: SessionId) {
    let store = cx.store;
    let Some(open) = store.open.as_ref().filter(|o| o.summary.id == id) else {
        loading(ui, cx);
        return;
    };

    Panel::bottom("session-composer")
        .show_separator_line(false)
        .frame(Frame::new().inner_margin(Margin {
            left: 24,
            right: 24,
            top: 4,
            bottom: 16,
        }))
        .show(ui, |ui| {
            widgets::centered(ui, COLUMN, |ui| {
                composer::show(
                    ui,
                    cx,
                    composer::Options {
                        kind: open.summary.kind,
                        rows: 2,
                        menu_down: false,
                        busy: open.is_busy(),
                        workspace: open.summary.workspace.as_ref(),
                        fixed_workspace: true,
                    },
                );
            });
        });

    CentralPanel::no_frame().show(ui, |ui| messages(ui, cx, open));
}

fn loading(ui: &mut Ui, cx: &ViewContext<'_>) {
    let still = cx.state.reduce_motion;
    let opened = Id::unique("anim-conversation-loading");
    let shown = ui.ctx().animate_bool_with_time(opened, true, 0.4);
    let shimmer = Shimmer::new(cx.time, still, shown);
    let area = ui.available_rect_before_wrap();
    let width = (area.width() - 48.0).min(COLUMN);
    let left = area.center().x - width / 2.0;
    let p = ui.painter();
    let bar = |x: f32, y: f32, w: f32, h: f32| {
        let at = pos2(left + width * x, area.top() + y);
        shimmer.bar(p, Rect::from_min_size(at, vec2(width * w, h)));
    };
    bar(0.42, 28.0, 0.58, 44.0);
    for (i, w) in [0.94, 0.88, 0.97, 0.52].into_iter().enumerate() {
        bar(0.0, 104.0 + 27.0 * i as f32, w, 12.0);
    }
    bar(0.0, 232.0, 1.0, 128.0);
    for (i, w) in [0.9, 0.63].into_iter().enumerate() {
        bar(0.0, 388.0 + 27.0 * i as f32, w, 12.0);
    }
    crate::ui::frame_pacing::next_frame(ui.ctx(), crate::ui::frame_pacing::LIVELY);
}

fn messages(ui: &mut Ui, cx: &mut ViewContext<'_>, open: &OpenSession) {
    let id = open.summary.id;
    ScrollArea::vertical()
        .id_salt(("conversation", id.0))
        .auto_shrink([false, false])
        .stick_to_bottom(true)
        .show(ui, |ui| {
            Frame::new()
                .inner_margin(Margin {
                    left: 24,
                    right: 24,
                    top: 16,
                    bottom: 12,
                })
                .show(ui, |ui| {
                    widgets::centered(ui, COLUMN, |ui| {
                        ui.spacing_mut().item_spacing.y = 18.0;
                        for msg in &open.messages {
                            match msg.role {
                                Role::User => message::user_message(ui, msg),
                                Role::Assistant => message::assistant_message(ui, cx, id, msg),
                            }
                        }
                        if open.is_busy() {
                            status_line(ui, cx, open);
                        } else if open.summary.kind == SessionKind::Chat
                            && open
                                .messages
                                .last()
                                .is_some_and(|m| m.role == Role::Assistant)
                        {
                            answer_actions(ui, cx, open);
                        }
                    });
                });
        });
}

fn elapsed(secs: u64) -> String {
    if secs < 60 {
        format!("{secs}s")
    } else {
        format!("{}m {:02}s", secs / 60, secs % 60)
    }
}

fn status_line(ui: &mut Ui, cx: &mut ViewContext<'_>, open: &OpenSession) {
    ui.horizontal(|ui| {
        ui.set_min_height(40.0);
        ui.spacing_mut().item_spacing.x = 12.0;
        if cx.state.prefs.show_mascot {
            ui.add(Mascot::new(MascotState::from(open.summary.activity)).size(60.0));
        } else {
            let (rect, _) = ui
                .allocate_exact_size(eframe::egui::vec2(20.0, 30.0), eframe::egui::Sense::hover());
            widgets::spinner(
                ui.painter(),
                rect.center(),
                7.0,
                cx.time,
                cx.state.reduce_motion,
            );
        }
        let verb = if cx.state.reduce_motion {
            VERBS[0]
        } else {
            VERBS[(cx.time / 2.2) as usize % VERBS.len()]
        };
        ui.label(
            RichText::new(verb)
                .font(theme::medium(14.0))
                .color(color::accent_text()),
        );
        let secs = open.busy_since.map_or(0, |s| (cx.time - s).max(0.0) as u64);
        ui.label(
            RichText::new(format!("{} · esc to interrupt", elapsed(secs)))
                .font(theme::mono(12.5))
                .color(color::muted()),
        );
    });
    ui.ctx().request_repaint_after(Duration::from_millis(500));
}

fn answer_actions(ui: &mut Ui, cx: &mut ViewContext<'_>, open: &OpenSession) {
    ui.add_space(-12.0);
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 2.0;
        let copy = IconButton::new(Icon::Copy, "Copy answer")
            .size(32.0, 15.0)
            .color(color::muted());
        if ui.add(copy).clicked()
            && let Some(last) = open.messages.last()
        {
            cx.act(Action::Copy(last.plain_text()));
        }
        let retry = IconButton::new(Icon::Retry, "Retry")
            .size(32.0, 15.0)
            .color(color::muted());
        if ui.add(retry).clicked() {
            cx.act(Action::Retry);
        }
    });
}

#[cfg(test)]
mod tests {
    #[test]
    fn formats_elapsed_time() {
        assert_eq!(super::elapsed(12), "12s");
        assert_eq!(super::elapsed(65), "1m 05s");
    }
}
