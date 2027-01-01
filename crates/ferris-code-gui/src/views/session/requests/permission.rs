use eframe::egui::{Frame, Label, Margin, RichText, ScrollArea, Stroke, Ui};

use common::client::words::permission::{longer_yes, reason, title};
use common::{AskReply, FileView, Permission, ToolKind, ToolOutput};

use crate::ui::icons::Icon;
use crate::ui::text::selection;
use crate::ui::theme::{self, color};
use crate::views::ViewContext;
use crate::views::session::requests::choices::{Picked, choices};
use crate::views::session::requests::{heading, listens};
use crate::views::shared::content::output::diff_rows;

const TALLEST_PREVIEW: f32 = 280.0;

pub(super) fn ask(
    ui: &mut Ui,
    cx: &mut ViewContext<'_>,
    permission: &Permission,
) -> Option<AskReply> {
    let icon = match permission.kind {
        ToolKind::Command => Icon::Terminal,
        ToolKind::Edit | ToolKind::Write => Icon::Pencil,
        ToolKind::Connect | ToolKind::Mcp => Icon::Plug,
        ToolKind::Web | ToolKind::Show | ToolKind::See | ToolKind::Use | ToolKind::SearchWeb => {
            Icon::Globe
        }
        _ => Icon::Shield,
    };
    heading(ui, icon, color::yellow(), title(permission));
    ui.add_space(12.0);
    about(ui, permission);
    ui.add_space(10.0);
    let why = RichText::new(reason(permission))
        .font(theme::sans(13.5))
        .color(color::secondary());
    ui.add(Label::new(why).wrap());
    ui.add_space(14.0);
    let (longer, reply) = longer_yes(permission);
    let options = ["Yes, this time", longer, "No"];
    let listens = listens(ui, cx);
    let own_words = "No, and say what to do instead";
    let picked = choices(ui, &mut cx.state.reply, &options, own_words, listens)?;
    Some(match picked {
        Picked::Option(0) => AskReply::AllowOnce,
        Picked::Option(1) => reply,
        Picked::Option(_) => AskReply::Deny { why: None },
        Picked::Words(why) => AskReply::Deny { why: Some(why) },
    })
}

fn about(ui: &mut Ui, permission: &Permission) {
    Frame::new()
        .fill(color::bg())
        .stroke(Stroke::new(1.0, color::border()))
        .corner_radius(9)
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            Frame::new()
                .inner_margin(Margin::symmetric(12, 9))
                .show(ui, |ui| target(ui, &permission.target));
            let is_empty = match &permission.preview {
                ToolOutput::Diff(diff) => diff.lines.is_empty(),
                ToolOutput::Text(lines) => lines.is_empty(),
                _ => true,
            };
            if is_empty {
                return;
            }
            let (line, _) = ui.allocate_exact_size(
                eframe::egui::vec2(ui.available_width(), 1.0),
                eframe::egui::Sense::hover(),
            );
            let stroke = Stroke::new(1.0, color::border());
            ui.painter().hline(line.x_range(), line.center().y, stroke);
            ScrollArea::vertical()
                .id_salt("change-preview")
                .max_height(tallest(ui))
                .show(ui, |ui| match &permission.preview {
                    ToolOutput::Diff(diff) => {
                        diff_rows(ui, diff, &FileView::lang_of(&permission.target));
                    }
                    ToolOutput::Text(lines) => given(ui, lines),
                    _ => {}
                });
        });
}

fn given(ui: &mut Ui, lines: &[String]) {
    Frame::new()
        .inner_margin(Margin::symmetric(12, 9))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            let text = RichText::new(lines.join("\n")).font(theme::mono(12.5));
            let text = text.color(color::secondary());
            selection::label(ui, Label::new(text).wrap());
        });
}

fn target(ui: &mut Ui, text: &str) {
    let text = RichText::new(text)
        .font(theme::mono(12.5))
        .color(color::text());
    ScrollArea::vertical()
        .id_salt("what-is-asked")
        .max_height(tallest(ui) / 2.0)
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            selection::label(ui, Label::new(text).wrap());
        });
}

fn tallest(ui: &Ui) -> f32 {
    TALLEST_PREVIEW.min(ui.ctx().content_rect().height() * 0.32)
}
