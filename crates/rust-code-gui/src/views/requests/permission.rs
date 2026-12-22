use eframe::egui::{Frame, Label, Margin, RichText, ScrollArea, Stroke, Ui};

use common::{AskReply, Concern, FileView, Permission, ToolKind, ToolOutput};

use crate::ui::icons::Icon;
use crate::ui::theme::{self, color};
use crate::views::ViewContext;
use crate::views::output::diff_rows;
use crate::views::requests::choices::{Picked, choices};
use crate::views::requests::{heading, listens};

const TALLEST_PREVIEW: f32 = 280.0;

pub(super) fn ask(
    ui: &mut Ui,
    cx: &mut ViewContext<'_>,
    permission: &Permission,
) -> Option<AskReply> {
    let icon = match permission.kind {
        ToolKind::Command => Icon::Terminal,
        ToolKind::Edit | ToolKind::Write => Icon::Pencil,
        _ => Icon::Shield,
    };
    heading(ui, icon, color::yellow(), title(permission.kind));
    ui.add_space(12.0);
    about(ui, permission);
    ui.add_space(10.0);
    let why = RichText::new(reason(permission))
        .font(theme::sans(13.5))
        .color(color::secondary());
    ui.add(Label::new(why).wrap());
    ui.add_space(14.0);
    let (longer, reply) = longer_yes(permission.concern);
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
            let ToolOutput::Diff(diff) = &permission.preview else {
                return;
            };
            if diff.lines.is_empty() {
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
                .show(ui, |ui| {
                    diff_rows(ui, diff, &FileView::lang_of(&permission.target));
                });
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
            ui.add(Label::new(text).wrap().selectable(true));
        });
}

fn tallest(ui: &Ui) -> f32 {
    TALLEST_PREVIEW.min(ui.ctx().content_rect().height() * 0.32)
}

fn title(kind: ToolKind) -> &'static str {
    match kind {
        ToolKind::Read => "Can I read this file?",
        ToolKind::List => "Can I look in this folder?",
        ToolKind::Search => "Can I search here?",
        ToolKind::Write => "Can I write this file?",
        ToolKind::Edit => "Can I change this file?",
        ToolKind::Command => "Can I run this command?",
        ToolKind::Check | ToolKind::Ask | ToolKind::Skill | ToolKind::Plan | ToolKind::Summary => {
            "Can I go on?"
        }
    }
}

fn longer_yes(concern: Concern) -> (&'static str, AskReply) {
    match concern {
        Concern::OutsideFolder | Concern::MayHoldSecrets => (
            "Yes, and don't ask again in this session",
            AskReply::AllowInSession,
        ),
        Concern::ChangesFiles => (
            "Yes, and accept every edit from now on",
            AskReply::AllowInSession,
        ),
        Concern::RunsCommand => (
            "Yes, and always allow exactly this command in this project",
            AskReply::AllowAlways,
        ),
    }
}

fn reason(permission: &Permission) -> &'static str {
    let changes = matches!(permission.kind, ToolKind::Edit | ToolKind::Write);
    match permission.concern {
        Concern::OutsideFolder => "It is outside the folder of this session.",
        Concern::MayHoldSecrets if changes => "This file may hold passwords or keys.",
        Concern::MayHoldSecrets => {
            "It may hold passwords or keys. What I read is sent to the model you chose."
        }
        Concern::ChangesFiles => "You can undo it later.",
        Concern::RunsCommand => {
            "It runs with your rights, so it can reach outside this project. What it does can't be undone here."
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_command_can_be_allowed_for_good() {
        let always = |concern| longer_yes(concern).1 == AskReply::AllowAlways;
        assert!(always(Concern::RunsCommand));
        assert!(!always(Concern::ChangesFiles));
        assert!(!always(Concern::OutsideFolder));
        assert!(!always(Concern::MayHoldSecrets));
    }

    #[test]
    fn a_command_says_what_it_could_do() {
        let permission = Permission {
            kind: ToolKind::Command,
            target: "cargo test".into(),
            concern: Concern::RunsCommand,
            preview: ToolOutput::None,
        };
        let why = reason(&permission);
        assert!(why.contains("your rights") && why.contains("can't be undone"));
    }
}
