mod cards;
mod message;
mod thinking;
mod thread;

use eframe::egui::scroll_area::ScrollAreaOutput;
use eframe::egui::{CentralPanel, Frame, Id, Margin, Panel, Rect, ScrollArea, Ui, pos2, vec2};

use common::{Message, Role, SessionId, SessionKind};

use crate::state::Action;
use crate::state::store::OpenSession;
use crate::ui::icons::Icon;
use crate::ui::motion::frame_pacing;
use crate::ui::text::selection;
use crate::ui::theme::color;
use crate::ui::widgets::{self, IconButton, Shimmer};
use crate::views::ViewContext;
use crate::views::session::conversation::cards::changed_files::changed_files;
use crate::views::session::conversation::thinking::status_line;
use crate::views::session::conversation::thread::answers::{
    changed_by, ends_an_answer, has_words, whole_answer,
};
use crate::views::session::conversation::thread::offscreen::mark_of;
use crate::views::session::{composer, requests};

pub(in crate::views) use message::answer_text::{answer_text, piece};
pub(in crate::views) use thread::offscreen::Offscreen;

pub const COLUMN: f32 = 760.0;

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
                composer::waiting(ui, cx, id, &open.waiting);
                if let Some(ask) = open.asks.first() {
                    requests::show(ui, cx, id, ask);
                    return;
                }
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

    CentralPanel::no_frame().show(ui, |ui| thread(ui, cx, open));
}

pub(in crate::views) fn loading(ui: &mut Ui, cx: &ViewContext<'_>) {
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
    frame_pacing::next_frame(ui.ctx(), frame_pacing::CALM);
}

pub(in crate::views) fn thread(ui: &mut Ui, cx: &mut ViewContext<'_>, open: &OpenSession) {
    let id = open.summary.id;
    let of_an_agent = open.summary.is_helper();
    let side = if open.summary.parent.is_some() {
        14
    } else {
        24
    };
    let place = Id::unique(("end of the conversation", id.0));
    let mut area = ScrollArea::vertical();
    if let Some(end) = ui.data_mut(|d| d.remove_temp::<f32>(place)) {
        area = area.vertical_scroll_offset(end);
    }
    let shown = area
        .id_salt(("conversation", id.0))
        .auto_shrink([false, false])
        .stick_to_bottom(true)
        .show(ui, |ui| {
            selection::zone(ui, place, |ui| {
                Frame::new()
                    .inner_margin(Margin {
                        left: side,
                        right: side,
                        top: 16,
                        bottom: 12,
                    })
                    .show(ui, |ui| {
                        widgets::centered(ui, COLUMN, |ui| {
                            ui.spacing_mut().item_spacing.y = 18.0;
                            if of_an_agent && !open.messages.is_empty() {
                                message::task_label(ui);
                            }
                            let offscreen = Offscreen::new(ui);
                            let count = open.messages.len();
                            let mut asked = None;
                            for (i, msg) in open.messages.iter().enumerate() {
                                if msg.role == Role::User {
                                    asked = Some(msg.id);
                                }
                                let newest = i + 1 == count;
                                let working = open.is_busy() && newest;
                                let done = !working && ends_an_answer(&open.messages[i..]);
                                let changed = asked.filter(|_| done);
                                let changed = changed.and_then(|asked| changed_by(open, asked));
                                let others =
                                    usize::from(newest) + 2 * usize::from(changed.is_some());
                                let mark = (!working).then(|| mark_of(msg, others));
                                let shown = offscreen.show(ui, ("message", msg.id.0), mark, |ui| {
                                    match msg.role {
                                        Role::User => message::user_message(ui, cx, msg),
                                        Role::Assistant => {
                                            message::assistant_message(ui, cx, open, msg)
                                        }
                                    }
                                    if let Some(changed) = changed {
                                        changed_files(ui, cx, changed, open.is_busy());
                                    }
                                });
                                match msg.role {
                                    Role::User => {
                                        selection::offer(ui, shown, "Copy message", || {
                                            msg.plain_text()
                                        })
                                    }
                                    Role::Assistant => {
                                        selection::offer(ui, shown, "Copy answer", || {
                                            whole_answer(&open.messages, i)
                                        });
                                    }
                                }
                            }
                            if open.is_busy() {
                                status_line(ui, cx, open);
                            } else if open.messages.last().is_some_and(has_words) {
                                answer_actions(ui, cx, open);
                            }
                        });
                    });
            })
        });
    keep_the_end_in_view(ui, open, place, &shown);
}

fn keep_the_end_in_view<R>(ui: &Ui, open: &OpenSession, place: Id, shown: &ScrollAreaOutput<R>) {
    let height = shown.content_size.y;
    let room = shown.inner_rect.height();
    let known = Id::unique(("height of the conversation", open.summary.id.0));
    let before = ui.data_mut(|d| std::mem::replace(d.get_temp_mut_or(known, height), height));
    let was_at_the_end = shown.state.unclamped_offset().y + room >= height - 1.0;
    if asked_something_new(ui, open) || (height != before && was_at_the_end) {
        ui.data_mut(|d| d.insert_temp(place, (height - room).max(0.0)));
        ui.ctx().request_discard("the conversation changed");
    }
}

fn asked_something_new(ui: &Ui, open: &OpenSession) -> bool {
    let users = |m: &&Message| m.role == Role::User;
    let newest = open.messages.iter().rev().find(users).map(|m| m.id.0);
    let place = Id::unique(("newest question", open.summary.id.0));
    let before = ui.data_mut(|d| std::mem::replace(d.get_temp_mut_or(place, newest), newest));
    before != newest
}

fn answer_actions(ui: &mut Ui, cx: &mut ViewContext<'_>, open: &OpenSession) {
    ui.add_space(-12.0);
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 2.0;
        let copy = IconButton::new(Icon::Copy, "Copy answer")
            .size(32.0, 15.0)
            .color(color::muted());
        if ui.add(copy).clicked() {
            let last = open.messages.len().saturating_sub(1);
            cx.act(Action::Copy(whole_answer(&open.messages, last)));
        }
        if open.summary.kind != SessionKind::Chat {
            return;
        }
        let retry = IconButton::new(Icon::Retry, "Retry")
            .size(32.0, 15.0)
            .color(color::muted());
        if ui.add(retry).clicked() {
            cx.act(Action::Retry(open.summary.id));
        }
    });
}
