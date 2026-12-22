use eframe::egui::{Align2, ScrollArea, Ui, pos2};

use common::{Block, FileView, ToolCall, ToolOutput};

use crate::state::store::OpenSession;
use crate::state::{Action, PreviewKind};
use crate::ui::icons::Icon;
use crate::ui::theme::{self, color};
use crate::ui::widgets::{self};
use crate::views::preview::{header, note, right_text};
use crate::views::{ViewContext, output};

fn edits(open: &OpenSession) -> Vec<&ToolCall> {
    open.messages
        .iter()
        .flat_map(|m| &m.blocks)
        .filter_map(|b| match b {
            Block::Tool(call) if matches!(call.output, ToolOutput::Diff(_)) => Some(call),
            _ => None,
        })
        .collect()
}

pub(super) fn changes(ui: &mut Ui, cx: &mut ViewContext<'_>, open: &OpenSession) {
    let list = edits(open);
    let (added, removed) = list.iter().fold((0, 0), |(a, r), c| {
        let (ca, cr) = c.diff_stats().unwrap_or_default();
        (a + ca, r + cr)
    });
    let files = open.details.changes.len();
    let title = match files {
        0 => "No files changed yet".to_owned(),
        1 => "1 file changed".to_owned(),
        n => format!("{n} files changed"),
    };
    header(ui, Icon::Diff, &title, |ui, rect| {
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
    if list.is_empty() {
        note(
            ui,
            "Edits the agent makes in this session will show up here.",
        );
        return;
    }
    ScrollArea::vertical()
        .id_salt(("preview-changes", open.summary.id.0))
        .auto_shrink([false, false])
        .show(ui, |ui| {
            ui.add_space(8.0);
            ui.spacing_mut().item_spacing.y = 6.0;
            for call in list {
                let resp = widgets::row(ui, 32.0, &call.target, |p, rect, _| {
                    let cy = rect.center().y;
                    let (a, r) = call.diff_stats().unwrap_or_default();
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
                    cx.act(Action::OpenPreview(PreviewKind::File(call.target.clone())));
                }
                if let ToolOutput::Diff(lines) = &call.output {
                    output::diff_box(ui, lines, &FileView::lang_of(&call.target));
                }
                ui.add_space(8.0);
            }
        });
}
