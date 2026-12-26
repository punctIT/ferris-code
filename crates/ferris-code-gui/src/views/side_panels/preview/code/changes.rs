use eframe::egui::{Align2, Id, ScrollArea, Ui, pos2};

use common::{Block, Diff, FileView, MessageId, Role, ToolCall, ToolOutput, ToolStatus, Wanted};

use crate::state::store::OpenSession;
use crate::state::{Action, EarlierWish};
use crate::ui::icons::Icon;
use crate::ui::text::selection;
use crate::ui::theme::{self, color};
use crate::ui::widgets::{self};
use crate::views::ViewContext;
use crate::views::shared::content::output;
use crate::views::side_panels::preview::header;
use crate::views::side_panels::preview::{loading, note, right_text};

fn edits(open: &OpenSession) -> Vec<(&ToolCall, &Diff)> {
    let kept = |message: MessageId| {
        let changed = open.details.changed_by.iter();
        changed.map(|by| by.message).any(|known| known == message)
    };
    let mut asked = None;
    let mut list = Vec::new();
    for message in &open.messages {
        if message.role == Role::User {
            asked = Some(message.id);
        } else if asked.is_some_and(kept) {
            list.extend(message.blocks.iter().filter_map(|block| match block {
                Block::Tool(call) if call.status == ToolStatus::Passed => match &call.output {
                    ToolOutput::Diff(diff) => Some((call, diff)),
                    _ => None,
                },
                _ => None,
            }));
        }
    }
    list
}

const RIGHT: f32 = 8.0;

pub(in crate::views::side_panels::preview) fn changes(
    ui: &mut Ui,
    cx: &mut ViewContext<'_>,
    open: &OpenSession,
) {
    let list = edits(open);
    let changes = &open.details.changes;
    let added: u32 = changes.iter().map(|change| change.added).sum();
    let removed: u32 = changes.iter().map(|change| change.removed).sum();
    let files = changes.len();
    let title = match files {
        0 => "No files changed yet".to_owned(),
        1 => "1 file changed".to_owned(),
        n => format!("{n} files changed"),
    };
    header(ui, Some(Icon::Diff), &title, |ui, rect| {
        let cy = rect.center().y;
        let x = right_text(
            ui,
            rect.right() - 8.0,
            cy,
            &format!("-{removed}"),
            color::red(),
        );
        right_text(ui, x - 6.0, cy, &format!("+{added}"), color::green())
    });
    if !open.details.changed_by.is_empty() {
        let everything = EarlierWish::Read(Wanted::Everything);
        cx.state.earlier.add(open.summary.id, everything);
        if !open.is_whole() {
            loading(ui, cx);
            return;
        }
    }
    if list.is_empty() {
        note(ui, "None");
        return;
    }
    ScrollArea::vertical()
        .id_salt(("preview-changes", open.summary.id.0))
        .auto_shrink([false, false])
        .show(ui, |ui| {
            selection::zone(ui, Id::unique("changes"), |ui| {
                ui.set_max_width(ui.available_width() - RIGHT);
                ui.add_space(8.0);
                ui.spacing_mut().item_spacing.y = 6.0;
                for (call, diff) in list {
                    let resp = widgets::row(ui, 32.0, &call.target, |p, rect, _| {
                        let cy = rect.center().y;
                        let (a, r) = (diff.added, diff.removed);
                        let mut right = rect.right() - 8.0;
                        if r > 0 {
                            right = p
                                .text(
                                    pos2(right, cy),
                                    Align2::RIGHT_CENTER,
                                    format!("-{r}"),
                                    theme::mono(12.5),
                                    color::red(),
                                )
                                .left()
                                - 6.0;
                        }
                        right = p
                            .text(
                                pos2(right, cy),
                                Align2::RIGHT_CENTER,
                                format!("+{a}"),
                                theme::mono(12.5),
                                color::green(),
                            )
                            .left();
                        let kind = p.layout_no_wrap(
                            call.kind.label().to_owned(),
                            theme::medium(13.0),
                            color::text(),
                        );
                        let kw = kind.size().x;
                        p.galley(
                            pos2(rect.left() + 8.0, cy - kind.size().y / 2.0),
                            kind,
                            color::text(),
                        );
                        let x = rect.left() + 8.0 + kw + 8.0;
                        let g = widgets::truncated(
                            p,
                            &call.target,
                            theme::mono(12.5),
                            color::muted(),
                            right - 10.0 - x,
                        );
                        p.galley(pos2(x, cy - g.size().y / 2.0), g, color::muted());
                    });
                    if resp.on_hover_text("Open the whole file").clicked() {
                        cx.act(Action::ShowFile(call.target.clone()));
                    }
                    output::diff_box(ui, diff, &FileView::lang_of(&call.target));
                    ui.add_space(8.0);
                }
            });
        });
}
