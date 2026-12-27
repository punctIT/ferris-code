use eframe::egui::{Frame, Label, Margin, RichText, ScrollArea, Stroke, Ui};

use common::{AskReply, Concern, FileView, Permission, ToolKind, ToolOutput};

use crate::ui::icons::Icon;
use crate::ui::text::selection;
use crate::ui::theme::{self, color};
use crate::views::ViewContext;
use crate::views::session::requests::choices::{Picked, choices};
use crate::views::session::requests::{heading, listens};
use crate::views::shared::content::output::diff_rows;

const TALLEST_PREVIEW: f32 = 280.0;
const RUN_AGAIN: &str = "Can I run it again without the sandbox?";
const IN_THE_SANDBOX: &str = "It runs in a sandbox: it can only change this project, can't open your other files and has no internet.";
const WITH_INTERNET: &str = "It stays in the sandbox, so it can only change this project and can't open your other files. But with internet, what is in this project could be sent out.";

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

fn title(permission: &Permission) -> &'static str {
    match permission.kind {
        _ if permission.concern == Concern::LockStoppedIt => RUN_AGAIN,
        _ if permission.concern == Concern::WantsInternet => "Can it use the internet?",
        _ if permission.concern == Concern::RunsOnline => "Can I run this command with internet?",
        ToolKind::Read => "Can I read this file?",
        ToolKind::List => "Can I look in this folder?",
        ToolKind::Search => "Can I search here?",
        ToolKind::Write => "Can I write this file?",
        ToolKind::Edit => "Can I change this file?",
        ToolKind::Command => "Can I run this command?",
        ToolKind::Connect => "Can I start this MCP server?",
        ToolKind::Mcp => "Can I use this tool?",
        ToolKind::Web => "Can I read this web page?",
        ToolKind::SearchWeb => "Can I search the web for this?",
        ToolKind::Show => "Can I open this web page for you?",
        ToolKind::See => "Can I look at the page in the panel?",
        ToolKind::Use => "Can I do this on the page in the panel?",
        ToolKind::Draw
        | ToolKind::Check
        | ToolKind::Message
        | ToolKind::Ask
        | ToolKind::Skill
        | ToolKind::Plan
        | ToolKind::Summary => "Can I go on?",
    }
}

fn longer_yes(permission: &Permission) -> (&'static str, AskReply) {
    let shows = permission.kind == ToolKind::Show;
    match permission.concern {
        Concern::UsesPage => (
            "Yes, and let me use this site in this session",
            AskReply::AllowInSession,
        ),
        Concern::SeesPage => (
            "Yes, and let me look at this site in this session",
            AskReply::AllowInSession,
        ),
        Concern::OutsideFolder | Concern::MayHoldSecrets => (
            "Yes, and don't ask again in this session",
            AskReply::AllowInSession,
        ),
        Concern::ChangesFiles => (
            "Yes, and accept every edit from now on",
            AskReply::AllowInSession,
        ),
        Concern::RunsCommand
        | Concern::RunsLocked
        | Concern::RunsOnline
        | Concern::WantsInternet
        | Concern::LockStoppedIt => (
            "Yes, and always allow exactly this command in this project",
            AskReply::AllowAlways,
        ),
        Concern::StartsServer => (
            "Yes, and always start it in this project",
            AskReply::AllowAlways,
        ),
        Concern::UsesServer => (
            "Yes, and always allow this tool in this project",
            AskReply::AllowAlways,
        ),
        Concern::OpensSite if shows => (
            "Yes, and always let me open and read this site in this project",
            AskReply::AllowAlways,
        ),
        Concern::OpensSite => (
            "Yes, and always allow this site in this project",
            AskReply::AllowAlways,
        ),
        Concern::SearchesWeb => (
            "Yes, and always let me search the web in this project",
            AskReply::AllowAlways,
        ),
        Concern::OpensNearby if shows => (
            "Yes, and let me open and read it in this session",
            AskReply::AllowInSession,
        ),
        Concern::OpensNearby => (
            "Yes, and don't ask about it again in this session",
            AskReply::AllowInSession,
        ),
    }
}

fn reason(permission: &Permission) -> &'static str {
    let changes = matches!(permission.kind, ToolKind::Edit | ToolKind::Write);
    let shows = permission.kind == ToolKind::Show;
    match permission.concern {
        Concern::OutsideFolder => "It is outside the folder of this session.",
        Concern::MayHoldSecrets if changes => "This file may hold passwords or keys.",
        Concern::MayHoldSecrets => {
            "It may hold passwords or keys. What I read is sent to the model you chose."
        }
        Concern::ChangesFiles => "You can undo it later.",
        Concern::StartsServer => {
            "This project brings it along to give the model more tools. Say yes only if you know what it is: a program runs with your rights, and a link gets what the model asks its tools."
        }
        Concern::UsesServer => "It belongs to an MCP server. What it does can't be undone here.",
        Concern::OpensSite if shows => {
            "It opens in the panel next to the conversation. Only you see what is on it."
        }
        Concern::OpensNearby if shows => {
            "It is on this computer or in your network. Only you see what is on it."
        }
        Concern::OpensSite => {
            "The site can see that you opened it. What is on the page is sent to the model you chose."
        }
        Concern::OpensNearby => {
            "It is on this computer or in your network. What is on the page is sent to the model you chose."
        }
        Concern::SeesPage => {
            "What you see there is sent to the model you chose, also what only you can see because you are signed in."
        }
        Concern::UsesPage => {
            "It counts as done by you, also when it sends, buys or deletes something. What the page shows after that is sent to the model you chose."
        }
        Concern::SearchesWeb => {
            "These words are sent to the search engine chosen in Settings. What it finds is sent to the model you chose."
        }
        Concern::RunsLocked => IN_THE_SANDBOX,
        Concern::RunsOnline | Concern::WantsInternet => WITH_INTERNET,
        Concern::LockStoppedIt => {
            "It needs something the sandbox doesn't give. Without the sandbox it runs with your rights, and what it does can't be undone here."
        }
        Concern::RunsCommand => {
            "It runs with your rights, so it can reach outside this project. What it does can't be undone here."
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn asked(kind: ToolKind, concern: Concern) -> Permission {
        Permission {
            kind,
            target: String::new(),
            concern,
            preview: ToolOutput::None,
        }
    }

    #[test]
    fn a_page_for_the_user_is_not_said_to_reach_the_model() {
        for concern in [Concern::OpensSite, Concern::OpensNearby] {
            let read = asked(ToolKind::Web, concern);
            let shown = asked(ToolKind::Show, concern);
            assert!(reason(&read).contains("sent to the model"));
            assert!(reason(&shown).contains("Only you see"));
            assert!(longer_yes(&shown).0.contains("read"));
            assert_eq!(longer_yes(&shown).1, longer_yes(&read).1);
        }
    }

    #[test]
    fn only_what_is_exactly_known_can_be_allowed_for_good() {
        let always =
            |concern| longer_yes(&asked(ToolKind::Web, concern)).1 == AskReply::AllowAlways;
        assert!(always(Concern::RunsCommand) && always(Concern::RunsLocked));
        assert!(always(Concern::RunsOnline) && always(Concern::WantsInternet));
        assert!(always(Concern::StartsServer) && always(Concern::UsesServer));
        assert!(always(Concern::OpensSite) && !always(Concern::OpensNearby));
        assert!(!always(Concern::ChangesFiles) && !always(Concern::UsesPage));
        assert!(!always(Concern::OutsideFolder));
        assert!(!always(Concern::MayHoldSecrets));
    }

    #[test]
    fn a_command_says_what_it_could_do() {
        let permission = asked(ToolKind::Command, Concern::RunsCommand);
        let why = reason(&permission);
        assert!(why.contains("your rights") && why.contains("can't be undone"));
        let again = asked(ToolKind::Command, Concern::LockStoppedIt);
        assert!(title(&again).contains("without the sandbox"));
        assert!(reason(&again).contains("your rights"));
        assert_eq!(longer_yes(&again).1, AskReply::AllowAlways);
    }
}
