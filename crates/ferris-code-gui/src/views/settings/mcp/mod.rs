mod form;
mod list;
mod server;

use common::{McpServer, McpStatus};
use eframe::egui::{Color32, Painter, Pos2, Ui};

use crate::state::{McpPage, SettingsState};
use crate::ui::theme::color;
use crate::ui::widgets;
use crate::views::ViewContext;

pub fn show(ui: &mut Ui, cx: &mut ViewContext<'_>) {
    let page = cx.state.settings.mcp.clone();
    match page {
        McpPage::List => list::show(ui, cx),
        McpPage::Server(name) => server::show(ui, cx, &name),
        McpPage::Form(form) => form::show(ui, cx, form),
    }
}

pub fn title(settings: &SettingsState) -> Option<String> {
    match &settings.mcp {
        McpPage::List => None,
        McpPage::Server(name) => Some(name.clone()),
        McpPage::Form(form) => Some(match &form.instead_of {
            Some(name) => format!("Change {name}"),
            None => "Add a server".to_owned(),
        }),
    }
}

pub struct Words {
    pub short: String,
    pub long: String,
    pub tint: Color32,
}

pub fn words(server: &McpServer) -> Words {
    let (short, long, tint) = match &server.status {
        McpStatus::Off => ("off", "Turned off", color::muted()),
        McpStatus::NeedsYes => ("asks you", "Waiting for your yes", color::yellow()),
        McpStatus::Resting => (
            "not started",
            "Starts with your next message",
            color::muted(),
        ),
        McpStatus::Starting => ("starting", "Starting…", color::secondary()),
        McpStatus::NeedsSignIn => ("sign in", "It needs you to sign in", color::yellow()),
        McpStatus::SigningIn => ("signing in", "Go on in your browser", color::secondary()),
        McpStatus::Ready => {
            let tools = match server.tools.len() {
                1 => "1 tool".to_owned(),
                count => format!("{count} tools"),
            };
            return Words {
                long: format!("Connected, {tools}"),
                short: tools,
                tint: color::green(),
            };
        }
        McpStatus::Failed { why, .. } => ("failed", why.as_str(), color::red()),
    };
    Words {
        short: short.into(),
        long: long.into(),
        tint,
    }
}

pub fn mark(p: &Painter, cx: &ViewContext<'_>, status: &McpStatus, at: Pos2) {
    match status {
        McpStatus::Off => widgets::stopped_badge(p, at),
        McpStatus::Resting => widgets::waiting_badge(p, at, 5.5),
        McpStatus::NeedsYes | McpStatus::NeedsSignIn => widgets::question_badge(p, at, 7.0),
        McpStatus::Starting | McpStatus::SigningIn => {
            widgets::spinner(p, at, 5.5, cx.time, cx.state.reduce_motion);
        }
        McpStatus::Ready => widgets::check_badge(p, at, 7.0),
        McpStatus::Failed { .. } => widgets::failed_badge(p, at, 7.0),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use common::{McpPlace, McpTool, Origin};

    #[test]
    fn every_state_is_said_in_words() {
        let tool = McpTool {
            name: "add".into(),
            description: String::new(),
            only_reads: false,
        };
        let mut server = McpServer {
            name: "notes".into(),
            origin: Origin::Personal,
            place: McpPlace::Program("x".into()),
            secrets: Vec::new(),
            status: McpStatus::Ready,
            signed_in: false,
            tools: vec![tool],
        };
        assert_eq!(words(&server).short, "1 tool");
        server.tools.clear();
        assert_eq!(words(&server).long, "Connected, 0 tools");
        server.status = McpStatus::Failed {
            why: "It stopped by itself.".into(),
            words: Vec::new(),
        };
        let failed = words(&server);
        assert_eq!(
            (failed.short.as_str(), failed.tint),
            ("failed", color::red())
        );
        assert_eq!(failed.long, "It stopped by itself.");
    }
}
