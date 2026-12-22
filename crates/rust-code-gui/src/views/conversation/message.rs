use eframe::egui::{
    CornerRadius, Frame, Label, Margin, Pos2, Rect, RichText, Sense, Stroke, StrokeKind, Ui, Vec2,
};

use common::{Block, Message, Notice, Remedy};

use crate::state::store::OpenSession;
use crate::state::{Action, SettingsPage, ToolKey};
use crate::ui::icons::{self, Icon};
use crate::ui::text::inline;
use crate::ui::theme::{self, color};
use crate::ui::widgets;
use crate::views::ViewContext;
use crate::views::conversation::answer_text::{answer_text, code_block};
use crate::views::conversation::task_list::task_list;
use crate::views::conversation::tool_call::tool_call;

pub fn user_message(ui: &mut Ui, msg: &Message) {
    let text = msg.plain_text();
    let full = ui.available_width();
    let max_w = (full * 0.8).floor();
    let galley = ui.painter().layout_job(inline::layout(&text, max_w - 32.0));
    let size = galley.size() + Vec2::new(32.0, 20.0);
    let (row, _) = ui.allocate_exact_size(Vec2::new(full, size.y), Sense::hover());
    let rect = Rect::from_min_size(Pos2::new(row.right() - size.x, row.top()), size);
    ui.painter().rect(
        rect,
        CornerRadius {
            nw: 14,
            ne: 14,
            sw: 14,
            se: 4,
        },
        color::surface(),
        Stroke::new(1.0, color::border()),
        StrokeKind::Inside,
    );
    ui.painter()
        .galley(rect.min + Vec2::new(16.0, 10.0), galley, color::text());
}

pub fn assistant_message(
    ui: &mut Ui,
    cx: &mut ViewContext<'_>,
    session: common::SessionId,
    msg: &Message,
    last: bool,
) {
    let mut i = 0;
    while i < msg.blocks.len() {
        match &msg.blocks[i] {
            Block::Tool(_) => {
                let start = i;
                while i < msg.blocks.len() && matches!(msg.blocks[i], Block::Tool(_)) {
                    i += 1;
                }
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 2.0;
                    for (index, block) in msg.blocks.iter().enumerate().take(i).skip(start) {
                        if let Block::Tool(call) = block {
                            let key = ToolKey {
                                session,
                                message: msg.id,
                                block: index,
                            };
                            tool_call(ui, cx, key, call);
                        }
                    }
                });
                continue;
            }
            Block::Text(text) => answer_text(ui, cx, text),
            Block::Code { lang, code } => {
                ui.push_id(i, |ui| code_block(ui, cx, lang, code));
            }
            Block::Tasks(tasks) => {
                let going = last && cx.store.open.as_ref().is_some_and(OpenSession::is_busy);
                let time = going.then_some(cx.time);
                task_list(ui, tasks, time, cx.state.reduce_motion);
            }
            Block::Notice(what) => notice(ui, cx, what, last),
        }
        i += 1;
    }
}

fn notice(ui: &mut Ui, cx: &mut ViewContext<'_>, notice: &Notice, last: bool) {
    Frame::new()
        .fill(color::tasks_bg())
        .stroke(Stroke::new(1.0, color::border()))
        .corner_radius(12)
        .inner_margin(Margin::symmetric(14, 12))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.spacing_mut().item_spacing = Vec2::new(10.0, 12.0);
            ui.horizontal_top(|ui| {
                let (mark, _) = ui.allocate_exact_size(Vec2::splat(20.0), Sense::hover());
                icons::paint(ui.painter(), mark.shrink(1.0), Icon::Info, color::yellow());
                let text = RichText::new(&notice.text)
                    .font(theme::sans(14.0))
                    .color(color::text_row());
                ui.add(Label::new(text).wrap().selectable(true));
            });
            let Some(remedy) = notice.remedy.filter(|_| last) else {
                return;
            };
            ui.horizontal(|ui| {
                ui.add_space(30.0);
                ui.spacing_mut().item_spacing.x = 8.0;
                let settings = remedy == Remedy::CheckProviders;
                if settings && widgets::Button::strong("Open Providers").show(ui).clicked() {
                    cx.act(Action::OpenSettings(Some(SettingsPage::Providers)));
                }
                if widgets::Button::quiet("Try again")
                    .enabled(cx.store.online())
                    .show(ui)
                    .clicked()
                {
                    cx.act(Action::Retry);
                }
            });
        });
}
