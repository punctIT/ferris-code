mod agent_card;
mod answer_text;
mod busy_words;
mod changed_files;
mod message;
mod page_card;
mod plan_card;
mod reference;
mod task_list;
mod tool_call;

use std::time::Duration;

use eframe::egui::scroll_area::ScrollAreaOutput;
use eframe::egui::{
    CentralPanel, Frame, Id, Margin, Panel, Rect, RichText, ScrollArea, Ui, pos2, vec2,
};

use common::{
    Activity, Block, ChangedBy, Message, MessageId, Role, SessionId, SessionKind, ToolKind,
};

use crate::mascot::{Mascot, MascotState};
use crate::state::Action;
use crate::state::store::OpenSession;
use crate::ui::icons::Icon;
use crate::ui::theme::{self, color};
use crate::ui::widgets::{self, IconButton, Shimmer};
use crate::views::conversation::busy_words::{THINKING, busy_words};
use crate::views::conversation::changed_files::changed_files;
use crate::views::{ViewContext, composer, requests};

pub(super) use answer_text::answer_text;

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
                composer::waiting(ui, cx, &open.waiting);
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

pub(super) fn loading(ui: &mut Ui, cx: &ViewContext<'_>) {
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

pub(super) fn thread(ui: &mut Ui, cx: &mut ViewContext<'_>, open: &OpenSession) {
    let id = open.summary.id;
    let of_an_agent = open.summary.parent.is_some();
    let side = if of_an_agent { 14 } else { 24 };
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
                        let count = open.messages.len();
                        let mut asked = None;
                        for (i, msg) in open.messages.iter().enumerate() {
                            if i == 0 && of_an_agent {
                                message::task_label(ui);
                            }
                            ui.push_id(("message", msg.id.0), |ui| match msg.role {
                                Role::User => message::user_message(ui, msg),
                                Role::Assistant => {
                                    message::assistant_message(ui, cx, open, msg);
                                }
                            });
                            if msg.role == Role::User {
                                asked = Some(msg.id);
                            }
                            let working = open.is_busy() && i + 1 == count;
                            let done = !working && ends_an_answer(&open.messages[i..]);
                            let changed = asked.filter(|_| done);
                            if let Some(changed) = changed.and_then(|asked| changed_by(open, asked))
                            {
                                changed_files(ui, cx, changed, open.is_busy());
                            }
                        }
                        if open.is_busy() {
                            status_line(ui, cx, open);
                        } else if open.summary.kind == SessionKind::Chat
                            && open.messages.last().is_some_and(answered)
                        {
                            answer_actions(ui, cx, open);
                        }
                    });
                });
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

fn ends_an_answer(messages: &[Message]) -> bool {
    let answers = |msg: &Message| {
        let summary =
            |block: &Block| matches!(block, Block::Tool(call) if call.kind == ToolKind::Summary);
        msg.role == Role::Assistant && (msg.blocks.is_empty() || !msg.blocks.iter().all(summary))
    };
    let mut same_question = messages
        .iter()
        .skip(1)
        .take_while(|msg| msg.role == Role::Assistant);
    messages.first().is_some_and(answers) && !same_question.any(answers)
}

fn changed_by(open: &OpenSession, question: MessageId) -> Option<ChangedBy> {
    let mut changed = open.details.changed_by.iter();
    changed.find(|by| by.message == question).copied()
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
        let alone = open.summary.parent.is_none();
        if cx.state.prefs.show_mascot && alone {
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
        ui.label(
            RichText::new(doing(cx, open))
                .font(theme::medium(14.0))
                .color(color::accent_text()),
        );
        let secs = open.busy_since.map_or(0, |s| (cx.time - s).max(0.0) as u64);
        let how_to_stop = if alone { " · esc to interrupt" } else { "" };
        ui.label(
            RichText::new(format!("{}{how_to_stop}", elapsed(secs)))
                .font(theme::mono(12.5))
                .color(color::muted()),
        );
    });
    ui.ctx().request_repaint_after(Duration::from_millis(500));
}

fn doing(cx: &ViewContext<'_>, open: &OpenSession) -> String {
    match open.summary.activity {
        Activity::Offline => return "No connection to the model. Trying again…".into(),
        Activity::NeedsInput => return "Waiting for your answer".into(),
        Activity::Queued => return "Waiting for its turn".into(),
        Activity::Working => {
            if let Some(agents) = agents_at_work(open) {
                return agents;
            }
        }
        _ => {}
    }
    match open.seconds_to_wait(cx.time) {
        Some(0) => "Continuing…".into(),
        Some(secs) => format!("Limit reached, continuing in {}", elapsed(secs.into())),
        None if cx.state.reduce_motion => THINKING.into(),
        None => {
            let secs = open.busy_since.map_or(0.0, |since| cx.time - since);
            let answer = open.messages.last().map_or(0, |message| message.id.0);
            busy_words(secs, answer).into()
        }
    }
}

fn agents_at_work(open: &OpenSession) -> Option<String> {
    let blocks = &open.messages.last()?.blocks;
    let agents = blocks.iter().filter(|block| match block {
        Block::Agent(agent) => !agent.state.is_over(),
        _ => false,
    });
    match agents.count() {
        0 => None,
        1 => Some("An agent is at work".into()),
        agents => Some(format!("{agents} agents are at work")),
    }
}

fn answered(message: &Message) -> bool {
    let words = matches!(
        message.blocks.last(),
        Some(Block::Text(_) | Block::Code { .. })
    );
    message.role == Role::Assistant && words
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
    use common::{ToolCall, ToolStatus};

    use super::*;

    fn message(id: u64, role: Role, block: Block) -> Message {
        Message {
            id: MessageId(id),
            role,
            blocks: vec![block],
        }
    }

    #[test]
    fn a_summary_is_not_the_end_of_an_answer() {
        let text = |id, role| message(id, role, Block::Text("Hi".into()));
        let summary = Block::Tool(ToolCall {
            kind: ToolKind::Summary,
            target: "what was said before".into(),
            status: ToolStatus::Passed,
            note: None,
            output: common::ToolOutput::None,
        });
        let talk = [
            text(1, Role::User),
            text(2, Role::Assistant),
            message(3, Role::Assistant, summary),
            text(4, Role::User),
            text(5, Role::Assistant),
            text(6, Role::Assistant),
        ];
        let ends: Vec<bool> = (0..talk.len())
            .map(|i| ends_an_answer(&talk[i..]))
            .collect();
        assert_eq!(ends, [false, true, false, false, false, true]);
    }

    #[test]
    fn formats_elapsed_time() {
        assert_eq!(elapsed(12), "12s");
        assert_eq!(elapsed(65), "1m 05s");
    }
}
