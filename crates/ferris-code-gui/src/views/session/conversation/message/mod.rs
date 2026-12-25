pub(super) mod answer_text;
mod task_list;
mod tool_call;

use eframe::egui::{
    Align, Align2, Color32, CornerRadius, Frame, Label, Margin, Pos2, Rect, RichText, Sense,
    Stroke, StrokeKind, Ui, Vec2,
};

use common::{Block, Message, Notice, Picture, Remedy, SessionId};

use crate::state::store::OpenSession;
use crate::state::{Action, SettingsPage, ToolKey};
use crate::ui::icons::{self, Icon};
use crate::ui::text::markdown::inline;
use crate::ui::text::selection;
use crate::ui::theme::{self, color};
use crate::ui::widgets::{self, IconButton};
use crate::views::ViewContext;
use crate::views::session::conversation::cards::agent_card::agent_cards;
use crate::views::session::conversation::message::answer_text::{answer_text, code_block};
use crate::views::session::conversation::message::task_list::task_list;
use crate::views::session::conversation::message::tool_call::tool_call;
use crate::views::session::conversation::thinking::thought;
use crate::views::shared::agents::letters::letter;
use crate::views::shared::content::pictures;

pub fn task_label(ui: &mut Ui) {
    let size = Vec2::new(ui.available_width(), 16.0);
    let (row, _) = ui.allocate_exact_size(size, Sense::hover());
    let text = "The task it was given";
    let (end, font) = (row.right_center(), theme::sans(12.5));
    (ui.painter()).text(end, Align2::RIGHT_CENTER, text, font, color::muted());
    ui.add_space(-10.0);
}

pub fn user_message(ui: &mut Ui, cx: &mut ViewContext<'_>, msg: &Message) {
    let shown = msg.blocks.iter().filter_map(|block| match block {
        Block::Picture(picture) => Some(picture),
        _ => None,
    });
    let shown: Vec<&Picture> = shown.collect();
    if !shown.is_empty() {
        pictures::show(ui, cx, &shown, Align::Max);
    }
    let text = msg.plain_text();
    if text.is_empty() {
        return;
    }
    if !shown.is_empty() {
        ui.add_space(-10.0);
    }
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
    let id = ui.make_persistent_id("words");
    let at = rect.min + Vec2::new(16.0, 10.0);
    selection::words(ui, id, rect, at, galley, color::text());

    let place = Pos2::new(rect.left() - 20.0, rect.bottom() - 16.0);
    let place = Rect::from_center_size(place, Vec2::splat(28.0));
    let tint = if ui.rect_contains_pointer(row) {
        color::muted()
    } else {
        Color32::TRANSPARENT
    };
    let copy = IconButton::new(Icon::Copy, "Copy message").size(28.0, 14.0);
    if ui.put(place, copy.color(tint)).clicked() {
        cx.act(Action::Copy(text));
    }
}

pub fn assistant_message(ui: &mut Ui, cx: &mut ViewContext<'_>, open: &OpenSession, msg: &Message) {
    let session = open.summary.id;
    let newest = open.messages.last().is_some_and(|last| last.id == msg.id);
    let last = newest && !open.is_busy();

    if !newest || last {
        thought(ui, cx, session, msg);
    }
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
            Block::Agent(_) => {
                let rest = &msg.blocks[i..];
                let agents = |block: &&Block| matches!(block, Block::Agent(_));
                let count = rest.iter().take_while(agents).count();
                agent_cards(ui, cx, &rest[..count]);
                i += count;
                continue;
            }
            Block::Text(text) => answer_text(ui, cx, text),
            Block::Thoughts(_) => {}
            Block::Picture(picture) => pictures::show_made(ui, cx, picture),
            Block::Code { lang, code } => {
                ui.push_id(i, |ui| code_block(ui, cx, lang, code));
            }
            Block::Tasks(tasks) => {
                let going = newest && open.is_busy();
                let time = going.then_some(cx.time);
                task_list(ui, tasks, time, cx.state.reduce_motion);
            }
            Block::Letter(written) => letter(ui, cx, written),
            Block::Notice(what) => notice(ui, cx, what, last.then_some(session)),
        }
        i += 1;
    }
}

fn notice(ui: &mut Ui, cx: &mut ViewContext<'_>, notice: &Notice, last_of: Option<SessionId>) {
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
                selection::label(ui, Label::new(text).wrap());
            });
            let Some((remedy, session)) = notice.remedy.zip(last_of) else {
                return;
            };
            ui.horizontal(|ui| {
                ui.add_space(30.0);
                ui.spacing_mut().item_spacing.x = 8.0;
                let settings = remedy == Remedy::CheckProviders;
                if settings && widgets::Button::strong("Open Providers").show(ui).clicked() {
                    cx.act(Action::OpenSettings(Some(SettingsPage::Providers)));
                }
                if let Remedy::SeeUsage(kind) = remedy
                    && let Some(info) = cx.store.provider(kind)
                    && let Some(page) = &info.usage_page
                    && widgets::Button::strong("Manage usage").show(ui).clicked()
                {
                    cx.act(Action::OpenOutside(page.clone()));
                }
                if widgets::Button::quiet("Try again")
                    .enabled(cx.store.online())
                    .show(ui)
                    .clicked()
                {
                    cx.act(Action::Retry(session));
                }
            });
        });
}
