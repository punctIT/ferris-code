use eframe::egui::{
    self, CornerRadius, Frame, Label, Margin, Pos2, Rect, ScrollArea, Sense, Stroke, StrokeKind,
    Ui, Vec2, WidgetText,
};

use common::{Block, Message};

use crate::state::{Action, ToolKey};
use crate::ui::icons::Icon;
use crate::ui::text::{inline, syntax};
use crate::ui::theme::{self, color};
use crate::ui::widgets::{self, IconButton};
use crate::views::ViewContext;
use crate::views::conversation::task_list::task_list;
use crate::views::conversation::tool_call::tool_call;

pub fn user_message(ui: &mut Ui, msg: &Message) {
    let text = msg.plain_text();
    let full = ui.available_width();
    let max_w = (full * 0.8).floor();
    let galley =
        ui.painter()
            .layout_job(inline::layout(&text, inline::Style::bubble(), max_w - 32.0));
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
            Block::Text(text) => paragraph(ui, text),
            Block::Code { lang, code } => code_block(ui, cx, lang, code),
            Block::Tasks(tasks) => task_list(ui, tasks, cx.time, cx.state.reduce_motion),
        }
        i += 1;
    }
}

pub fn paragraph(ui: &mut Ui, text: &str) {
    if text.is_empty() {
        return;
    }
    let job = inline::layout(text, inline::Style::body(), ui.available_width());
    ui.add(Label::new(WidgetText::from(job)).selectable(true));
}

fn code_block(ui: &mut Ui, cx: &mut ViewContext<'_>, lang: &str, code: &str) {
    Frame::new()
        .fill(color::code_bg())
        .stroke(Stroke::new(1.0, color::border()))
        .corner_radius(12)
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.spacing_mut().item_spacing.y = 0.0;
            Frame::new()
                .inner_margin(Margin {
                    left: 14,
                    right: 6,
                    top: 4,
                    bottom: 4,
                })
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        let label = if lang.is_empty() { "text" } else { lang };
                        ui.label(
                            egui::RichText::new(label)
                                .font(theme::mono(12.0))
                                .color(color::muted()),
                        );
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui
                                .add(IconButton::new(Icon::Copy, "Copy code").size(30.0, 15.0))
                                .clicked()
                            {
                                cx.act(Action::Copy(code.to_owned()));
                            }
                        });
                    });
                });
            widgets::divider(ui, 0.0);
            Frame::new()
                .inner_margin(Margin::symmetric(14, 12))
                .show(ui, |ui| {
                    ScrollArea::horizontal()
                        .id_salt(("code", code.len(), lang))
                        .auto_shrink([false, true])
                        .show(ui, |ui| {
                            let job = syntax::highlight(code, lang, 13.0, 1.65);
                            ui.add(Label::new(WidgetText::from(job)).selectable(true).extend());
                        });
                });
        });
}
